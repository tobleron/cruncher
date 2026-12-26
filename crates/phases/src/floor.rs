//! The hardware floor, and the models on disk against it (task `00281`).
//!
//! `00281`'s verification has two halves and this is the first: *"the app states its floor, and says
//! which leg it ran when the floor forced a choice."* The measurement was taken in
//! `/tmp/cruncher-00281/floor.py` and it is in the task file; what was missing is that **nothing in the
//! product reads it** — a grep over `crates/`, `ui/` and `_python_scripts/` finds `portable_tools/models/` in
//! tests and `docs/` and nowhere else, so the five model directories are downloaded and unreached.
//!
//! The finding the module states, and it is not a preference: **the resident model is the floor.** The
//! reader's budget is 6 GB of VRAM and the resident text model is 5.82 GB of weights, which leaves
//! 192 656 416 bytes — 0.18 GB — for everything else. On that machine nothing runs beside the text
//! model except something under 180 MB, and `tableformer-v2` at 209 741 830 bytes misses by 17 085 414.
//!
//! ## What this module is
//!
//! Arithmetic over files already on disk and two environment values, in the same register as
//! [`crate::rates`]: a measured constant with its provenance beside it, and an override for a machine
//! whose numbers differ. **No model is loaded and no network is called** — the sizes are `stat`, the
//! budget is a variable, and [`crate::plan`] already decides which legs a book runs.
//!
//! The machine this was measured on is a MacBook Air M4 with **16 GB unified memory** and no discrete
//! GPU, so there the reader's two numbers are one pool and the 6 GB figure binds other machines rather
//! than this one ([`crate::phase`] → *the shapes*). `Floor::from_environment` reports both, because a
//! floor that names only the binding constraint would hide the other one.

use std::path::Path;

use crate::phase::Shape;

/// The resident model's weights on disk, in bytes: `stat` of
/// `Gemma-4-E4B-Uncensored-HauhauCS-Aggressive-Q6_K_P.gguf`, 2026-12-15, **6 249 794 528** — 5.82 GB.
///
/// Measured, not published: `docs/model-arsenal.md` §2 carries *parameter counts* under a "Size"
/// heading, which `00281` step 2 found four times light. `DATA_CRUNCHER_RESIDENT_BYTES` overrides it
/// for a machine serving a different model.
pub const MEASURED_RESIDENT_BYTES: u64 = 6_249_794_528;

/// The reader's budget: 6 GB of VRAM, `6 × 1024³` = 6 442 450 944 bytes. `DATA_CRUNCHER_VRAM_BUDGET`
/// overrides it, and takes a plain byte count or a `<n>GB` / `<n>MB` spelling.
pub const DEFAULT_BUDGET_BYTES: u64 = 6 * 1024 * 1024 * 1024;

/// Where the downloaded models live. The path is the project's, so it is resolved against the working
/// directory the way every other command resolves `data/input/` and `data/archive/`.
pub const MODELS_DIRECTORY: &str = "portable_tools/models";

/// The one page-reading model on disk that [`Shape::Vision`] could serve, named by its directory
/// (`00304` step 1). It is **not** registered in [`Floor::serving`], because the leg is served by the
/// endpoint and the directory holds `model.safetensors` — a Hugging Face copy, and the endpoint reads a
/// GGUF. The name is read off disk here so the floor reports what is there rather than what is
/// registered, and the line retires when `serving` learns a model the endpoint can read.
const VISION_ON_DISK: &str = "paddleocr-vl-1.8";

/// The units `DATA_CRUNCHER_VRAM_BUDGET` reads, beside a plain byte count.
const UNITS: &[(&str, u64)] = &[("GB", 1024 * 1024 * 1024), ("MB", 1024 * 1024), ("TB", 1024u64.pow(3))];

/// One model directory, sized by the files it actually holds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Model {
    pub name: String,
    pub bytes: u64,
}

/// A budget, the resident model's size, and what is on disk against it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Floor {
    pub budget_bytes: u64,
    pub resident_bytes: u64,
    /// Every directory under [`MODELS_DIRECTORY`], in name order. Empty when the directory is absent,
    /// which is a fresh clone and not an error — `portable_tools/` is untracked.
    pub models: Vec<Model>,
}

impl Floor {
    /// The environment: `DATA_CRUNCHER_VRAM_BUDGET`, `DATA_CRUNCHER_RESIDENT_BYTES`,
    /// `DATA_CRUNCHER_MODELS`, each falling back to the measured figure beside it.
    pub fn from_environment() -> Self {
        Self {
            budget_bytes: bytes_from("DATA_CRUNCHER_VRAM_BUDGET").unwrap_or(DEFAULT_BUDGET_BYTES),
            resident_bytes: bytes_from("DATA_CRUNCHER_RESIDENT_BYTES").unwrap_or(MEASURED_RESIDENT_BYTES),
            models: Self::scan(Path::new(
                &std::env::var("DATA_CRUNCHER_MODELS").unwrap_or_else(|_| String::from(MODELS_DIRECTORY)),
            )),
        }
    }

    /// Scan a directory of model folders. A directory that is not there yields nothing, and a folder
    /// that holds no files is still a row — a directory with a README in it is a download that landed.
    pub fn scan(directory: &Path) -> Vec<Model> {
        let Ok(entries) = std::fs::read_dir(directory) else {
            return Vec::new();
        };
        let mut models = entries
            .into_iter()
            .flatten()
            .map(|entry| entry.path())
            .filter(|path| path.is_dir())
            .map(|path| Model {
                // `file_name` and not `file_stem`: a model directory named `document-figure-
                // classifier-v2.5` loses everything after the last dot to `file_stem`, and the name is
                // the reader's only way to tell two downloads apart.
                name: path.file_name().unwrap_or_default().to_string_lossy().into_owned(),
                bytes: directory_bytes(&path),
            })
            .collect::<Vec<_>>();
        models.sort_by(|left, right| left.name.cmp(&right.name));
        models
    }

    /// What the resident model leaves, **signed**: negative means the resident model is over the
    /// budget on its own, which is the case where no second model can run beside it.
    pub fn headroom(&self) -> i64 {
        self.budget_bytes as i64 - self.resident_bytes as i64
    }

    /// Whether one model fits in what the resident model leaves.
    pub fn fits(&self, model: &Model) -> bool {
        model.bytes as i64 <= self.headroom()
    }

    /// The model on disk that serves one shape, where there is one.
    ///
    /// Two entries and two absences, and **the absences are the findings** (`00281` step 3):
    ///
    /// - [`Shape::Structure`] → `docling-layout-heron`, on disk at 171 662 708 bytes and inside the
    ///   headroom, which is why `DATA_CRUNCHER_DOCLING_MODEL` has something to name;
    /// - [`Shape::Ocr`] holds **no model under this directory** — the installed leg is the
    ///   in-process reader (`00284`, oar-ocr through `ort`), whose registered weights live
    ///   under `$OAR_HOME`, not downloaded beside these;
    /// - [`Shape::Vision`] has **no model this can serve**: `unlimited-svg`'s mmproj is a projector for
    ///   SVG generation and not a page reader, and `paddleocr-vl-1.8` — on disk since 2026-12-17 — is
    ///   safetensors where the endpoint reads a GGUF. [`vision_on_disk`](Self::vision_on_disk) names it.
    ///
    /// [`Shape::Text`] is the resident model and is the budget, so it serves nothing here.
    pub fn serving(&self, shape: Shape) -> Option<&Model> {
        let directory = match shape {
            Shape::Structure => "docling-layout-heron",
            _ => return None,
        };
        self.models.iter().find(|model| model.name == directory)
    }

    /// The page-reading model that is **on disk** and that [`serving`](Self::serving) does not return, or
    /// `None` when there is none (`00304` step 1).
    ///
    /// The two disagree on this machine, and that is the finding rather than a defect: a PaddleOCR-VL has been
    /// in `portable_tools/models` since **2026-12-17** in Hugging Face form, while the vision leg is served by
    /// the endpoint and the endpoint reads a GGUF. So the leg is neither absent nor runnable, and a reader told
    /// only *"no model on disk"* is told something false. Both readings come off this one method, so the
    /// sentence and the number cannot drift apart.
    pub fn vision_on_disk(&self) -> Option<&Model> {
        self.models.iter().find(|model| model.name == VISION_ON_DISK)
    }

    /// The models that do not fit, with how far over they are.
    pub fn over(&self) -> Vec<(Model, u64)> {
        self.models
            .iter()
            .filter(|model| !self.fits(model))
            .map(|model| (model.clone(), model.bytes - self.headroom().max(0) as u64))
            .collect()
    }

    /// The floor as lines the app prints — the same register `Plan::describe` uses, so the jobs panel
    /// (`00297`) can show a floor and a schedule side by side.
    pub fn report(&self) -> Vec<String> {
        let headroom = self.headroom();
        // Two decimals, the register `00281`'s table reports in — a float printed whole is a number a
        // reader cannot check against the weights on disk.
        let mut lines = vec![
            format!(
                "  Budget {} bytes ({:.2} GB); the resident model is {} bytes ({:.2} GB), so the headroom is {} bytes ({:.2} GB).",
                self.budget_bytes,
                gigabytes(self.budget_bytes),
                self.resident_bytes,
                gigabytes(self.resident_bytes),
                headroom.abs(),
                gigabytes(headroom.unsigned_abs()),
            ),
            format!(
                "  **The resident model is the floor.** {} model(s) on disk, {} of them fit beside it.",
                self.models.len(),
                self.models.iter().filter(|model| self.fits(model)).count()
            ),
        ];
        for model in &self.models {
            let verdict = if self.fits(model) {
                format!("fits — {} bytes", model.bytes)
            } else {
                format!("over by {} bytes", model.bytes - headroom.max(0) as u64)
            };
            lines.push(format!("    {:<34} {}", model.name, verdict));
        }
        // What the floor does not carry, named rather than implied by a missing row
        // (`00304` step 5). **Measured 2026-12-24 the line was wrong in one direction**: a
        // PaddleOCR-VL *is* on disk — `paddleocr-vl-1.8`, landed 2026-12-17, after this file's
        // 2026-12-15 table — but in **safetensors**, and the vision leg is served by the
        // endpoint, which reads a GGUF. So the leg is no longer absent and still is not
        // runnable, and the gap is a format and not a directory. Both readings are printed
        // from the same branch, so the line retires itself the day `serving` learns a model.
        if self.serving(Shape::Vision).is_none() {
            let held = self.vision_on_disk();
            lines.push(match held {
                Some(model) => format!(
                    "  Vision holds a model the endpoint cannot read — {} is on disk at {} bytes in safetensors and the endpoint serves a GGUF, so the leg is a conversion or a download (`00304` step 1).",
                    model.name, model.bytes
                ),
                None => String::from(
                    "  Vision has no model on disk — the leg is a download and not a directory (`00304` step 1, pending the reader's yes).",
                ),
            });
        }
        if headroom < 0 {
            lines.push(format!(
                "  The resident model is {} bytes over the budget on its own, so nothing runs beside it.",
                headroom.unsigned_abs()
            ));
        }
        lines
    }
}

/// Bytes as gigabytes, two decimals — the figure `00281`'s table reports.
pub fn gigabytes(bytes: u64) -> f64 {
    bytes as f64 / (1024.0 * 1024.0 * 1024.0)
}

/// The size of a directory's files, recursively. A file that cannot be stat'd counts as nothing, which
/// is the same tolerance `verify_integrity` takes of a derived artefact (`REBUILDABLE_ARCHIVE_FILES`).
fn directory_bytes(directory: &Path) -> u64 {
    let Ok(entries) = std::fs::read_dir(directory) else {
        return 0;
    };
    entries
        .into_iter()
        .flatten()
        .map(|entry| entry.path())
        .fold(0, |total, path| {
            let metadata = std::fs::metadata(&path);
            total
                + match metadata {
                    Ok(found) if found.is_dir() => directory_bytes(&path),
                    Ok(found) => found.len(),
                    Err(_) => 0,
                }
        })
}

/// An environment value as bytes: a plain count, or `<number><unit>`. An unparseable value reads as
/// nothing and the caller falls back to the measured figure, which is `00282`'s rule for a variable
/// that would have prevented a failure — named rather than guessed at.
fn bytes_from(name: &str) -> Option<u64> {
    let value = std::env::var(name).ok()?.trim().to_string();
    if value.is_empty() {
        return None;
    }
    let (digits, suffix) = value.split_at(value.trim_end_matches(|character: char| !character.is_ascii_digit()).len());
    let multiplier = if suffix.is_empty() {
        1
    } else {
        UNITS.iter()
            .find(|(unit, _)| unit.eq_ignore_ascii_case(suffix))
            .map(|(_, multiplier)| *multiplier)?
    };
    digits.trim().parse::<u64>().ok().map(|count| count * multiplier)
}


#[cfg(test)]
mod tests {
    use super::*;

    /// A directory with two model folders in it, so the scan is measured over real files. The name is
    /// the pattern `crates/archive` uses — a scratch path under `temp_dir`, removed at the end — so
    /// the suite adds no dependency for it.
    fn staged() -> std::path::PathBuf {
        let directory = std::env::temp_dir().join("cruncher-phases-floor");
        let _ = std::fs::remove_dir_all(&directory);
        std::fs::create_dir_all(directory.join("small")).expect("the folder");
        std::fs::write(directory.join("small").join("weights.onnx"), vec![0u8; 1024]).expect("the weights");
        std::fs::create_dir_all(directory.join("nested").join("deep")).expect("the nested folder");
        std::fs::write(directory.join("nested").join("deep").join("mmproj.gguf"), vec![0u8; 2048]).expect("the projector");
        directory
    }

    #[test]
    fn a_directory_is_scanned_by_the_bytes_it_holds() {
        let directory = staged();
        let models = Floor::scan(&directory);
        assert_eq!(models.iter().map(|model| model.name.as_str()).collect::<Vec<_>>(), ["nested", "small"]);
        assert_eq!(models[0].bytes, 2048, "the nested file is counted under its folder");
        assert_eq!(models[1].bytes, 1024);
        std::fs::remove_dir_all(&directory).ok();
    }

    #[test]
    fn a_missing_directory_is_no_models_and_not_a_failure() {
        let absent = std::env::temp_dir().join("cruncher-floor-absent-directory");
        let _ = std::fs::remove_dir_all(&absent);
        assert!(Floor::scan(&absent).is_empty(), "a fresh clone has no models directory");
    }

    #[test]
    fn the_headroom_is_the_budget_minus_the_resident_model() {
        let floor = Floor {
            budget_bytes: DEFAULT_BUDGET_BYTES,
            resident_bytes: MEASURED_RESIDENT_BYTES,
            models: Vec::new(),
        };
        assert_eq!(floor.headroom(), 192_656_416, "the figure 00281 measured as 0.18 GB");
        assert!(gigabytes(floor.headroom().unsigned_abs()) > 0.17 && gigabytes(floor.headroom().unsigned_abs()) < 0.19);
    }

    #[test]
    fn a_model_under_the_headroom_fits_and_one_over_it_does_not() {
        let classifier = Model { name: String::from("document-figure-classifier-v2.5"), bytes: 16_943_338 };
        let table = Model { name: String::from("tableformer-v2"), bytes: 209_741_830 };
        let floor = Floor {
            budget_bytes: DEFAULT_BUDGET_BYTES,
            resident_bytes: MEASURED_RESIDENT_BYTES,
            models: vec![classifier.clone(), table.clone()],
        };

        assert!(floor.fits(&classifier), "16 943 338 bytes are inside 192 656 416");
        assert!(!floor.fits(&table), "209 741 830 bytes are over by 17 085 414");
        assert_eq!(floor.over(), vec![(table, 17_085_414)], "the over figure is the measured byte count");
    }

    #[test]
    fn a_resident_model_over_the_budget_leaves_nothing_to_run_beside_it() {
        let floor = Floor {
            budget_bytes: DEFAULT_BUDGET_BYTES,
            resident_bytes: 8 * 1024 * 1024 * 1024,
            models: vec![Model { name: String::from("anything"), bytes: 1 }],
        };
        assert_eq!(floor.headroom(), (DEFAULT_BUDGET_BYTES as i64) - 8 * 1024_i64.pow(3));
        assert!(!floor.fits(&floor.models[0]), "one byte does not fit in negative headroom");
        assert!(floor.report().iter().any(|line| line.contains("over the budget on its own")));
    }

    #[test]
    fn a_budget_reads_as_bytes_or_as_a_suffixed_figure() {
        assert_eq!(bytes_from_named("DATA_CRUNCHER_TEST_BUDGET", "6GB"), Some(DEFAULT_BUDGET_BYTES));
        assert_eq!(bytes_from_named("DATA_CRUNCHER_TEST_BUDGET", "192MB"), Some(192 * 1024 * 1024));
        assert_eq!(bytes_from_named("DATA_CRUNCHER_TEST_BUDGET", "1024"), Some(1024));
        assert_eq!(bytes_from_named("DATA_CRUNCHER_TEST_BUDGET", ""), None, "an empty value is no figure");
        assert_eq!(bytes_from_named("DATA_CRUNCHER_TEST_BUDGET", "maybe"), None);
    }

    /// One helper rather than five `set_var` calls: the variable is written, read, and removed, so the
    /// suite does not depend on the order the tests run in.
    fn bytes_from_named(name: &str, value: &str) -> Option<u64> {
        std::env::set_var(name, value);
        let read = bytes_from(name);
        std::env::remove_var(name);
        read
    }

    #[test]
    fn the_report_names_the_resident_model_as_the_floor() {
        let floor = Floor {
            budget_bytes: DEFAULT_BUDGET_BYTES,
            resident_bytes: MEASURED_RESIDENT_BYTES,
            models: vec![
                Model { name: String::from("document-figure-classifier-v2.5"), bytes: 16_943_338 },
                Model { name: String::from("tableformer-v2"), bytes: 209_741_830 },
            ],
        };
        let lines = floor.report();
        assert!(lines[0].contains("192656416 bytes"), "the headroom is stated in bytes");
        assert!(lines[0].contains("6249794528 bytes"), "and so is the resident model's own size");
        assert!(lines.iter().any(|line| line.contains("The resident model is the floor")));
        assert!(
            lines.iter().any(|line| line.contains("Vision has no model on disk")),
            "the missing leg is named, not implied by its absence: {lines:?}"
        );
        assert!(lines.iter().any(|line| line.contains("fits — 16943338 bytes")));
        assert!(lines.iter().any(|line| line.contains("over by 17085414 bytes")));
    }

    /// **The vision line reads the disk and not the registration** (`00304` step 1). A page-reading
    /// model that is on disk in a format the endpoint cannot read is named as what it is; the same
    /// branch still reports it absent when nothing is there, which the test above holds.
    #[test]
    fn a_page_reader_on_disk_is_named_by_its_format_and_its_size() {
        let floor = Floor {
            budget_bytes: DEFAULT_BUDGET_BYTES,
            resident_bytes: MEASURED_RESIDENT_BYTES,
            models: vec![Model { name: String::from(VISION_ON_DISK), bytes: 1_930_509_426 }],
        };
        let lines = floor.report();

        assert!(
            lines.iter().any(|line| line.contains("holds a model the endpoint cannot read")),
            "the model on disk is named, and not reported as absent: {lines:?}"
        );
        assert!(
            lines.iter().any(|line| line.contains("1930509426 bytes")),
            "and by its own measured size: {lines:?}"
        );
    }

    #[test]
    fn an_empty_inventory_reports_a_floor_and_nothing_fits_it() {
        let floor = Floor {
            budget_bytes: DEFAULT_BUDGET_BYTES,
            resident_bytes: MEASURED_RESIDENT_BYTES,
            models: Vec::new(),
        };
        assert!(floor.over().is_empty(), "nothing on disk is over the headroom when nothing is on disk");
        assert!(floor.report().iter().any(|line| line.contains("0 model(s) on disk")));
    }
}