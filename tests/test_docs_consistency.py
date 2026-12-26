"""Task 092: docs reference real files and don't contradict code."""
import re, shutil, subprocess, sys, unittest
from pathlib import Path
ROOT=Path(__file__).resolve().parents[1]

class DocsTests(unittest.TestCase):
    def test_referenced_local_files_exist(self):
        for doc in ("README.md","AGENTS.md","docs/UI_Preferences.md","docs/GLOSSARY.md","docs/CHANGELOG.md",
                    "docs/Objectives.md","tasks/_Tasks.md","tasks/04_Recurring/_Recurring.md",
                    "sessions/_Sessions.md","ui/README.md","docs/Plan.md"):
            p=ROOT/doc
            if not p.exists(): continue
            text=p.read_text()
            # markdown links to local files (not URLs/anchors)
            for link in re.findall(r"\[[^\]]*\]\(([^)#\s]+)\)", text):
                if "://" in link or link.startswith("mailto:") or link.startswith("#"): continue
                target=(p.parent/link).resolve()
                self.assertTrue(target.exists(), f"{doc} references missing {link}")
    def test_no_hermes_reference(self):
        for doc in ("README.md","AGENTS.md","docs/Plan.md","sessions/_Sessions.md"):
            p=ROOT/doc
            if p.exists(): self.assertNotIn("Hermes.md", p.read_text())
    def test_no_absolute_user_path(self):
        # The checkout moved (Data_Cruncher -> Cruncher, 2026-12-13). Living docs
        # carry no absolute user path and not the old folder name, so moving the
        # tree again cannot leave a stale pointer behind; dated snapshots
        # (docs/Plan.md, tasks/02_Done) keep theirs and say what they describe.
        #
        # The list is every instruction document, not the four this test was written
        # for: the folder rename left `docs/UI_Preferences.md` and `legacy/` unchecked, and
        # those are where a stale name would survive unnoticed. A document that *states*
        # the rule names it in words rather than quoting the path, so no exemption is
        # needed (`sessions/_Sessions.md` → *No secrets, no absolute user paths*).
        for doc in ("README.md","AGENTS.md","docs/UI_Preferences.md","docs/GLOSSARY.md","docs/CHANGELOG.md",
                    "docs/Objectives.md","tasks/_Tasks.md","tasks/04_Recurring/_Recurring.md",
                    "sessions/_Sessions.md","ui/README.md","legacy/web_app/README.md",".gitignore"):
            p=ROOT/doc
            if not p.exists(): continue
            text=p.read_text()
            self.assertNotIn("/Users/", text, f"{doc} carries an absolute user path")
            self.assertNotIn("Data_Cruncher", text, f"{doc} still names the old folder")
    def test_no_line_number_citations_in_living_docs(self):
        # Task 00211: file:line citations drift every time a stage is added
        # above them; cite function names instead. Living docs only —
        # tasks/02_Done records are history and keep theirs.
        #
        # The list is every instruction document, not just the two this test was
        # written for: docs/GLOSSARY.md states the rule ("citations are function names,
        # not line numbers") and docs/UI_Preferences.md carries the most of them, so
        # checking only README.md and AGENTS.md let the rule drift unnoticed.
        for doc in ("README.md", "AGENTS.md", "docs/UI_Preferences.md", "docs/GLOSSARY.md",
                    "docs/Objectives.md", "docs/CHANGELOG.md", "sessions/_Sessions.md",
                    "tasks/_Tasks.md", "tasks/04_Recurring/_Recurring.md",
                    "ui/README.md"):
            p = ROOT / doc
            if not p.exists(): continue
            for hit in re.findall(r"[\w./-]+\.(?:py|rs|js|svelte|toml|sh|yml|css):\d+", p.read_text()):
                self.fail(f"{doc} cites a line number ({hit}); cite the function name instead")

    def test_no_stale_library_figures_as_present_tense(self):
        # Task 00211: entry counts in prose go stale on the next cleanup;
        # the docs derive them (--list-archives / --quality-report) or date them.
        readme = (ROOT / "README.md").read_text()
        self.assertNotIn("On this library: 45 live entries", readme)
        self.assertNotIn("1.8 GB of derived bytes", readme)
        agents = (ROOT / "AGENTS.md").read_text()
        self.assertNotIn("1.8 GB across 45 entries", agents)

    def test_no_documents_working_copy_promise(self):
        # Task 00208: documents/ left the documented folder structure —
        # the archive entry is the working copy.
        # The file is `AGENTS.md`, all caps by decision (see
        # test_agents_filename_case_exact). On a case-insensitive filesystem the
        # wrong case still resolves, so this read passed locally and failed on the
        # Linux runners of the mirror's CI with FileNotFoundError (measured
        # 2026-12-14, run 49266369751) — which is exactly what the other test is
        # for, and it is why the case is checked against `git ls-files` too.
        self.assertNotIn("Working copies of processed docs", (ROOT / "README.md").read_text())
        self.assertNotIn("Processed and chunked document versions (working copies)",
                         (ROOT / "AGENTS.md").read_text())

    def test_no_unenforced_chunk_size_promise(self):
        # Task 00207: "~2000 chars per chunk with overlap" was documented
        # but never applied; the stated rule is whole sections at ingest
        # with the size bound at retrieval.
        agents = (ROOT / "AGENTS.md").read_text()
        self.assertNotIn("~2000 chars per chunk with overlap", agents)
        self.assertIn("No chunk is split at ingest", agents)

    def test_glossary_and_adr_resolve(self):
        # Task 00214: docs/GLOSSARY.md terms point at files that exist, the ADR
        # folder holds the archive-format decision, and no code still
        # cites the design doc's pre-move path.
        glossary = ROOT / "docs/GLOSSARY.md"
        self.assertTrue(glossary.exists())
        # Task 00244: a citation may point at either tree — the live scripts or
        # the reference implementation under legacy/ — so both are checked.
        for target in re.findall(r"`((?:legacy/)?_python_scripts/[\w/.-]+\.py|docs/adr/[\w/.-]+\.md)`", glossary.read_text()):
            self.assertTrue((ROOT / target).exists(), f"docs/GLOSSARY.md cites missing {target}")
        self.assertTrue((ROOT / "docs" / "adr" / "lzma-compressed-archive-design.md").exists())
        self.assertFalse((ROOT / "docs" / "lzma-compressed-archive-design.md").exists())
        for tree in (ROOT / "scripts", ROOT / "_python_scripts"):
            for py in tree.rglob("*.py"):
                self.assertNotIn("``docs/lzma-compressed-archive-design.md``", py.read_text(errors="ignore"),
                                 f"{py} still cites the pre-move ADR path")

    def test_docx_not_claimed_stdlib_only(self):
        p=ROOT/"README.md"
        if p.exists(): self.assertNotIn("DOCX extraction uses the Python standard library", p.read_text())
    def test_one_version_source(self):
        # Task 00220: VERSION at the root is the one source. The npm and Cargo manifests carry the
        # same number because their tooling requires one, so a bump that forgets either fails here
        # rather than drifting. docs/CHANGELOG.md carries the release, tagged v<version>.
        # Task 00244 added a third: the pipeline workspace at the repository root, whose
        # [workspace.package] version every crate inherits with `version.workspace = true`.
        version = (ROOT / "VERSION").read_text().strip()
        self.assertRegex(version, r"^\d+\.\d+\.\d+(-[a-z]+\.\d+)?$")
        pkg = (ROOT / "ui" / "frontend" / "package.json").read_text()
        cargo = (ROOT / "ui" / "Cargo.toml").read_text()
        self.assertIn(f'"version": "{version}"', pkg, "package.json is out step with VERSION")
        self.assertIn(f'version = "{version}"', cargo, "Cargo.toml is out step with VERSION")
        workspace = (ROOT / "Cargo.toml").read_text()
        self.assertIn(f'version = "{version}"', workspace, "the pipeline workspace is out step with VERSION")
        # A crate that hardcodes its own version instead of inheriting the workspace's is the
        # drift this test exists to catch.
        for manifest in sorted((ROOT / "crates").glob("*/Cargo.toml")):
            text = manifest.read_text()
            hardcoded = re.search(r'^version = "([^"]+)"', text, re.MULTILINE)
            if hardcoded:
                self.assertEqual(hardcoded.group(1), version,
                                 f"{manifest.relative_to(ROOT)} hardcodes a version instead of `version.workspace = true`")
        changelog = ROOT / "docs/CHANGELOG.md"
        self.assertTrue(changelog.exists())
        self.assertIn(f"## {version} —", changelog.read_text(), "docs/CHANGELOG.md has no entry for VERSION")

    def test_agents_filename_case_exact(self):
        # AGENTS.md is all-caps by decision (2026-12-13). On a case-insensitive
        # filesystem "Agents.md" still resolves, so existence checks cannot see
        # the case; the tracked name in git is the exact record.
        if shutil.which("git") is None:
            self.skipTest("git not available")
        tracked = subprocess.run(["git", "-C", str(ROOT), "ls-files"],
                                 capture_output=True, text=True, check=True).stdout.splitlines()
        self.assertIn("AGENTS.md", tracked)
        self.assertNotIn("Agents.md", tracked)

    def test_sessions_system_replaces_root_session_md(self):
        # sessions/_Sessions.md is the instruction; one timestamped file per
        # session lives beside it. The former root Session.md (2026-12-12
        # snapshot, stale within a day) is deleted, not kept as a second home.
        self.assertFalse((ROOT / "Session.md").exists(), "root Session.md must not return")
        self.assertTrue((ROOT / "sessions" / "_Sessions.md").exists())
        self.assertIn("sessions/_Sessions.md", (ROOT / "AGENTS.md").read_text())

    def test_living_counts_match_the_tree(self):
        # Present-tense counts in living docs are asserted against the tree, so
        # adding a lib module or a palette without updating the docs fails here
        # instead of drifting (recurring 00006 step 6 used to re-measure these
        # by hand every round). Dated measurements in task records and in
        # UI_Preferences run logs ("lib/ 19 -> 27 (task 00233)") are exempt:
        # they are records of when they were true.
        agents = (ROOT / "AGENTS.md").read_text()
        lib_count = len(list((ROOT / "ui" / "frontend" / "src" / "lib").glob("*.js")))
        m = re.search(r"`ui/frontend/src/lib/` \((\d+) modules", agents)
        self.assertIsNotNone(m, "AGENTS.md states no lib module count")
        self.assertEqual(int(m.group(1)), lib_count,
                         "AGENTS.md lib module count drifted from ui/frontend/src/lib")
        themes = (ROOT / "ui" / "frontend" / "src" / "lib" / "themes.js").read_text()
        palette_count = len(re.findall(r"\{\s*id:\s*'", themes))
        readme = (ROOT / "README.md").read_text()
        m = re.search(r"(\d+) palettes", readme)
        self.assertIsNotNone(m, "README.md states no palette count")
        self.assertEqual(int(m.group(1)), palette_count,
                         "README.md palette count drifted from themes.js")

    def test_recurring_gates_present(self):
        # Every recurring file carries a Gate line, and _Recurring.md's table
        # carries the gate column (2026-12-13): a gated-out task is skipped,
        # not run, so the gate must be stated where the task is read.
        table = (ROOT / "tasks" / "04_Recurring" / "_Recurring.md").read_text()
        self.assertIn("gate — runs only if", table)
        for f in sorted((ROOT / "tasks" / "04_Recurring").glob("0000*.md")):
            self.assertIn("**Gate:**", f.read_text(), f"{f.name} carries no Gate line")

    def test_task_folder_binds_over_the_status_field(self):
        # The folder binds and the field follows it (reader, 2026-12-25). Measured
        # the same day: 30 files of 174 disagreed — 17 in 00_Pending marked
        # IN_PROGRESS, six in 02_Done with no status at all, and three in
        # 01_In_Progress marked TO_DO, PENDING and IN PROGRESS. A field that
        # contradicts the folder is the one a later session reads first, so the
        # folder wins and this test keeps the two in step.
        # 04_Recurring is exempt: those files never move and carry no status.
        expected = {"00_Pending": {"TO_DO"},
                    "01_In_Progress": {"IN_PROGRESS"},
                    "02_Done": {"DONE", "CANCELLED"},
                    "03_Postponed": {"POSTPONED"}}
        status = re.compile(r"^\*\*Status:\*\*\s*([A-Za-z][A-Za-z _-]*?)(?=\s*[—–,\(:]|\s*$|\s+[-—])", re.M)
        drift = []
        for folder, allowed in expected.items():
            for path in sorted((ROOT / "tasks" / folder).glob("*.md")):
                if path.name.startswith("_"):
                    continue
                head = "\n".join(path.read_text().splitlines()[:14])
                m = status.search(head)
                if not m:
                    drift.append(f"{path.name} carries no status line")
                    continue
                token = m.group(1).strip().upper().replace(" ", "_").replace("-", "_")
                if token not in allowed:
                    drift.append(f"{path.name}: {token} in {folder}")
        self.assertEqual([], drift, "task folder and status disagree")

    def test_stage_field_names_one_of_the_thirteen(self):
        # The thirteen stages in tasks/_Tasks.md name files (reader, 2026-12-25).
        # Measured the same day: 109 of 174 task files carry the template header
        # with both fields, **56** carry a status and no stage, so the stage is
        # required where a file states one and nowhere else — inventing a stage
        # for a file that never named one would be a guess, not a record.
        stages = {"ingest", "extract", "structure", "chunk", "summarize", "archive",
                  "index", "retrieve", "editorial", "publish", "model", "app", "project"}
        names = ["ingest", "extract", "structure", "chunk", "summarize", "archive",
                 "index", "retrieve", "editorial", "publish", "model", "app", "project"]
        # Two shapes are in use and both name a stage: `**Stage:** editorial (…)`
        # and `**Stage:** 9 — editorial (…)` (reader, 2026-12-25: the thirteen
        # stages in tasks/_Tasks.md name files). `project maintenance` is stage 13.
        field = re.compile(r"^\*\*Stage:\*\*\s*(?:([a-z_]+)|(\d+)\s*[—–-]\s*([a-z_]+))", re.M)
        marker = re.compile(r"_Stage(\d+)_")
        bad = []
        for folder in ("00_Pending", "01_In_Progress", "02_Done", "03_Postponed"):
            for path in sorted((ROOT / "tasks" / folder).glob("*.md")):
                if path.name.startswith("_"):
                    continue
                m = field.search(path.read_text())
                if not m:
                    continue                      # 56 files name no stage; not invented here
                token = m.group(1) or m.group(3)
                number = int(m.group(2)) if m.group(2) else names.index(token) + 1
                if token == "project" and "project maintenance" in path.read_text()[:600]:
                    token = "project"
                if token not in stages:
                    bad.append(f"{path.name}: stage {token}")
                    continue
                n = marker.search(path.name)
                if n and int(n.group(1)) != number:
                    bad.append(f"{path.name}: marker {n.group(1)} is {names[int(n.group(1))-1]}, field says {token}")
        self.assertEqual([], bad, "task file names no stage of the thirteen")


if __name__=="__main__": unittest.main()
