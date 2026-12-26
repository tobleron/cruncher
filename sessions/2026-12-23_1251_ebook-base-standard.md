# Ebook base standard recorded

- **When:** 2026-12-23 12:51 (local)
- **Branch / HEAD at close:** `feature/ui-chrome-and-figures` at `38789688f`; this note is committed with the work.
- **Goal of the session:** turn the master transformation guide into a provisional ebook base standard and record the previously recorded defects for one-by-one review.

## Summary of progress

The agreed standard is now recorded in `docs/base_book_rules.md` and `docs/base_book_rules.json`. The full defect catalogue is in `tasks/00_Pending/00394_ebook_base_standard.md`: **27 open**, **15 resolved**, and **13 historical** records. No final AsciiDoc, EPUB or PDF revision has been made yet.

## What was done

- Recorded the output, preservation, core-element, fallback and acceptance decisions in the companion guide and rule table.
- Filed `tasks/00_Pending/00394_ebook_base_standard.md` with the complete defect catalogue.
- Validated the rule table as JSON.

## Decisions

- Keep AsciiDoc canonical. Original PDF keeps printed numbers; optional A4 is CMYK with new numbers. EPUB has no page numbers and regenerates contents and index from headings.
- Meaning and relationships are rigid; geometry is flexible.
- Deterministic rules run first. Model requests are one problem each at the final stage, followed by deterministic checks and safe heuristic fallback.
- Unsupported elements are preserved and logged unresolved; publication carries a visible warning.
- Use placeholder pictures for the example. The reader will revise the final AsciiDoc, EPUB and PDF and report when all is good.

## Verification

- `python3 -I -c "import json; json.load(open('docs/base_book_rules.json'))"`: valid JSON.

## Open items / blocked on

- **27 open defect records** await the reader’s one-by-one dictation in `tasks/00_Pending/00394_ebook_base_standard.md`.
- The provisional core must be re-scored after the 100-book scan.
- Final AsciiDoc, EPUB and PDF still need reader review.

## Next steps, in order

1. No queued command; await the reader’s defect number or description from the catalogue.
