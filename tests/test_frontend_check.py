"""Regression tests for the frontend stylesheet check CI runs (tasks 00213/00234).

`_python_scripts/check_frontend.py` used to pin the inline-script wiring of the Python
page; that page retired to legacy/web_app/ with its server (task 00234), so
what remains is the brace-balance pass over the live Svelte stylesheets.
"""

import sys
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "_python_scripts"))

import check_frontend  # noqa: E402


class TestCssBraceCheck(unittest.TestCase):
    """Task 00213: stylesheet brace balance, comment- and string-aware."""

    def test_shipped_stylesheets_pass(self):
        issues, checked = check_frontend.check_css()
        self.assertEqual(issues, [])
        self.assertGreaterEqual(checked, 15, "the frontend stylesheets should all be checked")

    def test_cli_exit_code(self):
        self.assertEqual(check_frontend.main([]), 0)

    def test_cli_reports_a_missing_root(self):
        self.assertEqual(check_frontend.main(["--src", "/nonexistent/css-root-00213"]), 1)

    def test_unclosed_brace_reports_earliest_line(self):
        issues = check_frontend.css_brace_issues(".a {\n  color: red;\n", source="x.css")
        self.assertTrue(any("unclosed" in i and "line 1" in i for i in issues), issues)

    def test_unmatched_closing_brace_reports_its_line(self):
        issues = check_frontend.css_brace_issues(".a { color: red; }\n}\n", source="x.css")
        self.assertTrue(any("unmatched closing brace" in i and "line 2" in i for i in issues), issues)

    def test_braces_in_comments_and_strings_do_not_count(self):
        css = '/* { {{ */\n.a::after { content: "{"; }\n.b { content: \'}\'; }\n'
        self.assertEqual(check_frontend.css_brace_issues(css, source="x.css"), [])

    def test_unterminated_comment_is_reported(self):
        issues = check_frontend.css_brace_issues(".a {}\n/* never closed {", source="x.css")
        self.assertTrue(any("unterminated comment" in i and "line 2" in i for i in issues), issues)

    def test_svelte_style_block_is_checked_with_component_lines(self):
        import tempfile
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / "Comp.svelte").write_text(
                "<script>let x = 1</script>\n<style>\n.a { color: red;\n</style>\n",
                encoding="utf-8",
            )
            issues, checked = check_frontend.check_css(root)
            self.assertEqual(checked, 1)
            self.assertTrue(any("unclosed" in i and "line 3" in i for i in issues), issues)

    def test_missing_stylesheet_root_is_reported(self):
        issues, checked = check_frontend.check_css(Path("/nonexistent/css-root-00213"))
        self.assertEqual(checked, 0)
        self.assertTrue(any("missing" in i for i in issues), issues)


if __name__ == "__main__":
    unittest.main()
