//! `crunch chat …` (task 00244, Phase 7): the grounded answer, the chunk listing, the document
//! listing and the read-eval-print loop — `_python_scripts/chat/cli.py`'s printers over
//! `crates/chat::Engine`.
//!
//! `_python_scripts/crunche.sh chat` runs this. The answer comes from the same path the web app uses:
//! complete generated summaries when every selected document has one, ranked raw chunks as the
//! fallback, and the model's answer with the sources it was given.
//!
//! Every printer is the Python one, line for line, including its `'=' * 60` headers and the
//! `Source: … · … · physical pages [a, b] · chunk.md` line — the console output is what a reader
//! compares a run against, so it is part of the port rather than a convenience.

use std::io::{BufRead, Write};

use anyhow::Result;

use chat::Engine;

/// `show_answer`'s default retrieval depth: three chunks.
const TOP_N: usize = 3;

/// Print an answer with the grounded retrieval path, or the failure where the answer would be.
pub fn show_answer(engine: &Engine, document: &str, question: &str) -> i32 {
    let result = engine.answer_question(&[document.to_string()], question, &[], TOP_N, None);
    let result = match result {
        Ok(result) => result,
        // `except RuntimeError`: the line the script prints when the endpoint did not answer,
        // with a blank line before it, and an exit code of 0 — `main()` returns either way.
        Err(error) => {
            println!("\n  {error}");
            return 0;
        }
    };
    println!("\n{}", "=".repeat(60));
    println!("Query: {question}");
    println!("{}", "=".repeat(60));
    println!();
    println!("{}\n", result.answer);
    for source in &result.sources {
        // `f"physical pages {source['pages']}"` prints a Python list, so the pair is bracketed.
        let page_text = match source.pages {
            Some([start, end]) => format!("physical pages [{start}, {end}]"),
            None => "map evidence".to_string(),
        };
        println!("Source: {} · {} · {} · {}", source.document, source.title, page_text, source.chunk);
    }
    0
}

/// List every chunk of a document with its title and size.
pub fn list_chunks(archive_dir: &std::path::Path, document: &str) -> i32 {
    let entry = match chat::ArchiveEntry::resolve(archive_dir, document) {
        Ok(entry) => entry,
        Err(_) => {
            println!("  No chunks directory found for: {document}");
            return 0;
        }
    };
    if !entry.has_chunks() {
        println!("  No chunks directory found for: {document}");
        return 0;
    }
    println!("\nChunks for '{document}':");
    for name in entry.chunk_names() {
        let content = entry.read_text(&format!("chunks_adoc/{name}")).unwrap_or_default();
        let title = content.lines().next().unwrap_or("").trim_start_matches(['#', ' ']).trim().to_string();
        let size = entry.read_bytes(&format!("chunks_adoc/{name}")).map(|bytes| bytes.len()).unwrap_or(0);
        println!("  {name}");
        println!("    Title: {title}");
        println!("    Size: {} bytes", thousands(size));
    }
    println!();
    0
}

/// `f"{size:,}"`: the size with thousands separators.
fn thousands(size: usize) -> String {
    let digits = size.to_string();
    let mut grouped = String::with_capacity(digits.len() + digits.len() / 3);
    for (position, character) in digits.chars().enumerate() {
        if position > 0 && (digits.len() - position).is_multiple_of(3) {
            grouped.push(',');
        }
        grouped.push(character);
    }
    grouped
}

/// List every archived document with its chunk count.
pub fn list_documents(archive_dir: &std::path::Path) -> i32 {
    println!("\n{}", "=".repeat(60));
    println!("Available Documents");
    println!("{}", "=".repeat(60));
    println!();

    let listing = std::fs::read_dir(archive_dir);
    let Ok(listing) = listing else {
        println!("  No archives found.");
        return 0;
    };
    let mut entries: Vec<std::path::PathBuf> = listing
        .filter_map(Result::ok)
        .map(|child| child.path())
        .filter(|path| path.is_dir() && path.file_name().map(|name| name != "_templates").unwrap_or(true))
        .collect();
    entries.sort();

    let mut count = 0usize;
    for path in &entries {
        let name = path.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default();
        let chunks = std::fs::read_dir(path.join("chunks_adoc"))
            .map(|listing| {
                listing
                    .filter_map(Result::ok)
                    .filter(|child| child.path().extension().map(|extension| extension == "md").unwrap_or(false))
                    .count()
            })
            .unwrap_or(0);
        println!("  {name}  ({chunks} chunks)");
        count += 1;
    }
    println!("\nTotal: {count} document(s)");
    0
}

/// The read-eval-print loop: `list`, `help`, `quit`, and everything else is a question.
pub fn interactive(archive_dir: &std::path::Path, document: &str) -> i32 {
    let engine = Engine::new(archive_dir);
    println!("\n{}", "=".repeat(60));
    println!("Chat with: {document}");
    println!("{}", "=".repeat(60));
    println!("Type your question and press Enter.");
    println!("Type 'quit' or 'exit' to end.");
    println!("Type 'list' to see available chunks.");
    println!("Type 'help' for more commands.\n");

    let stdin = std::io::stdin();
    let mut lines = stdin.lock().lines();
    loop {
        let question = match ask(&mut lines) {
            Some(question) => question,
            // EOF or an interrupt: the loop ends the way the script's does.
            None => {
                println!("\nGoodbye!");
                return 0;
            }
        };
        if question.is_empty() {
            continue;
        }
        match question.to_lowercase().as_str() {
            "quit" | "exit" | "q" => {
                println!("Goodbye!");
                return 0;
            }
            "list" => {
                list_chunks(archive_dir, document);
                continue;
            }
            "help" => {
                println!("\nCommands:");
                println!("  <question>  — Ask a question about the document");
                println!("  list        — List available chunks");
                println!("  help        — Show this help");
                println!("  quit        — Exit chat");
                println!();
                continue;
            }
            _ => {}
        }
        show_answer(&engine, document, &question);
    }
}

/// One line of input, trimmed, or `None` at end of input.
fn ask(lines: &mut std::io::Lines<std::io::StdinLock<'_>>) -> Option<String> {
    print!("Q: ");
    let _ = std::io::stdout().flush();
    match lines.next() {
        Some(Ok(line)) => Some(line.trim().to_string()),
        _ => None,
    }
}

/// Run one `crunch chat …` line.
pub fn run(archive_dir: &std::path::Path, command: &crate::chat_args::ChatCommand) -> Result<i32> {
    let archive_dir = command.archive_dir.as_deref().unwrap_or(archive_dir);
    if command.list_documents {
        return Ok(list_documents(archive_dir));
    }
    if let Some(document) = &command.interactive {
        return Ok(interactive(archive_dir, document));
    }
    if let (Some(document), Some(question)) = (&command.document, &command.question) {
        let engine = Engine::new(archive_dir);
        return Ok(show_answer(&engine, document, question));
    }
    if let Some(document) = &command.document {
        return Ok(list_chunks(archive_dir, document));
    }
    println!("{}", crate::chat_args::usage());
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_size_is_grouped_in_thousands() {
        assert_eq!(thousands(0), "0");
        assert_eq!(thousands(999), "999");
        assert_eq!(thousands(1_000), "1,000");
        assert_eq!(thousands(1_234_567), "1,234,567");
    }
}