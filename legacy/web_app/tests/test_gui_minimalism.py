"""Regression tests for task 099: GUI minimalism + button-location optimization.

Covers the conservative, feature-preserving changes to the GUI host
(scripts/templates/page.html):
  - removed redundant chrome (onboarding block, telemetry "Time" stat, sampleQ button)
  - button placement/spacing normalized (panel-toggle spacing rule, no inline
    margin-top:8px on lower panel toggles)

DOM is built by page.html's own JS, and live loopback HTTP is limited by the
sandbox (PermissionError: Operation not permitted), so behavior checks are
structural (template/element presence + wiring presence) rather than live.
"""

import sys
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "scripts"))
sys.path.insert(0, str(ROOT / "legacy" / "web_app"))

import webserver  # noqa: E402


def _read_page_template():
    return (Path(webserver.__file__).resolve().parent / "templates" / "page.html").read_text(encoding="utf-8")


class GuiMinimalismTests(unittest.TestCase):
    def test_page_template_still_matches_served_page(self):
        template = _read_page_template()
        expected = template.replace("__CHAT_HISTORY_LIMIT__", str(webserver.CHAT_HISTORY_LIMIT))
        self.assertEqual(webserver.PAGE, expected)
        self.assertNotIn("__CHAT_HISTORY_LIMIT__", webserver.PAGE)

    def test_removed_chrome_is_gone(self):
        template = _read_page_template()
        # Onboarding block (heading + <ol> + sampleQ button) removed.
        self.assertNotIn('id="onboarding"', template)
        self.assertNotIn('sampleQ', template)
        # Telemetry strip: the decorative Time stat and its statTime binding removed.
        self.assertNotIn("Time:", template)
        self.assertNotIn('id="statTime"', template)

    def test_task118_text_and_control_cuts(self):
        """Task 118: the visible-word and control-count cuts stay cut."""
        template = _read_page_template()
        # Text: sub-labels, the marketing heading, and the long empty-state copy.
        for gone in ("local documents", "Runs on this machine", "Chat with your documents",
                     "Upload a document or select one from the archived library"):
            self.assertNotIn(gone, template)
        # Six always-visible shortcut hints became title/aria-keyshortcuts.
        self.assertNotIn('class="shortcut-hint"', template)
        self.assertIn('aria-keyshortcuts="Ctrl+N"', template)
        self.assertIn('aria-keyshortcuts="Ctrl+T"', template)
        # The theme toggle is an icon control in the header, not a sidebar button.
        self.assertIn('<button id="themeToggle" class="icon-btn"', template)
        # The composer carries one labelled button; the rest are icons or typed.
        self.assertIn('<button id="send" type="submit">Send</button>', template)
        self.assertIn("'/copy'", template)
        self.assertIn("'/compact'", template)
        # Select all / Clear is one control; Sort/Group/All-versions are collapsed.
        self.assertIn('<details id="libViewOpts"', template)

    def test_task118_terminal_jobs_do_not_lock_chat(self):
        """Task 118: a job the server calls finished must not block the composer.

        The server's finished set (webserver.summarization_active) is
        completed / completed_with_warnings / failed / interrupted / cancelled.
        The page must agree, or an interrupted job parks the composer disabled
        for the life of the process.
        """
        page = webserver.PAGE
        self.assertIn("'completed','completed_with_warnings','failed','interrupted','cancelled'", page)

    def test_button_surface_present_desktop(self):
        template = _read_page_template()
        # Sidebar top: new chat + theme toggle.
        for fid in ("newChat", "themeToggle"):
            self.assertIn(f'id="{fid}"', template)
        # Panel toggles (side-bottom).
        for fid in ("toggleLib", "toggleUpload", "toggleModes", "toggleSettings"):
            self.assertIn(f'id="{fid}"', template)
        # Composer / main actions.
        for fid in ("chatStatus", "chatForm", "question", "send", "copyConv", "stopStream",
                    "compactChat", "compactionProgress", "compactionBar", "compactionStatus",
                    "llmStats", "statState", "statModel", "statPrompt", "statGen",
                    "statTps", "contextMeter", "statCtx"):
            self.assertIn(f'id="{fid}"', template)
        # FAB + drag overlay.
        for fid in ("fabScroll", "dropOverlay"):
            self.assertIn(f'id="{fid}"', template)
        # Library panel actions. Task 118 retired #deselectAll (one state-aware
        # select-all/clear control replaces the pair) and folded Sort/Group/
        # All-versions behind #libViewOpts.
        for fid in ("docSearch", "docSearchAll", "showAllVersions", "docSearchResults",
                    "docSort", "docGroup", "docs", "bookContext", "refresh",
                    "selectAll", "summarizeSelected", "docCount", "libViewOpts"):
            self.assertIn(f'id="{fid}"', template)
        self.assertNotIn('id="deselectAll"', template)
        # Upload panel actions.
        for fid in ("drop", "files", "filelist", "summarize", "ocr", "upload",
                    "clearJobs", "jobs"):
            self.assertIn(f'id="{fid}"', template)
        # Modes panel actions.
        for fid in ("modeState", "nn", "modeKeypoints", "modeConcise",
                    "modeDeepDive", "modeOut", "budgetOut"):
            self.assertIn(f'id="{fid}"', template)
        # Settings panel actions.
        for fid in ("base", "apiKey", "persona", "saveSettings",
                    "settingsStatus", "llmMeta"):
            self.assertIn(f'id="{fid}"', template)

    def test_mobile_breakpoints_preserved(self):
        template = _read_page_template()
        # The three breakpoint media queries must remain intact.
        self.assertIn("@media(max-width:800px)", template)
        self.assertIn("@media(min-width:801px) and (max-width:1100px)", template)
        self.assertIn("@media(max-width:600px)", template)
        # Mobile button/sizing rules must remain intact.
        self.assertIn("button{min-height:44px}", template)
        self.assertIn(".compose button#send{align-self:flex-end}", template)
        self.assertIn(".session-item{min-height:44px}", template)
        self.assertIn(".doc{min-height:44px}", template)

    def test_panel_toggle_wiring_intact(self):
        template = _read_page_template()
        # setupToggle helper + the three wired toggles (lib/upload/settings).
        self.assertIn("function setupToggle", template)
        for call in ("setupToggle('toggleLib','panelLib')",
                     "setupToggle('toggleUpload','panelUpload')",
                     "setupToggle('toggleSettings','panelSettings')"):
            self.assertIn(call, template)
        # toggleModes is wired by an explicit onclick (unchanged from before).
        self.assertIn("$('toggleModes').onclick", template)
        self.assertIn("id=\"toggleModes\"", template)
        # Button placement normalization: the lower panel toggles no longer carry
        # their own inline margin-top; a shared panel-toggle spacing rule is used.
        self.assertIn(".panel-toggle{width:100%;text-align:left;border:none;background:none;margin-top:8px;padding:6px 4px;font-size:13px;font-weight:600;color:var(--muted);cursor:pointer;display:flex;align-items:center;gap:6px;border-radius:6px}", template)


if __name__ == "__main__":
    unittest.main()
