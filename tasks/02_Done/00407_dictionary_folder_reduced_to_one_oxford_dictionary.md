# 00407 — The dictionary folder is reduced to the live Oxford set

**Priority:** 00407  
**Status:** DONE — completed 2026-12-25 under the reader's unattended goal  
**Stage:** project maintenance (not a pipeline stage)  
**Created:** 2026-12-25  
**Owner:** Agent

## Goal

Reduce `data/dictionary/` to the Oxford dictionary used by chat definitions, its US/UK audio reference set, and the two derived spelling lists. Keep every other dictionary in one compressed archive. Remove reference works from the live dictionary folder only when a separate copy is verified; otherwise preserve them in that archive and record why.

## Context

The reader asked for a full analysis and reduction of the 6.0 GB dictionary folder. The chat window will look up a clicked word's definition, so the live dictionary must remain compatible with the existing `/api/dictionary` loader. The spelling check separately reads `wordlist.txt` and `wordlist-current.txt`.

The existing root MOBI extraction has 78,071 entries and the `headword` / `pronunciation` / `pos` / string `inflections` / `blocks` shape the chat loader reads. The compact OALD8 extraction has 50,080 entries and exactly the audio metadata's headword set, but uses `groups` and array `inflections`, so it is not directly loadable by the current chat backend. The two audio metadata copies and the two 97,040-file audio trees are duplicates. The extracted audio tree is a superset with 20,093 additional MP3s not referenced by that metadata.

The bundled encyclopedias are Britannica 1st/2nd/3rd, Catholic Encyclopedia 1907–1912, Chambers 1860–1868, Collier's 1921, and New International 1902–1904. Searches outside the dictionary folder found other Britannica editions and documents, but no verified separate local copy of these exact editions. They therefore stay in the compressed archive rather than being deleted on an unverified assumption.

## Steps

1. **Done:** Recorded the keeper and archive decisions under `docs/`, including the audio-coverage limitation.
2. **Done:** Added and tested the empty-source rebuild guard; the targeted test passed and left both fixture lists unchanged.
3. **Done:** Measured 237,964 source files and 5,465,017,240 source bytes; hashed the live files and all 97,040 audio references. No symbolic links or special files were found.
4. **Done:** Put all of `data/`, the root `.DS_Store`, and the redundant compressed audio metadata into `data/dictionary/dictionary_sources.tar.gz`. Kept the root MOBI Oxford JSON, root audio metadata, the 97,040 referenced MP3s, and both word lists live.
5. **Done:** Verified all 237,964 archived regular-file members and sizes with zero missing, extra, or mismatched files; gzip integrity and all four representative content hashes passed. Rebuilt without macOS AppleDouble metadata before removal.
6. **Done:** Removed only the verified archived source tree and redundant files. The live Oxford file, audio media, audio metadata, and word lists remain unchanged.
7. **Done:** Final folder size is 4,239,377,892 bytes including the archive, down 1,727,556,363 bytes. The live lists retain their hashes and all 97,040 audio hashes match. The targeted rebuild-guard test passed; no full suite or model-costed run was performed.

## Verification

- The live Oxford JSON has the same SHA-256 as before cleanup and retains the chat loader's required fields.
- `wordlist.txt` and `wordlist-current.txt` have the same SHA-256 as before cleanup.
- All 97,040 metadata-referenced MP3s remain present; the archive contains the complete non-live source tree.
- An empty source tree cannot overwrite an existing spelling list.
- The final live folder and archive sizes are measured and reported, not estimated.

## Completion

Completed 2026-12-25. The live dictionary folder now contains only the chat-compatible Oxford JSON, the retained US/UK audio set and metadata, both derived spelling lists, and one verified compressed source archive. Verify with `docs/dictionary-cleanup-decisions.md`; the archive contains 237,964 files, and the live Oxford JSON, audio metadata, both spelling lists, and all 97,040 referenced MP3s retain their baseline hashes. `crunch --wordlist` now refuses an empty rebuild rather than replacing either existing list, and the targeted regression test passes.

## Notes

The keeper choice is the existing MOBI Oxford extraction because it is the working chat schema and preserves separate senses and examples. The OALD8 audio metadata is retained as the US/UK audio reference set. Its 48,621 audio mappings cover 49,487 MOBI headwords exactly; this cleanup does not claim audio for the MOBI-only entries. The 20,093 unreferenced extracted MP3s are preserved in the archive, not silently discarded.
