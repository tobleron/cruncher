#!/usr/bin/env python3
"""Frontend stylesheet check for the Svelte app (task 00213, narrowed by 00234).

The live frontend is `ui/frontend/src`. This module brace-checks every
stylesheet there (plus any Svelte `<style>` block), comment- and string-aware:
an unbalanced brace silently kills every rule after it, so it fails CI instead
of shipping.

History: until task 00234 this script also extracted the inline `<script>` of
the Python page (`_python_scripts/templates/page.html`), ran `node --check` on it and
cross-checked its inline handlers, element ids and placeholders (task 0109).
That page and its server were retired with the app and removed on 2026-12-23 (task `00395`), so only the
stylesheet pass remains over live code; it needs no Node.

Usage:
    python _python_scripts/check_frontend.py [--src DIR]
"""

from __future__ import annotations

import argparse
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
FRONTEND_SRC = ROOT / "ui" / "frontend" / "src"
STYLE_BLOCK_RE = re.compile(r"<style[^>]*>(.*?)</style>", re.IGNORECASE | re.DOTALL)


def css_brace_issues(text: str, source: str = "<css>") -> list[str]:
    """Brace-balance issues in one CSS text (task 00213).

    Comment- and string-aware: braces inside /* ... */ comments and quoted
    values (``content: "{"``) do not count. Reports an unmatched closing
    brace with its line, or unclosed opening braces at end of text with the
    line of the earliest one left open. Unterminated comments/strings are
    reported too — either would silently swallow the rest of the file.
    """
    issues: list[str] = []
    stack: list[int] = []  # line numbers of currently open braces
    i, line, n = 0, 1, len(text)
    state = None  # None | "comment" | quote char
    state_line = 0
    while i < n:
        ch = text[i]
        nxt = text[i + 1] if i + 1 < n else ""
        if ch == "\n":
            line += 1
            i += 1
            continue
        if state == "comment":
            if ch == "*" and nxt == "/":
                state = None
                i += 2
                continue
            i += 1
            continue
        if state in ("'", '"'):
            if ch == "\\":
                i += 2
                continue
            if ch == state:
                state = None
            i += 1
            continue
        if ch == "/" and nxt == "*":
            state, state_line = "comment", line
            i += 2
            continue
        if ch in ("'", '"'):
            state, state_line = ch, line
            i += 1
            continue
        if ch == "{":
            stack.append(line)
        elif ch == "}":
            if stack:
                stack.pop()
            else:
                issues.append(f"{source}: line {line}: unmatched closing brace '}}'")
        i += 1
    if state == "comment":
        issues.append(f"{source}: line {state_line}: unterminated comment")
    elif state in ("'", '"'):
        issues.append(f"{source}: line {state_line}: unterminated string")
    if stack:
        issues.append(
            f"{source}: {len(stack)} unclosed opening brace(s), earliest at line {stack[0]}"
        )
    return issues


def check_css(src_root: Path = None) -> tuple[list[str], int]:
    """Brace-balance check over every stylesheet under the frontend source.

    Covers ``.css`` files and any Svelte ``<style>`` blocks. Returns
    (issues, files_checked) where a Svelte file with a style block counts once
    per block.
    """
    if src_root is None:
        src_root = FRONTEND_SRC
    issues: list[str] = []
    checked = 0
    if not src_root.is_dir():
        return [f"stylesheet root missing: {src_root}"], 0
    for path in sorted(src_root.rglob("*.css")):
        checked += 1
        issues += css_brace_issues(path.read_text(encoding="utf-8"),
                                   source=str(path.relative_to(ROOT)) if path.is_relative_to(ROOT) else str(path))
    for path in sorted(src_root.rglob("*.svelte")):
        text = path.read_text(encoding="utf-8")
        for match in STYLE_BLOCK_RE.finditer(text):
            checked += 1
            start_line = text.count("\n", 0, match.start(1)) + 1
            block_issues = css_brace_issues(match.group(1), source=f"{path.name} <style>")
            # Rebase block-relative lines onto the component's lines.
            for issue in block_issues:
                rebased = re.sub(r"line (\d+)", lambda m: f"line {int(m.group(1)) + start_line - 1}", issue)
                issues.append(f"{path.relative_to(ROOT) if path.is_relative_to(ROOT) else path}: {rebased}")
    return issues, checked


def main(argv=None) -> int:
    parser = argparse.ArgumentParser(
        description="Brace-balance check for the frontend stylesheets (task 00213)."
    )
    parser.add_argument("--src", type=Path, default=FRONTEND_SRC,
                        help=f"frontend source root (default: {FRONTEND_SRC})")
    args = parser.parse_args(argv)

    issues, checked = check_css(args.src)
    print(f"css: {checked} stylesheet(s) brace-checked under {args.src}")
    for issue in issues:
        print(f"ISSUE {issue}")
    print(f"checked={checked} issues={len(issues)}")
    return 1 if issues else 0


if __name__ == "__main__":
    sys.exit(main())
