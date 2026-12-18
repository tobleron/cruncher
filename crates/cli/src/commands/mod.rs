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
pub mod batch;
pub mod chat;
/// The standalone chunker, `legacy/scripts/chunking/toc_chunker.py`. The name is the command's own and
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
    let archive_dir = project_dir.join("archive");

    // `crunch chat …`: `legacy/scripts/chat/cli.py`'s command line over `crates/chat::Engine`. It is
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
    // (`legacy/scripts/summarizing/summarize.py <archive_dir>`). It sits with `--chat` because both are
    // entry-scoped commands that take no input file, and ahead of the positional because a line
    // carrying both is a summarising run, not an ingest.
    if let Some(name) = &arguments.summarize_entry {
        return summarise::run(&archive_dir, name, arguments.output.as_deref());
    }

    // `--polished-entry`: Pass 1 over an entry already archived
    // (`legacy/scripts/processing/editorial.py <archive_dir>`), beside `--summarize-entry` for the same
    // reason — an entry-scoped command that takes no input file.
    if let Some(name) = &arguments.polished_entry {
        return polished::run(&archive_dir, name, arguments.output.as_deref());
    }

    // `--chunk FILE`: `legacy/scripts/chunking/toc_chunker.py`, the standalone chunking command over one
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

