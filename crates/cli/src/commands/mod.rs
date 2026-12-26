//! The command implementations (task 00244, Phase 6).
//!
//! One module per command group, dispatched in `crunch.py::main`'s order: the first flag the
//! command line carries wins, and the rest of the line is not looked at.
//!
//! Exit codes are the Python ones: `0` when a command found what it was asked for, `1` when it
//! found a failure it reports (`--verify-archive` on a corrupt entry, `--build-index` with an
//! error, `--quality-report` with invalid entries or empty chunks), `2` for a bad command line.

use std::path::Path;

use anyhow::Result;

/// The per-chunk assessment (`00326`, round 1): the reader's triage, step 1. The name is the command's
/// own and collides with nothing — `chunk::assess` is the judgement and this module is the reading.
pub mod assess;
/// The page router (`00326`, round 3½): which leg reads which page, decided before anything is read.
pub mod route;
/// **The vector redraw** (`00289`): the entry's figures read with vision, and the plots drawn as vector graphics.
/// The judgement is [`chunk::redraw`] and this module is the reading and the writing, the split `assess` carries.
pub mod redraw;
/// **The page read-back** (`00290`): every hard page rendered and read back against the text written from it. The
/// judgement is [`chunk::verify`] and this module is the reading and the writing, the split `redraw` carries.
pub mod read_back;
/// **The line-by-line repair** (`00367`): every suspect line of an entry, repaired against the book's own pages. The
/// count is [`chunk::suspicions`], the judgement and the check are [`chunk::restore`], and this module is the
/// finding, the reading and the writing — no agent looping over problems, which is the reader's rule.
pub mod restore;
/// **The page furniture, taken out** (`00378`): the shapes a printout carries and the lines that come out. The rules
/// are [`chunk::furniture`] and this module is the entry resolution, the writing and the count.
pub mod strip;
/// **The finished book, read for what looks wrong** (`00400`): the two shapes that separate the books from each other.
/// The rules are [`editorial::suspicion`] and this module is the entry resolution, the heading a flag sits under and
/// the count.
pub mod suspicion;
/// **The page confirming a flagged line** (`00400`, step 2): one vision pass per **shape** and not per flag, the
/// reader's cost rule. The question is [`llm::vision::suspicion`] and this module is the crop, the request and the rows.
pub mod confirm;
/// **The batched pass over the word pairs the cut left open** (task `00403`, step 4) — the two pages of each pair cut,
/// labelled, stacked and asked once, in the reader's own question.
pub mod word_split;
/// **The source of a confirmed defect** (`00400`, step 3): the page's own lines at the place beside the edition's line,
/// and the rules the entry's own reports recorded. **It runs no model** — the pass was spent by [`confirm`].
pub mod trace;
/// **The chapter's own formatting** (`00379`): the four rules the reader set the standard with. The rules are
/// [`chunk::layout`] and this module is the entry resolution, the writing and the count.
pub mod layout;
/// **The per-write check** (`00380`): every chapter counted against the base model, the reader's guarantee of
/// 2026-12-21. The counting is [`editorial::check`] and this module is the entry resolution, the reference reading
/// and the writing of the named rows.
pub mod check;
/// **One figure per element** (`00397`, step 4): the confidence Gate B reads, over the **20** elements and the **5**
/// classes of the look. The figures are [`editorial::element_report`] and this module is the entry resolution, the page
/// reading and the writing of the rows — the split [`check`] carries, and it reads the same two chapter helpers.
/// **The finished edition, read for its shape** (`00409`) — the reader's four families over the assembled book.
pub mod edition;
pub mod element_confidence;
/// **The model pass on a crop of the exact place** (`00398`, steps 3 and 4): one request per place, and the gate, the
/// crop's source and the fallback mark reported beside the answer. The gates are [`editorial::gate`] and the crop is
/// [`chunk::crops::cut`], and this module is the entry resolution, the cut, the request and the rows.
pub mod element_pass;
/// **The word list the spelling check reads** (`00381`): every dictionary source under a root, collapsed into one
/// flat list. The collection is [`editorial::spelling`] and this module is the root resolution and the writing.
pub mod wordlist;
/// **The spelling check** (`00381`): the words an entry's chapters carry that the word list does not know, and the
/// reader's language rule on which of them may be corrected. The check is [`editorial::spellcheck`] and this module is
/// the entry resolution, the list loading and the writing of the rows.
pub mod spellcheck;
/// **The correction** (`00381`): an entry's chapters rewritten with the words the reader's rule allows — a misspelling
/// the book itself carries, and two words held apart where the page ran them together. The rule is [`editorial::spellcheck`].
pub mod spelling;
/// **The keypoint topics** (`00294`): the subjects a book turns on, beyond the ones its own index yields. The record
/// and the grounding are [`chunk::keypoints`] and this module is the reading, the writing and the measurement.
pub mod keypoints;
/// **The agreement measure** (`00296`): how much of the original reached the edition, per page, over the whole book.
/// The arithmetic is [`editorial::agreement`] and this module is the reading of both sides and the report.
pub mod agreement;
/// **The review queue** (`00302`, step 5): the pages under `00280`'s bar, worst first, per book — the queue `00298`
/// hands the reader. The order is [`chunk::verify::review_queue`] and this module is reading the entry's own line.
pub mod review;
/// **The assembled book** (`00341`): the entry's chapters as one file per rendering, `book.adoc` and `book.md` at the
/// entry root. The ladder and the marks are [`summarize::assemble`] and this module is the reading of an entry and
/// the writing, the split `keypoints` carries.
pub mod assemble;
/// **The published book** (`00368`): the assembled book as an ebook and a printed edition, both generated from the one
/// assembly with no external engine. The artefacts are [`publish`] and this module is the reading of an entry, the
/// chapters the map pairs, and the writing.
pub mod publish;
pub mod titles;
/// **The re-cut** (`00360`): an entry's own chapters cut again over the structure its `map.yaml` already
/// records. The two renderings are [`chunk::recut`] and this module is reading the entry's map and original and
/// writing the copies back, the split `assemble` carries.
pub mod recut;
/// **The plates back** (`00411`): an entry's own pictures re-cut from its archived original. The walk is
/// [`crate::figures::artefacts`], the same one the ingest takes, and this module resolves the entry and writes the
/// plates into `figures/` — the split `recut` carries.
pub mod replate;
/// **The scan with a text layer over it** (`00347`, carried by `00361` step 1): the entry's archived original with
/// a clean layer laid over its own pages, so the book reads, searches and prints as the scan. The leg is
/// [`extract::repaired`] and this module is the entry resolution and the writing — the split `replate` carries.
pub mod repair;
/// **What a picture is** (`00376`): one line per cited picture, cached beside the pictures it describes. The
/// reading is [`chunk::descriptions`] and this module is the endpoint call and the entry's own folders — the split
/// `restore` carries.
pub mod describe;
pub mod batch;
pub mod chat;
/// The standalone chunker, `_python_scripts/chunking/toc_chunker.py`. The name is the command's own and
/// collides with the `chunk` crate it runs; `commands::run` names the module and the crate never
/// appears on this line.
pub mod chunk;
pub mod estimate;
pub mod chat_cli;
pub mod floor;
pub mod phases;
/// The phases, driven (`00274`, step 5): `--phases` prices a book, this runs it. The name is the
/// command's own and collides with nothing — `chunk`'s note above is the other direction of the same
/// hazard, a command module named after the crate it runs.
pub mod run;
pub mod compress;
pub mod index;
pub mod ingest;
pub mod inspect;
pub mod list;
pub mod migrate;
pub mod polished;
pub mod quality;
pub mod superseded;
pub mod summarise;
pub mod verify;

/// The exit code for a command that succeeded or failed: `0` for success, `1` for a reported
/// failure — the Python convention, and the opposite of `bool` as an integer.
pub fn exit_code(success: bool) -> i32 {
    i32::from(!success)
}

/// Run the parsed command line, returning the exit code.
pub fn run(arguments: &crate::args::Arguments, project_dir: &Path) -> Result<i32> {
    let archive_dir = project_dir.join("data").join("archive");

    // `crunch chat …`: `_python_scripts/chat/cli.py`'s command line over `crates/chat::Engine`. It is
    // checked first because its own parser already ran, so nothing else on the line applies.
    if let Some(command) = &arguments.chat_session {
        return chat_cli::run(&archive_dir, command);
    }

    if arguments.list_archives {
        list::run(&archive_dir);
        return Ok(0);
    }
    if let Some(name) = &arguments.verify_archive {
        return Ok(exit_code(verify::archive(&archive_dir, name)));
    }
    if let Some(name) = &arguments.verify_checksum {
        return Ok(exit_code(verify::checksum(&archive_dir, name)));
    }
    if let Some(name) = &arguments.inspect_archive {
        return Ok(exit_code(inspect::run(&archive_dir, name)));
    }
    // `--assess-entry`: the triage, step 1 (`00326`). It sits beside `--inspect-archive` because both are
    // read-only over an entry and take a name, and it is ahead of the entry-scoped runs because it decides
    // which chunks the later rounds work on.
    if let Some(name) = &arguments.assess_entry {
        return assess::run(&archive_dir, name, project_dir);
    }
    // `--review-queue`: the reader's queue (`00302`, step 5, feeding `00298`). Read-only over an entry and it takes a
    // name or `all`, so it sits with the two above; it is ahead of the entry-scoped runs because those are the legs
    // that **repair** what the queue names, and the reader decides which of them a page needs.
    if let Some(target) = &arguments.review_queue {
        return review::run(&archive_dir, target);
    }
    // `--redraw-entry`: the vector redraw (`00289`). It sits beside `--assess-entry` because it is entry-scoped and
    // takes a name, and behind it because it *writes* into the entry — the triage decides which chapters the later
    // rounds work on, so the redraw runs over an entry that has already been assessed.
    if let Some(name) = &arguments.redraw_entry {
        return redraw::run(&archive_dir, name);
    }
    // `--layout-entry`: the chapter's formatting (`00379`). It sits **ahead of** the other two because the marks it
    // closes are a line defect and the furniture rules read whole lines — so the marks are settled first and the
    // lines the rules move are the lines the later legs see.
    if let Some(name) = &arguments.layout_entry {
        return layout::run(&archive_dir, name);
    }
    // `--strip-entry`: the page furniture (`00378`). It sits **ahead of** `--restore-entry` because the two work on
    // the same lines in the opposite order — furniture comes out before a line is repaired, and a repaired menu is
    // still a menu. The reader's standard, 2026-12-21: *"the final output is what matters."*
    if let Some(name) = &arguments.strip_entry {
        return strip::run(&archive_dir, name);
    }
    // `--suspicion-entry`: the finished edition, scanned (`00400`). It reads `book.adoc` and **writes nothing but its
    // own report**, so it sits where the assembled book already exists and ahead of the legs that repair — the reader's
    // order, 2026-12-24: a suspicion is confirmed on the page before a rule is changed.
    if let Some(name) = &arguments.suspicion_entry {
        return suspicion::run(&archive_dir, name);
    }
    // `--edition-entry`: the finished edition, read for its shape (`00409`). It writes nothing but `edition.tsv`, so
    // it sits beside `--suspicion-entry` and ahead of the legs that repair.
    if let Some(name) = &arguments.edition_entry {
        return edition::run(&archive_dir, name);
    }
    // `--confirm-entry`: the page confirming a flagged line (`00400`, step 2). It sits **behind** `--suspicion-entry`
    // because the scan raises the suspicion and this leg answers it, and behind the legs that write because the reader's
    // step 4 is a rule change and it is not this one: *"on the first confirmed suspicion … a solution is attempted"* —
    // the confirmation comes first, and one confirmation stands for the whole of its shape.
    if let Some(name) = &arguments.confirm_entry {
        return confirm::run(&archive_dir, name);
    }
    // `--word-splits`: the batched pass over the word pairs the cut left open (`00403`, step 4). It sits **behind**
    // `--recut-entry` because the cut writes the pairs and this leg asks about them, and **behind** the legs that
    // confirm, because the reader's cascade puts the model's cropped page **last**: *"use the model cropped region
    // question as a last resort."*
    if let Some(name) = &arguments.word_splits {
        return word_split::run(&archive_dir, name);
    }
    // `--trace-entry`: the source of a confirmed defect (`00400`, step 3). It sits **behind** `--confirm-entry` because
    // it traces the places that leg confirmed, and **ahead of** the legs that write because step 4's rule change is made
    // against what it measured: *"see if one deterministic rule modification can prevent this minor defect."*
    if let Some(name) = &arguments.trace_entry {
        return trace::run(&archive_dir, name);
    }
    // `--restore-entry`: the line-by-line repair (`00367`). It sits beside `--redraw-entry` because it is
    // entry-scoped and takes a name, and behind it because it *writes* into the chapters — the redraw settles the
    // figures first, so a repair does not write a caption back under a picture that has not been read yet.
    if let Some(name) = &arguments.restore_entry {
        return restore::run(&archive_dir, name);
    }
    // `--check-entry`: the guarantee's check (`00380`). It sits **behind** the three legs that write — format, strip,
    // repair — because a check of what was intended is not a check of what landed, and the reader's answer of
    // 2026-12-21 is that the check runs after every write: *"Yes, 1."*
    if let Some(name) = &arguments.check_entry {
        return check::run(&archive_dir, project_dir, name);
    }
    // `--element-confidence`: the figure Gate B reads (`00397`, step 4). It sits behind `--check-entry` because the two
    // read the same entry the same way and the check is the reader's guarantee, so a run that names what a chapter
    // carries comes first; and behind the legs that write, for the reason the check gives.
    if let Some(name) = &arguments.element_confidence {
        return element_confidence::run(&archive_dir, name);
    }
    // `--element-pass`: the model pass on a crop (`00398`, steps 3 and 4). It sits behind `--element-confidence`
    // because Gate B reads that file's figure and the two must not compute it twice, and behind the legs that write
    // for the reason the check gives.
    if let Some(name) = &arguments.element_pass {
        return element_pass::run(&archive_dir, name, &arguments.read_pages);
    }
    // `--wordlist`: the word list (`00381`). It sits with the entry-scoped runs because it reads the project's own
    // dictionary tree and writes a derived file beside it, and the reader's answer of 2026-12-21 asks for the
    // aggregation by name: *"Will you aggregate them all into a single json or what?"*
    if let Some(root) = &arguments.wordlist {
        return wordlist::run(project_dir, root);
    }
    // `--spellcheck-entry`: the spelling check (`00381`). It sits behind `--wordlist` because it reads the list that
    // command builds, and ahead of the correction it will feed: the reader's rule names every word before any is changed.
    if let Some(name) = &arguments.spellcheck_entry {
        return spellcheck::run(&archive_dir, project_dir, name);
    }
    // `--spelling-entry`: the correction (`00381`). It sits behind the check because the check names every word before
    // any is changed, and behind the writing legs because it edits the same chapters they format.
    if let Some(name) = &arguments.spelling_entry {
        return spelling::run(&archive_dir, project_dir, name);
    }
    // `--read-back-entry`: the page leg (`00290`). It sits behind `--redraw-entry` on purpose — the set it reads is
    // **built from what the redraw wrote** (`figures.tsv`), so the vector pass has to have run first or the pages it
    // would name are not in the entry yet.
    if let Some(name) = &arguments.read_back_entry {
        return read_back::run(&archive_dir, name, &arguments.read_pages);
    }
    // `--keypoints-entry`: the keypoint topics (`00294`). It sits behind the entry-scoped runs because it writes
    // into the entry, and behind `--read-back-entry` because it reads the entry's own map and not the pages that
    // came out of the picture and page legs — the set is generated from the book's text and not from a reading.
    if let Some(name) = &arguments.keypoints_entry {
        return keypoints::run(&archive_dir, name);
    }
    // `--agreement-entry`: the agreement measure (`00296`). It sits behind the entry-scoped runs because it reads the
    // entry's own map and its own original, and after `--read-back-entry` because the two figures answer different
    // questions — this one is a count over the whole book and the read-back is a reading of the hard pages.
    if let Some(name) = &arguments.agreement_entry {
        return agreement::run(&archive_dir, name);
    }
    // `--assemble-entry`: the assembled book (`00341`). It sits behind the entry-scoped runs because it writes into
    // the entry, and behind `--agreement-entry` because the two books are assembled from chapters that have already
    // been cut, assessed and measured — an aggregation of a book that is still being repaired would be stale the day
    // it landed.
    // `--recut-entry`: the chapters cut again over the entry's own structure (`00360`). It sits **ahead of** the
    // assemble because the book is an aggregation of chapters that have already been cut, so one command carrying
    // both flags cuts and then publishes rather than publishing the edition the re-cut is meant to repair.
    // `--describe-figures`: the picture readings (`00376`). It sits **ahead of** the re-cut on purpose — the
    // readings are cached in the entry and the re-cut is what carries them into both editions, so a cut that ran
    // first would publish a book with an empty slot in every picture and no way back.
    if let Some(name) = &arguments.describe_figures {
        return describe::run(&archive_dir, name);
    }
    if let Some(name) = &arguments.recut_entry {
        return recut::run(&archive_dir, project_dir, name);
    }
    // `--replate-entry`: the plates back (`00411`). It sits **behind** `--recut-entry`, which is the leg that reads
    // an entry's own original, and **ahead of** `--assemble-entry`, which is the leg the plates feed — the picture
    // leg runs on masters and an entry whose `figures/` holds only renditions has none (`00404` took them out).
    if let Some(name) = &arguments.replate_entry {
        return replate::run(&archive_dir, name);
    }
    // `--repair-entry`: the scan with a text layer over it (`00347`). It sits **beside** `--replate-entry` and not
    // ahead of it, because the two read the same archived original for different things — this one writes a layer
    // over the pages and that one writes the plates back into `figures/` — and neither writes what the other reads.
    if let Some(name) = &arguments.repair_entry {
        return repair::run(&archive_dir, name);
    }
    if let Some(name) = &arguments.assemble_entry {
        return assemble::run(&archive_dir, name);
    }
    // **`--publish-entry` sits behind `--assemble-entry`** (`00368`), because it publishes the assembled book and the
    // assembly is its source — the run assembles rather than reading the two files, so the artefacts cannot come from
    // two assemblies that disagree.
    if let Some(name) = &arguments.publish_entry {
        return publish::run(&archive_dir, name);
    }
    // **`--title-gap` reads the entry's own two copies** (`00399`), and it is deterministic: no model runs, so the
    // pattern the vision pass opened is caught on the next run with nothing running.
    if let Some(name) = &arguments.title_gap {
        return titles::run(&archive_dir, name);
    }
    // `--route-pages`: the router (`00326`, round 3½). It sits ahead of the entry-scoped runs because it reads the
    // **document** and not an entry, and because every leg after it is aimed by the classes it returns.
    if let Some(source) = &arguments.route_pages {
        let target = arguments.output.clone().unwrap_or_else(|| project_dir.to_path_buf());
        return route::run(Path::new(source), &target);
    }
    if let Some(name) = &arguments.build_index {
        return index::run(&archive_dir, name, arguments.dry_run);
    }
    if arguments.cleanup_superseded {
        return superseded::cleanup(&archive_dir, arguments.dry_run);
    }
    if arguments.prune_superseded {
        return superseded::prune(&archive_dir, arguments.dry_run);
    }
    if let Some(name) = &arguments.migrate_cksum {
        return migrate::run(&archive_dir, name, arguments.dry_run);
    }
    if let Some(name) = &arguments.compress_archive {
        return compress::run(&archive_dir, name, arguments.dry_run);
    }
    if arguments.quality_report {
        return Ok(exit_code(quality::run(&archive_dir)));
    }

    // A directory of documents, through the same pipeline (task 00244, Phase 7).
    if arguments.process_dir.is_some() {
        return batch::run(arguments, project_dir);
    }

    // `--chat`: retrieval, scoring and the citation are `crates/chat`; this command prints the
    // hits, which is what `chat_query` does. The grounded answer is `crunche.sh`'s job, not this.
    if let Some((document, question)) = &arguments.chat {
        return chat::run(&archive_dir, document, question);
    }

    // `--summarize-entry`: the standalone summariser on an entry already archived
    // (`_python_scripts/summarizing/summarize.py <archive_dir>`). It sits with `--chat` because both are
    // entry-scoped commands that take no input file, and ahead of the positional because a line
    // carrying both is a summarising run, not an ingest.
    if let Some(name) = &arguments.summarize_entry {
        return summarise::run(&archive_dir, name, arguments.output.as_deref());
    }

    // `--polished-entry`: Pass 1 over an entry already archived
    // (`_python_scripts/processing/editorial.py <archive_dir>`), beside `--summarize-entry` for the same
    // reason — an entry-scoped command that takes no input file.
    if let Some(name) = &arguments.polished_entry {
        return polished::run(&archive_dir, name, arguments.output.as_deref());
    }

    // `--chunk FILE`: `_python_scripts/chunking/toc_chunker.py`, the standalone chunking command over one
    // document. It carries its own file rather than reading the positional, so it is checked ahead
    // of the ingest branch — the same reason `--summarize-entry` sits here — and the file's own
    // checks (missing, not a PDF) are the command's, not this dispatch's.
    if let Some(file) = &arguments.chunk {
        return chunk::run(Path::new(file), arguments.output.as_deref(), arguments.verbose, project_dir, arguments.ocr);
    }

    // `--estimate FILE`: the duration, before the run (`00261`). It reads the document's pages and prices
    // them, and runs no leg — so it sits ahead of the ingest branch, which would do the work.
    if arguments.estimate {
        if let Some(input) = &arguments.input_file {
            return Ok(estimate::run(Path::new(input)));
        }
        println!("  ✗ --estimate takes a document");
        return Ok(2);
    }

    // `--phases FILE`: the phase schedule, before the run (`00274`). It answers *what runs, in what
    // order, holding what* where `--estimate` answers *how long*, and it runs no leg — so it sits
    // beside the estimate and ahead of the ingest branch, which would do the work.
    if arguments.phases {
        if let Some(input) = &arguments.input_file {
            return Ok(phases::run(Path::new(input)));
        }
        println!("  ✗ --phases takes a document");
        return Ok(2);
    }

    // `--run FILE`: the phases, driven (`00274`, step 5). `--phases` prices a book against the measured
    // rates; this walks the same schedule and runs it, so the seconds it prints are measured and not
    // priced. `--output DIR` names the work directory the artefacts and the carried job state go into.
    if arguments.run {
        if let Some(input) = &arguments.input_file {
            return run::run(Path::new(input), arguments.output.as_deref(), run::budget_from_environment());
        }
        println!("  ✗ --run takes a document");
        return Ok(2);
    }

    // `--floor`: the hardware budget and the models on disk against it (`00281`). It takes no document
    // and runs no leg — the floor is a fact about the install, like `--estimate` and `--phases` — so it
    // sits with them and ahead of the ingest branch, which would do the work.
    if arguments.floor {
        return Ok(floor::run());
    }

    // A document, through the whole pipeline. `--summarize` defaults on, as argparse declares
    // it, and `--polished` defers it until Pass 1.
    if let Some(input) = &arguments.input_file {
        let path = Path::new(input);
        if !path.exists() {
            println!("  ✗ File not found: {input}");
            return Ok(1);
        }
        let result = ingest::document(&batch::request_for(path, project_dir, arguments))?;
        println!("\nStatus: {}", result.status);
        if let Some(archive) = &result.archive {
            println!("Archive location: {}", archive.display());
        }
        // `--polished`: Pass 1 over the committed entry, then Pass 2 from the polished chapters
        // when summarising was asked for. The script runs both inside one `try`, so a failure in
        // either is reported the same way and exits 1 — `crunch.py:2173-2184`.
        if arguments.polished {
            if let Err(error) = polished_pass(result.archive.as_deref(), arguments.summarize.unwrap_or(true)) {
                println!("  ✗ Polished pipeline failed: {error}");
                return Ok(1);
            }
        }
        return Ok(exit_code(matches!(result.status.as_str(), "processed" | "cached")));
    }

    println!("  ✗ Nothing to do: pass a command, or --help for the list");
    Ok(1)
}

/// Pass 1 and, when summarising was asked for, Pass 2 — the ingest path's `--polished` tail. An
/// entry with no archive (a cached entry that resolves to none, or a failed run) has nothing to
/// copy-edit, and the pass is skipped rather than reported.
fn polished_pass(archive: Option<&Path>, summarise: bool) -> Result<()> {
    let archive = match archive {
        Some(archive) => archive,
        None => return Ok(()),
    };
    let config = llm::Config::from_environment();
    polished::pass_one(archive)?;
    if summarise {
        let outcome = summarize::polished::run(archive, &config, true, &|_, _, _| {})?;
        println!("  ✓ Pass 2 summaries: wrote {} ({} chapters)", archive.join("_Summary.md").display(), outcome.chapters);
    }
    Ok(())
}

