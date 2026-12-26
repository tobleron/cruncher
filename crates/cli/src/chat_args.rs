//! The chat command line (task 00244, Phase 7).
//!
//! `_python_scripts/chat/cli.py`'s argparse declaration, which `_python_scripts/crunche.sh chat` runs: a
//! document, a question, `--interactive`, `--list` and `--archive-dir`. It is a **subcommand**
//! of `crunch` rather than a set of `crunch.py` flags, because the two command lines belong to
//! two different scripts and one binary now carries both — `crunch --chat DOC QUESTION` stays
//! `chat_query`'s retrieval print, and `crunch chat …` is the grounded answer.
//!
//! The parse is by hand, as `args::parse` is: the same names, the same arities, the same
//! precedence — `--list` first, then `--interactive`, then a document with a question, then a
//! document alone (which lists its chunks), then the help.

use std::path::PathBuf;

/// One `crunch chat …` command line.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ChatCommand {
    pub document: Option<String>,
    pub question: Option<String>,
    /// `--interactive DOC`: the read-eval-print loop over one document.
    pub interactive: Option<String>,
    /// `--list` / `-l`: every archived document.
    pub list_documents: bool,
    /// `--archive-dir` / `-a`, defaulting to `archive`.
    pub archive_dir: Option<PathBuf>,
}

const USAGE: &str = "\
usage: crunch chat [-h] [--interactive DOC_NAME] [--list] [--archive-dir DIR] \
[doc_name] [question]

Chat with processed documents

positional arguments:
  doc_name            Document name (archive directory)
  question            Question to ask

options:
  -h, --help          show this help message and exit
  --interactive, -i   Start interactive chat with document
  --list, -l          List available documents
  --archive-dir, -a   Archive directory path (default: archive)

Examples:
  crunch chat document_name \"What is the main topic?\"
  crunch chat --interactive document_name
  crunch chat --list
";

/// Parse the arguments after the `chat` word. `argv` excludes both.
pub fn parse(argv: &[String]) -> crate::args::Outcome {
    let mut command = ChatCommand::default();
    let mut positional: Vec<String> = Vec::new();
    let mut index = 0;
    while index < argv.len() {
        let flag = argv[index].as_str();
        index += 1;
        match flag {
            "-h" | "--help" => return help(),
            "--interactive" | "-i" => match argv.get(index) {
                Some(document) => {
                    command.interactive = Some(document.clone());
                    index += 1;
                }
                None => return error("--interactive", "expected one value"),
            },
            "--list" | "-l" => command.list_documents = true,
            "--archive-dir" | "-a" => match argv.get(index) {
                Some(directory) => {
                    command.archive_dir = Some(PathBuf::from(directory));
                    index += 1;
                }
                None => return error("--archive-dir", "expected one value"),
            },
            other if other.starts_with('-') && other.len() > 1 => return error(other, "unrecognized"),
            other => positional.push(other.to_string()),
        }
    }
    let mut remaining = positional.into_iter();
    command.document = remaining.next();
    command.question = remaining.next();
    crate::args::Outcome {
        arguments: Some(crate::args::Arguments { chat_session: Some(command), ..crate::args::Arguments::default() }),
        exit_code: 0,
        message: None,
    }
}

fn help() -> crate::args::Outcome {
    crate::args::Outcome { arguments: None, exit_code: 0, message: Some(USAGE.to_string()) }
}

fn error(flag: &str, why: &str) -> crate::args::Outcome {
    crate::args::Outcome {
        arguments: None,
        exit_code: 2,
        message: Some(format!("crunch chat: error: argument {flag}: {why}")),
    }
}

/// The help text, for a line that carries neither a document nor a flag.
pub fn usage() -> &'static str {
    USAGE
}

#[cfg(test)]
mod tests {
    use super::*;

    fn owned(flags: &[&str]) -> Vec<String> {
        flags.iter().map(|flag| (*flag).to_string()).collect()
    }

    #[test]
    fn a_document_and_question_parse_positionally() {
        let outcome = parse(&owned(&["book", "What does chapter 3 argue?"]));
        let command = outcome.arguments.expect("parses").chat_session.expect("a chat command");
        assert_eq!(command.document.as_deref(), Some("book"));
        assert_eq!(command.question.as_deref(), Some("What does chapter 3 argue?"));
        assert!(!command.list_documents);
    }

    #[test]
    fn the_short_flags_and_the_archive_directory_parse() {
        let command = parse(&owned(&["-l"])).arguments.expect("parses").chat_session.expect("parses");
        assert!(command.list_documents);
        let command = parse(&owned(&["-i", "book"])).arguments.expect("parses").chat_session.expect("parses");
        assert_eq!(command.interactive.as_deref(), Some("book"));
        let command = parse(&owned(&["-a", "other/archive", "book", "why?"]))
            .arguments.expect("parses").chat_session.expect("parses");
        assert_eq!(command.archive_dir.as_deref(), Some(std::path::Path::new("other/archive")));
    }

    #[test]
    fn a_flag_with_no_value_is_an_error_and_help_exits_zero() {
        assert_eq!(parse(&owned(&["--interactive"])).exit_code, 2);
        let help = parse(&owned(&["--help"]));
        assert_eq!(help.exit_code, 0);
        assert!(help.message.expect("help text").contains("Chat with processed documents"));
    }
}