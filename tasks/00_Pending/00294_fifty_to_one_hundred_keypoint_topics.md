# Fifty to One Hundred Keypoint Topics

**Priority:** 00294
**Status:** TO_DO
**Created:** 2026-12-15
**Owner:** Agent

## Goal

50–100 keypoint topics per document, beyond the topics its own index yields, stored with the entry and
offered to the reader.

## Context

The reader's item 10: *"To generate from 50 to 100 keypoint topics aside from the topics extracted from the
index so the user can actually have insight about what to chat about when they need to dive deeper."*
`map.yaml` carries the document's own outline; the keypoints are a second, generated set, and each has to be
traceable to a page to be worth offering.

## Steps

1. **Generate them from the chapters**, grounded in the text rather than written free.
2. **Store them in the entry** (`keypoints.json`), each with the page range it belongs to.
3. **Surface them in the web app** — a list the reader picks from, each opening its page range.
4. **Measure the grounding**: how many are traceable to a page, and how many duplicate the outline's own.

## Verification

- A book yields 50–100 keypoints, each with a page range that resolves in the original.
- The UI lists them and one of them opens.

## Notes

- The count is the reader's number, so it is a target with a measured floor rather than a hard promise — a
  14-page booklet will not carry 100.
