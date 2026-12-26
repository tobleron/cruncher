//! **The page's own edges decide whether a line is an entry** (task `00410`, step 5).
//!
//! One concern. The definition arm reads capitals and a colon — `headings::CAPITALS` — which is a mark on a line and
//! not a fact about the page. Measured over the six live entries the arm carries **634** marks on *Science of
//! Everyday Things*, **4** on *Who Really Rules the World*, all of them from one advertising page
//! (`DAVIDICKE E-BOOKS AVAILABLE ON THE INTERNET::`), and **0** on *A Selection of Poetry by Rumi* and on all three
//! Britannica volumes. So the reading is one book's key-terms page and not a rule about pages — the exposure the
//! reader asked about on 2026-12-26: *"Are all the rules currently intelligent or some of them will regress on other
//! kinds of pdf books?"*
//!
//! **The page's answer is its own left edge.** A key-terms panel is printed in a column, and a column is an edge the
//! page repeats: page 38 of *Science of Everyday Things* carries **36** lines at x **177.5** and **34** at x
//! **366.5** (`cargo run -p extract --release --example geometry -- --edges --pages 36-40`), and both carry the
//! entries — `CONSERVATION LAWS: A set of` in one and `CONSERVATION OF MASS: A phys` in the other.
//!
//! **Measured as the pair, over three books** (`.tmp/panel_facts.py` — a term line with prose under it, an edge
//! carrying two or more lines counted as a column): *Science of Everyday Things* **593** entries sit on a repeated
//! edge and **35** off one, and every one of the **35** is a heading or a wrapped title — `MOTION:` over *The motion
//! of an object around the cente…*, `DIAGRAM:` over *A sketch*, `AMERICA AND CHINA: FRAME* over *OF REFERENCE IN
//! PRACTICE.* — the four shapes the arm's own case guards were each written for. *Who Really Rules the World* **1**
//! on a repeated edge and **8** off one, every one of them a cover title (`FOOT AND MOUTH:` over *THE UNTOLD
//! STORIES*). *A Selection of Poetry by Rumi* **0** and **0**.
//!
//! **Why the page's columns are not the reading, and the measurement is the reason.** `extract::PageText::columns`
//! takes an edge only above `engine::columns`' `COLUMN_SHARE` — a quarter of the page — so a panel below it is not a
//! column at all. Page 17, which carries `CALIBRATION`, comes back with **3** edges above a tenth (**12**, **36**,
//! **36** lines of **67**) and the panel's own **12** lines fall under a quarter, so the first version of this leg
//! read every one of those terms as not an entry and turned **155** of them into headings — `CALIBRATION:: The
//! process of checking…` written as `==== CALIBRATION` with its explanation left under it, the same shape the
//! fragment bound closed in `00405`. The edge is the page's own fact and the share is the leg's own threshold, so the
//! edge is read and the threshold is not.
//!
//! **A page the cut carries no edges for has nothing to say**, and then the letters answer as they did — the same
//! shape of gate `crate::typography::Scale` runs on a chapter whose pages carry no readable type. The two are not one
//! fact: the scale is the page's type and this is the page's geometry, so one module carries each and not both.
//!
//! **What is not here.** A page with no text layer has no edges, so nothing on it can answer and the letters stand;
//! the scan with no text layer prints **0** sizes at all (`00410` → *Notes*), which is the same page read two ways.

use crate::lines::MARGIN_POINTS;

/// **Whether the page prints a line in an edge it repeats**, one reading per line the cut reads.
#[derive(Default)]
pub struct Panels {
    /// Whether the page carries edges to read at all. `false` sends every reading to the letters.
    reads: bool,
    /// Per line, whether its edge is one the page repeats.
    carried: Vec<bool>,
}

impl Panels {
    /// **The letters alone** — the fallback for a page the cut carries no edges for.
    #[must_use]
    pub fn case_only() -> Self {
        Self::default()
    }

    /// **The page's own edges are the reading**, one left edge per line as [`extract::PageText::edges`] carries it.
    ///
    /// An edge is the same edge within [`MARGIN_POINTS`], the tolerance `crate::lines` already runs on, and an edge
    /// carrying **two or more** lines is a column — [`crate::lines::MINIMUM`], the tree's own bound for a run, so
    /// nothing is invented for it here. A line whose edge carries one line is a display line set off the margin, and
    /// [`crate::lines::runs_set_apart`] reads the same line as a heading.
    ///
    /// `lines` are the block's own lines and `printed` the page's, in the order the text prints them, with
    /// `edges` parallel to `printed`. **The line is placed by its own text**, for the reason `columns::column_breaks`
    /// gives: the block is not a slice of the page, because the furniture and the equations were taken out of it
    /// before it arrived, so a slice drifts by however many lines were dropped above the line being read — measured
    /// on the carried book, `CENTRIFUGAL` and `ATMOSPHERE` were placed on an edge carrying **one** line and read as
    /// display lines, **2** of the book's **634** entries.
    ///
    /// **The placement is an exact match first and a fragment of a printed line second, and the cursor moves only on
    /// an exact one.** A page printing two columns puts both on one baseline, so `FPDF_GetText` hands over one line
    /// carrying both — page 31 of the carried book prints
    /// `which has a density of 2.3 g/cm3, is 2.3. The spe` and `ARCHIMEDES’S PRINCIPLE: A rule` on **one** line, and
    /// the block reads the two columns down separately, so its own line is a fragment of that printed line. Placed by
    /// exact text alone those **six** entries were refused and written as headings with the explanation left under
    /// them — `ARCHIMEDES’S PRINCIPLE`, `ABSOLUTE ZERO`, `MOLECULAR TRANSLATIONAL ENERGY`, `AMPLITUDE`, `PERIOD` —
    /// and the artefact grew from **608** derived files to **614**.
    ///
    /// **Measured after it: the two readings come back byte-identical**, **634** marks, **680** headings, **608**
    /// derived files, and the placement reaches **45 966** of the book's **45 974** block lines. The **8** that do not
    /// place are **4** distinct short all-caps chapter titles — `GAS LAWS`, `MOLECULAR DYNAMICS`, `STRUCTURE OF
    /// MATTER`, `THERMODYNAMICS` — which are headings and not entries, so no reading turns on them.
    #[must_use]
    pub fn of(lines: &[&str], printed: &[&str], edges: &[f64]) -> Self {
        let reads = edges.len() >= 2 && printed.len() == edges.len();

        let carried = if !reads {
            Vec::new()
        } else {
            let rounded: Vec<f64> = edges
                .iter()
                .map(|edge| (edge / MARGIN_POINTS).round() * MARGIN_POINTS)
                .collect();

            let runs: Vec<usize> = rounded
                .iter()
                .map(|edge| {
                    rounded.iter().filter(|other| (*other - *edge).abs() <= MARGIN_POINTS).count()
                })
                .collect();

            let columns: Vec<bool> = runs.iter().map(|count| *count >= 2).collect();

            let mut cursor = 0usize;

            lines
                .iter()
                .map(|line| {
                    let taken = line.trim();

                    // **An exact match first, and the cursor moves only on one**, for the reason
                    // [`extract::PageText::edges`] gives: a printed line carrying **two** columns prints them on one
                    // baseline, so a block's own line is a fragment of it and takes its edge without spending it.
                    let exact = printed[cursor..].iter().position(|candidate| candidate.trim() == taken);

                    let fragment = (!taken.is_empty()).then(|| {
                        printed[cursor..].iter().position(|candidate| candidate.trim().contains(taken))
                    });

                    let Some(offset) = exact.or(fragment.flatten()) else {
                        debug_print(line, f64::NAN, 0);
                        return false;
                    };

                    let at = cursor;
                    cursor += usize::from(exact.is_some()) * (offset + 1);

                    debug_print(line, rounded[at + offset], runs[at + offset]);
                    columns[at + offset]
                })
                .collect()
        };

        Self { reads, carried }
    }

    /// **Whether the term's line is one the page prints in a repeated edge.**
    ///
    /// `true` on a page the cut carries no edges for, so a page with nothing to read changes nothing and the reading
    /// every rule in this tree was measured against stands.
    #[must_use]
    pub fn admits(&self, index: usize) -> bool {
        !self.reads || self.carried.get(index).copied().unwrap_or(false)
    }
}


/// The temporary measurement behind `CRUNCHER_PANELS_DEBUG`: the line, the edge it was placed on and how many lines
/// share it.
fn debug_print(line: &str, edge: f64, runs: usize) {
    if std::env::var("CRUNCHER_PANELS_DEBUG").is_ok() {
        eprintln!("taken={line} edge={edge} runs={runs}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The page's own edges, read off page 38 of *Science of Everyday Things*: **36** lines at x **177.5** and **34**
    /// at x **366.5**, the two columns the key-terms panel is printed in, and a folio at **15.5** carrying one line.
    #[test]
    fn a_line_in_a_repeated_edge_is_printed_in_a_column() {
        let printed: Vec<&str> = std::iter::once("CONSERVATION LAWS: A set of")
            .chain(std::iter::repeat_n("body line", 35))
            .chain(std::iter::repeat_n("second column", 34))
            .chain(std::iter::once("31"))
            .collect();

        let edges: Vec<f64> = std::iter::once(177.5)
            .chain(std::iter::repeat_n(177.5, 35))
            .chain(std::iter::repeat_n(366.5, 34))
            .chain(std::iter::once(15.5))
            .collect();

        let panels = Panels::of(&["CONSERVATION LAWS: A set of", "31"], &printed, &edges);

        assert!(panels.admits(0), "the page repeats the edge the entry is printed at");
        assert!(!panels.admits(1), "an edge carrying one line is a display line, not a column");
    }

    /// **A block is not a slice of the page** — the furniture was taken out before it arrived, so a line is placed by
    /// its own text and not by its place. The carried book's `CENTRIFUGAL` and `ATMOSPHERE` were placed on a folio's
    /// edge by a slice and read as display lines, **2** of the book's **634** entries.
    #[test]
    fn a_line_is_placed_by_its_own_text_and_not_by_its_place() {
        let printed = ["VOLUME 2: REAL-LIFE PHYSICS", "CONSERVATION LAWS: A set of", "body line"];
        let edges = [15.5, 177.5, 177.5];

        let panels = Panels::of(&["CONSERVATION LAWS: A set of", "body line"], &printed, &edges);

        assert!(panels.admits(0), "the entry is in the page's column, not on the folio's edge");
        assert!(panels.admits(1), "the line under it is in the same column");
    }

    /// **A page printing two columns prints both on one baseline**, so a block's own line is a fragment of a printed
    /// line — page 31 of the carried book, where `ARCHIMEDES’S PRINCIPLE` was refused and written as a heading by an
    /// exact-text placement. The fragment takes the printed line's edge and leaves the cursor where it was, so the
    /// line under it still places on the next printed line.
    #[test]
    fn a_fragment_of_a_printed_line_takes_its_edge_and_leaves_the_cursor() {
        let printed = [
            "Comparing Densities",
            "Note that pure water (as opposed to sea water) has a density of 1,000 kilograms per cubic meter",
            "water is a useful standard for measuring the specific gravity of other substances",
            "For example, the specific gravity of concrete, which has a density of 2.3 g/cm3, is 2.3. The speARCHIMEDES’S PRINCIPLE: A rule",
            "of physics which holds that the buoyant force of an object immersed in fluid is equal to the weight",
            "force of an object immersed in fluid is equal to the weight of the fluid displaced",
        ];

        let edges = [406.5, 280.0, 280.0, 280.0, 91.0, 91.0];

        let panels = Panels::of(
            &[
                "Comparing Densities",
                "For example, the specific gravity of concrete, which has a density of 2.3 g/cm3, is 2.3. The spe",
                "ARCHIMEDES’S PRINCIPLE: A rule",
                "of physics which holds that the buoyant force of an object immersed in fluid is equal to the weight",
            ],
            &printed,
            &edges,
        );

        assert!(!panels.admits(0), "a line on an edge carrying one line is a display line");
        assert!(panels.admits(1), "the prose fragment places on the line that carries it");
        assert!(panels.admits(2), "the entry printed beside the prose is in the page's column");
        assert!(panels.admits(3), "the line under it still places on the next printed line");
    }

    /// **A page with one line carries no reading**, and the letters answer as they did — the same gate
    /// `Scale::case_only` runs on a chapter with no readable type.
    #[test]
    fn a_page_with_no_edges_answers_nothing() {
        assert!(Panels::of(&["a line"], &["a line"], &[177.5]).admits(0), "one line has no edge to repeat");
        assert!(Panels::of(&["a line"], &["a line"], &[]).admits(4), "a page the cut read no edges for at all");
        assert!(Panels::case_only().admits(7), "the same, on the fallback itself");
    }

    /// **An edge every line sits on is a column**, because the edge repeats — a verse page or a centred page carries
    /// one edge and every line on it.
    #[test]
    fn an_edge_every_line_sits_on_is_a_column() {
        let printed = std::iter::repeat_n("a verse line", 12).collect::<Vec<&str>>();
        let panels = Panels::of(&printed, &printed, &std::iter::repeat_n(91.0, 12).collect::<Vec<f64>>());

        assert!(panels.admits(0) && panels.admits(11), "twelve lines on one edge are a run");
    }
}

