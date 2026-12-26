# The plan, 2026-12-25: the run, worked with no one watching

**What this file is.** The reader asked for the inconsistencies that could stop an agent to be
surfaced, answered, and cohered into a plan that is realistic, tangible and manageable — so that an
agent can develop the project end to end without asking how to proceed. This is that plan. It is
written against the answers given on 2026-12-25, and every figure in it was measured that day.

**Where the standing goal lives.** `docs/CRUNCHER_REQUIREMENTS.txt` §7, amended in place, with the
unattended flag recorded beside it. This file is the sequence under that goal; it is not a second
statement of the goal.

---

## 1. The objective, in one paragraph

Every book in `data/input/` is restored to a clean edition — AsciiDoc canonical, EPUB and PDF
published — and the queue empties. A book that cannot be cleaned is parked with its defects named
rather than left half-finished. The reader adds books; the agent does not choose the library. The
finish line is **the queue emptying**, and every book being clean is a bonus, not the gate.

---

## 2. What was settled, and the figure behind it

Each line is a decision the reader gave on 2026-12-25. The number after it is what was measured.

1. **The folder binds, not the status field.** A test keeps the two in step. Measured: **30** task
   files whose folder and status disagree, of **174** files — **17** in `00_Pending/` marked
   `IN_PROGRESS`, six in `02_Done/` with no status at all, three in `01_In_Progress/` marked `TO_DO`,
   `PENDING` and `IN PROGRESS`.
2. **The thirteen stages in `tasks/_Tasks.md` name files.** The nineteen-row table in
   `docs/plan-2026-12-15.md` stays as plan detail and names nothing. Measured: **31** files carry a
   `_Stage` marker, **14** of them already in `02_Done/`.
3. **The goal is written into `docs/CRUNCHER_REQUIREMENTS.txt` §7**, with the unattended flag beside
   it. Done the same day.
4. **A task is finished when it has both**: its own proof, stated in the file, and the one overall bar
   below. Measured: **148** of **174** task files carry a verification step; **26** do not.
5. **The vision machine is probed at the start of a run.** Whichever endpoint takes an image is used,
   and which one answered is recorded in the run. Measured: the local endpoint advertises
   `["completion","multimodal"]`; the second machine named in six documents has no address anywhere in
   the tree, so a probe is the only way to know.
6. **The finish line is the queue emptying.** Clean books are a bonus.
7. **The run is proved on the smallest and easiest book first.** Measured: the smallest PDF in
   `data/input/` is **9 pages / 4 MB**; the smallest by page count after it is **18 pages / 2 MB**; the
   largest is **39 883 pages / 199 MB**. The agent picks the book, not the reader.
8. **The library is the queue.** Books are added by the reader, not by the agent. Measured: **18** PDFs
   in `data/input/`, **6** live archive entries.
9. **A book that cannot be cleaned is parked with its defects named.** Not retried forever, not
   silently dropped.
10. **Sign-off with nobody watching: the agent uses all its capabilities, and above **70 %**
    confidence it succeeds.** Vision against the original PDF where needed, plus the structural and
    geometric readings that do not make sense in a proper ebook.
11. **The 70 % bar is measured per page**, and a book passes when its pages clear it.
12. **Below the bar: a visible mark, and the book is parked with its defects named.**
13. **The Python reference keeps its files and stops gating.** The byte-for-byte comparisons stay
    runnable on demand; nothing fails for want of them.
14. **The concept graph becomes the default path once it passes its own gate** — a measured run over
    the live books where answers cite the right pages and the defect count does not rise. The keyword
    path is the fallback until then.
15. **An unattended session owes a written note**, whenever it changed the tree. A round close happens
    only when the queue empties.
16. **The automated checks run locally on every change**, and the workflow file stays as the record.
    Measured: the file defines **5** jobs and the repository has **no remote**, so none has ever run.
17. **The public copy is published when the queue empties**, and the alpha version goes up a notch at
    the same time. Measured: the mirror is `github.com/tobleron/cruncher`, published by
    `_python_scripts/publish_github.py` as one snapshot commit; it went stale once already, with **104**
    local commits unpushed.
18. **Stale records are rewritten** so they say what is true now, rather than left to mislead a later
    session.
19. **One housekeeping rule: nothing is left uncommitted or unexplained, and a shipped instrument stays
    until its task closes.** Measured: **2** untracked example files, each named by `00405`, and
    **1** uncommitted recurring record.
20. **The recurring audits are recomputed each round from what that round touched.** The number of tasks
    between them is the agent's, and it is written in the recurring file.
21. **The 64k floor test is filed now**, in `03_Postponed/`, as `00408`.
22. **After the alignment, the lowest prefix in the queue is worked next.**

---

## 3. The sequence

Five stages, in this order. Each has a proof, and none is skipped.

### Stage A — the tree is honest (one session)

- Fix the **30** folder/status disagreements; the folder wins.
- Add the test that keeps folder and status in step, so the disagreement cannot come back.
- Commit or explain the three leftover files: the graph rebuild record and the two page probes, both
  named by tasks already in the queue.
- Rewrite the records that say what is no longer true — the vision-needs-another-machine line, the
  model-window claims, the stale stage counts.
- **Proof:** the status test passes; `git status` is clean; no document contradicts a measured figure.

### Stage B — the run is proved on one book (one to two sessions)

- Pick the smallest book by page count: **9 pages / 4 MB** in `data/input/`.
- Probe the endpoints at the start and record which takes an image.
- Run it end to end: extract, cut, clean, publish both editions, measure the pages.
- **Proof:** the book publishes, its pages read at **70 %** or above, and the run's own report names
  every page it could not recover. This is the proof the whole run rests on.

### Stage C — the queue is worked (many sessions)

- Take the lowest prefix in `00_Pending/` each time, per `tasks/_Tasks.md`.
- Every task file carries its own proof before it is worked.
- A book that will not clean is parked with its defects named and the run moves on.
- The local checks run on every change; the reference comparisons run on demand.
- **Proof:** the count of live archive entries rises, and no book sits in two folders at once.

### Stage D — the queue empties (the finish)

- Publish the public copy, and take the alpha version up a notch.
- **Proof:** nothing left in `00_Pending/`, every book either published or parked with named defects.

### Stage E — after the finish

- The 70 % bar is re-taken over the whole library before it is called met, and re-measured after any
  change to a rule that touches it.
- The concept graph's own gate is run over the live books; if it passes, it becomes the default path.

---

## 4. What the run costs, measured

| Work | Measured |
| --- | --- |
| Clean book, end to end, 18 pages | **2 s** |
| Text pages, 844 of them | **11 s** |
| Image pages through OCR, 70 | **138 s** |
| One vision page | **10 s** |
| Re-cut and re-assemble, any book | **0–2 s** |
| The check, one book | **0.59 s** |
| The spelling leg, one book | **17.3 s** |
| Summarising, one chapter | **300 s**, no resume — a 600-chapter book is up to **50 hours** |
| One full recurring round | over **13 hours**, about **550 000 tokens** |
| The end-to-end suite | **984.96 s** |

A long run is accepted rather than traded, per §7. The expensive parts are the model passes and the
summarising; the re-cut is free.

---

## 5. What is still open

- **Menu recognition** on the largest book: **430** of **841** lines are pipe-led, and repetition finds
  **1** line across **40** pages (`00378`).
- **One fused pair**, `NETZWERKGDIE WAHRHEIT IST`, at y **214.4** and **247.2** — `00382` owns it.
- **58 citations** without a caption mark, and **31** underline rows reading `no_page_evidence`
  (`00394`).
- **The concept graph's gate** has not been run over the live books, so the keyword path is still the
  default.
- **The 70 % bar** has never been measured per page over a whole library.

None of these blocks Stage A or Stage B. They are the work of Stage C.