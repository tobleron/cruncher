#!/usr/bin/env python3
"""
cli.py — the chat command line (task 00247).

The command surface that `_python_scripts/crunche.sh chat` runs: argument parsing, the
read-eval-print loop, and the printers that list documents, list chunks and show
an answer with its sources. Split out of `chat.py` by recurring `00001` so the
file left behind is the chat engine and nothing else — `chat.py` keeps
`main()` and the `__main__` guard, which is what the shell script invokes.

The engine is injected: every function here takes a `DocumentChat` and calls its
public methods, so nothing in this module reaches into the archive.
"""

from __future__ import annotations

import argparse
from pathlib import Path
from textwrap import dedent


def show_answer(chat, doc_name: str, question: str, top_n: int = 3):
    """Print an answer with the same grounded retrieval path used by the web app."""
    try:
        result = chat.answer_question([doc_name], question, top_n=top_n)
    except RuntimeError as exc:
        print(f"\n  {exc}")
        return
    print(f"\n{'='*60}")
    print(f"Query: {question}")
    print(f"{'='*60}\n")
    print(result["answer"] + "\n")
    for source in result["sources"]:
        page_text = f"physical pages {source['pages']}" if source.get("pages") else "map evidence"
        print(f"Source: {source['document']} · {source['title']} · {page_text} · {source['chunk']}")


def list_chunks(chat, doc_name: str):
    """List all chunks for a document."""
    archive_path = chat._archive_path(doc_name)
    chunks_dir = archive_path / "chunks_adoc"

    if not chunks_dir.exists():
        print(f"  No chunks directory found for: {doc_name}")
        return

    print(f"\nChunks for '{doc_name}':")
    for chunk_file in sorted(chunks_dir.glob("*.md")):
        content = chunk_file.read_text(encoding="utf-8")
        first_line = content.split("\n")[0]
        title = first_line.strip("# ").strip()
        size = chunk_file.stat().st_size
        print(f"  {chunk_file.name}")
        print(f"    Title: {title}")
        print(f"    Size: {size:,} bytes")
    print()


def list_documents(chat):
    """List all archived documents."""
    print(f"\n{'='*60}")
    print(f"Available Documents")
    print(f"{'='*60}\n")

    if not chat.archive_dir.exists():
        print("  No archives found.")
        return

    count = 0
    for entry in sorted(chat.archive_dir.iterdir()):
        if entry.is_dir() and entry.name != "_templates":
            chunks_dir = entry / "chunks_adoc"
            chunk_count = len(list(chunks_dir.glob("*.md"))) if chunks_dir.exists() else 0
            print(f"  {entry.name}  ({chunk_count} chunks)")
            count += 1

    print(f"\nTotal: {count} document(s)")


def interactive(chat, doc_name: str):
    """Start an interactive chat session."""
    print(f"\n{'='*60}")
    print(f"Chat with: {doc_name}")
    print(f"{'='*60}")
    print(f"Type your question and press Enter.")
    print(f"Type 'quit' or 'exit' to end.")
    print(f"Type 'list' to see available chunks.")
    print(f"Type 'help' for more commands.\n")

    while True:
        try:
            question = input("Q: ").strip()
        except (EOFError, KeyboardInterrupt):
            print("\nGoodbye!")
            break

        if not question:
            continue

        if question.lower() in ("quit", "exit", "q"):
            print("Goodbye!")
            break

        if question.lower() == "list":
            list_chunks(chat, doc_name)
            continue

        if question.lower() == "help":
            print("\nCommands:")
            print("  <question>  — Ask a question about the document")
            print("  list        — List available chunks")
            print("  help        — Show this help")
            print("  quit        — Exit chat")
            print()
            continue

        # Process question
        show_answer(chat, doc_name, question)


def main(document_chat, argv=None):
    """Parse the command line and drive the engine.

    `document_chat` is the class (`chat.DocumentChat`), injected by the caller:
    running `chat.py` as a script puts `_python_scripts/chat/` first on `sys.path`, so
    `import chat` resolves to `chat.py` and not to the package — a module here
    cannot import the engine back, and does not need to.
    """
    parser = argparse.ArgumentParser(
        description="Chat with processed documents",
        formatter_class=argparse.RawDescriptionHelpFormatter,
        epilog=dedent("""\
            Examples:
              %(prog)s document_name "What is the main topic?"
              %(prog)s --interactive document_name
              %(prog)s --list
        """),
    )
    parser.add_argument("doc_name", nargs="?", help="Document name (archive directory)")
    parser.add_argument("question", nargs="?", help="Question to ask")
    parser.add_argument("--interactive", "-i", help="Start interactive chat with document")
    parser.add_argument("--list", "-l", action="store_true", help="List available documents")
    parser.add_argument("--archive-dir", "-a", default="archive", help="Archive directory path")

    args = parser.parse_args(argv)

    archive_path = Path(args.archive_dir) if args.archive_dir else Path("archive")
    chat = document_chat(archive_path)

    if args.list:
        list_documents(chat)
        return

    if args.interactive:
        interactive(chat, args.interactive)
        return

    if args.doc_name and args.question:
        show_answer(chat, args.doc_name, args.question)
        return

    if args.doc_name:
        list_chunks(chat, args.doc_name)
        return

    parser.print_help()