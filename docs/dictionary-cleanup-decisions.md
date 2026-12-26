# Dictionary cleanup decisions — 2026-12-25

Recorded under the reader's unattended-goal instruction. The current document-processing task is not used as a reason to leave a destructive cleanup half-applied.

## Request and constraints

The reader asked to keep only the best Oxford dictionary and its US/UK audio, compress every other dictionary into one file, and remove encyclopedias or other unneeded material from the live dictionary folder. A later message added that chat-window words will be clicked for definitions. The dictionary therefore has two separate uses: the live chat lookup and the already-derived spelling lists.

## Keeper decision

Keep `data/dictionary/Oxford Advanced Learners Dictionary.json` live. It is the 78,071-entry MOBI extraction already bound by the chat feature (task `00313_the_dictionary_is_available_in_the_chat_window.md`). Its entries carry `headword`, `pronunciation`, `pos`, string `inflections`, and source-ordered `blocks`; the existing popup reads exactly that shape. It preserves separate senses and examples, which is more useful to the reader than the compact extraction's concatenated sense definitions.

The compact OALD8 file remains in the archive. It has 50,080 entries and exactly matches the audio metadata's headword set, but its `groups` / array-`inflections` schema is not directly accepted by `ui/src/dictionary.rs`. Choosing it without a loader change would make the popup empty. No loader change is needed for this cleanup.

**Audio limitation, measured:** the retained OALD8 audio metadata has 50,080 headwords and 48,621 entries with audio mappings. Its headword set overlaps 49,487 of the MOBI entries. The audio set is retained as the US/UK reference set, but audio is not claimed for the 28,148 MOBI headwords absent from that metadata. The 20,093 additional MP3s in the extracted superset are not referenced by the metadata and stay in the archive.

## Archive and deletion decision

Archive all of `data/dictionary/data/`, including the standalone lookup page, every other dictionary, the duplicate Oxford extraction, the nested audio copies, and the bundled encyclopedias. Also archive the root `.DS_Store` and the redundant `OALD8_audio/oald8_audio.json.gz`. Keep one root audio metadata file and the 97,040 referenced MP3s live.

No exact separate local copy was verified for the bundled Britannica 1st/2nd/3rd, Catholic, Chambers, Collier's, or New International encyclopedias. Other Britannica PDFs and archive entries are not evidence that those editions are duplicated. They are therefore preserved in the single compressed archive instead of being deleted on an unverified assumption. This is the recommended safe choice under the reader's accuracy-first tie-break.

## Spelling-list safeguard

`crunch --wordlist` discovers JSON only below directories named `refined_output_json`. After the source tree is archived, an empty discovery would otherwise write empty `wordlist.txt` and `wordlist-current.txt`. The command will refuse to overwrite an existing list when no sources are found, naming the archive/restore precondition. The two existing lists remain live and unchanged; rebuilding from source requires restoring or extracting the archived sources first.

## Verification record

Baseline measured before compression: **237,964** regular source files under `data/` plus the two explicitly archived root files, **5,465,017,240 bytes** in that manifest. No symbolic links or special files were found. The live Oxford JSON, audio metadata, and both word lists were hashed; all **97,040** distinct audio references were present and hashed. The baseline manifest is `/tmp/cruncher_dictionary_before.json`.

The targeted empty-rebuild regression test passed: `cargo test -p cli an_empty_rebuild_leaves_an_existing_list_untouched` (**1 passed, 0 failed**). The test build emitted only the linker's existing compact-unwind warning.

Before any removal, the archive must contain the complete expected file-member set with matching sizes, pass gzip integrity, and match representative content hashes. The live Oxford JSON, audio metadata, both word lists, and every metadata-referenced MP3 must have unchanged hashes or presence after removal. Final result: `dictionary_sources.tar.gz` is **3,737,493,661 bytes**. The clean archive contains exactly **237,964** files, with **0 missing**, **0 extra**, **0 size mismatches**, and all four representative content hashes matching; gzip integrity passed. The first tar attempt also contained macOS AppleDouble `._*` entries because the source has extended metadata; it was rebuilt with `--no-mac-metadata`, and the superseded archive was removed.

The source tree and redundant `.DS_Store` / compressed-audio-metadata files were removed only after that verification. The live folder now has **97,044 files / 501,884,231 bytes** excluding the archive. Including the archive, the folder is **4,239,377,892 bytes**, down from **5,966,934,255 bytes** before cleanup: **1,727,556,363 bytes** less. The live Oxford JSON, audio metadata, and both word lists retain their baseline hashes. All **97,040** audio files were re-hashed with **0 mismatches**.

The real `crunch --wordlist` command now exits **1** with the archived-source restoration message and leaves both lists unchanged. The targeted regression test remains **1 passed, 0 failed**. No full suite or model-costed run was performed.
