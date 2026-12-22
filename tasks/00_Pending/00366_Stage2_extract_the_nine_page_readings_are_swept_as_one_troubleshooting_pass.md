# The Nine Page Readings Are Swept as One Troubleshooting Pass

**Priority:** 00366
**Status:** IN_PROGRESS — 2026-12-19, **unstarted**: the file sits in the in-progress folder on the reader's instruction and no step has been worked in it yet.
**Stage:** extract
**Created:** 2026-12-19
**Owner:** Agent

## Goal

**Nine readings of the original pages, swept in one pass and not lost** — every one is read against the page it came
from, its figure is recorded, and the pass ends with a count rather than with nine open files.

## Context

**The reader's own answer, 2026-12-19**, replacing all three offered options: *"Aggregate into one troubleshooting
task so as not to be lost."* The nine task files are remarked and moved to `02_Done/` rather than edited, and this
file carries them as checkboxes so the work survives the move.

**The criterion the nine were picked by** — stated here so the selection is auditable and not remembered: **the
task's own step is to look at a page of the original document and say what is there**, as opposed to a capability that
transforms the book.

| Task | What it reads |
| --- | --- |
| `00290_vision_verifies_every_complex_page.md` | Every page the pipeline worked hard on, read back by vision |
| `00303_the_polished_book_is_inspected_visually.md` | The finished book, looked at rather than asserted |
| `00327_the_layout_model_is_an_input_to_neither_routing_rule.md` | The layout model's quadrilaterals and reading order |
| `00330_the_bullet_pages_are_measured_against_yolo26.md` | The pages that carry a bullet, against a second model |
| `00331_the_visual_sweep_records_every_defect_with_a_checkbox.md` | Every chunk against the page it came from |
| `00333_a_raised_glyph_is_an_exponent_and_not_a_digit.md` | A raised glyph, printed above the baseline |
| `00335_the_vision_model_describes_a_photo_into_the_edition.md` | A picture on the page, described into the edition |
| `00337_a_scanned_page_is_conditioned_before_it_is_read.md` | A page with no usable text layer |
| `00359_the_disagreement_between_the_two_editions_is_resolved_by_vision.md` | The original page, against two editions |

**Excluded, and why.** `00323` and `00329` read page facts but their output is a chunk rule — a capability, not a
reading. `00292` and `00298` are the reader's own loops in the interface, so their stage is `app` and not this pass.

**Why one task and not nine.** A defect is troubleshooting and not a task (`tasks/_Tasks.md` → *Creating a Task*,
step 4), and nine files each holding one reading is the arrangement that loses them: the queue is ordered by priority
alone, so nine mid-priority readings sit between unrelated features with nothing saying they belong together.

**The stage is `extract`** — the first of the stages these touch, in pipeline order — and two of the nine
(`00303`, `00331`) look at the finished book, which is the editorial pass.

## Progress

- [ ] **Every complexly processed page carries a verification result**, and the books' scores are recorded — `00290`'s
  own criterion.
- [ ] **One book publishes to markdown, `book.epub` and `book.pdf` from the same source with no external engine** —
  `00303`'s own criterion, inspected visually rather than asserted.
- [ ] **The suite passes and clippy is clean at both roots** after the layout model's output is fed to the two routing
  rules — `00327`'s own criterion.
- [ ] **Both models' box counts on the 34 pages are recorded**, with the coverage of the **79** glyphs named per model
  — `00330`'s own criterion.
- [ ] **Every box is ticked with a measured figure**, re-measured over the **363** after the fix and not after the one
  — `00331`'s own criterion.
- [ ] **A power printed as a raised glyph reaches the chunk as an exponent**, so `10⁶ Hz` does not arrive as
  `106 Hz` — `00333`'s own goal; the file carries no verification section, so the criterion is the one its goal states.
- [ ] **Every routed page has a cached finding**, and a re-run of the same file reproduces the same text — `00335`'s
  own criterion.
- [ ] **The measurement is reported per page before and after**, on the worst case and not one ebook: *The Deep Self* —
  `00337`'s own criterion.
- [ ] **Every disagreement is resolved with a recorded decision**, reported as a count — resolved, unresolved, and
  unresolved because the page could not be read — `00359`'s own criterion. **This one is also a checkbox in `00361`**,
  where it is the capability; here it is the reading. Counted once in each, named in both.
- [ ] **The pass ends with a count**, reported over the whole set rather than per file, which is what keeps it from
  being nine separate losses.

## Verification

- **The count is reported**, and a reading that could not be taken is named rather than dropped.
- **No figure is rounded into a claim** — the standing rule that a claim about the finished edition is measured on a
  book and not asserted.
- **The nine files are all remarked**, so a reader opening any of them is pointed at this one.

## Notes

- **`00331` is the sweep this task generalises**, and it owns the visual pass over the chunks; the eight others are
  readings it does not cover.
- **The readings run on one model at a time** — the endpoint is a single slot, so the vision and layout passes are not
  run concurrently.
- **`00360` supplies the route these readings need**: an entry's own chapters cut again in place, so a fix reaches the
  edition under review rather than a different book.
