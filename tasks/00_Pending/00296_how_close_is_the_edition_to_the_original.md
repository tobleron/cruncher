# How Close Is the Edition to the Original

**Priority:** 00296
**Status:** TO_DO
**Created:** 2026-12-15
**Owner:** Agent

## Goal

A measured answer to *"matching 100% accuracy with the original"* — the edition's agreement with the document it
came from, per book, per page.

## Context

The reader: *"once an equivalent polished markdown ebook is generated matching 100% accuracy with the original
then chatting with it will give ACCURATE results."* The claim needs a measurement behind it, and the pieces exist:
`map.yaml` carries the page ranges, `00290` reads the hard pages back, `00283` checks the markdown's shape.

## Steps

1. **Define the agreement score** — content present, content absent, content invented — per page.
2. **Score every book in `input/`**, including the ones the pipeline worked hardest on.
3. **Report the per-book figure** and the pages that fall short, by name.
4. **Set the bar** the edition has to clear before it is published as polished, and record it.

## Verification

- A table over the stress library: book, pages, agreement, the pages that fall short.
- The bar is written in this file with the measurement behind it.

## Notes

- This is the task that turns "perfect" from a claim into a number, and `00290`'s per-page results are its input.
