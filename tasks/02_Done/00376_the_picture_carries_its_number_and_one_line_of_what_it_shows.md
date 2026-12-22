# The Picture Carries Its Number and One Line of What It Shows

**Priority:** 00376
**Status:** DONE
**Stage:** chunk
**Created:** 2026-12-21
**Closed:** 2026-12-21
**Owner:** Agent

## Goal

Every picture in the derived copy carries **its number and one line of what it shows**, and the two lines it carries
today become one.

The reader, 2026-12-21: *"The markdown will have the picture figure number + the description generated for that
picture in ultra concise output so that it does not add a lot of noise the content but still let the model that will
process the markdown chunk later to have a gist of what it is, as if it is like metadata."*

## Context

**Measured over the entry, 2026-12-21:** **92** picture references in the book, **147** picture files on disk,
**92** empty description slots — **184** lines the model reads and cannot use, against **0** descriptions filled.

The slot is not new. `crates/chunk/src/syntax.rs` writes `Description: [pending]` into the derived copy for exactly
this pass, and `00335` — done as a record, its work swept into `00366` — owns the description as a reading and not a
fact: cached per figure, marked as generated, and never written over the plate's own text.

**The author's caption is not touched.** The reader, 2026-12-18: the caption is the page's own printed line and
travels in both editions; the description is a third member of the block and not a substitution for either.

**The cost is measured, not estimated.** `crates/llm/src/vision.rs` records **24.6 s** per picture reading over six
pictures at temperature zero, so **92** of them is about **38 minutes** on the resident model — and one model is
resident at a time, so the pass cannot run beside anything else.

## Steps

1. **The rule** — `crates/chunk/src/descriptions.rs`: the number read off the picture's own name
   (`p00002-01.png` → `2.1`), the line (`Figure 2.1 — …`), the bound (**160** characters, **25** words) and the
   cache, keyed on the figure and named with the model that made the reading.
2. **Both editions carry it** — `syntax::figure` writes the reading after the caption in the canonical edition and
   replaces the two placeholder lines with one in the derived one. A picture the pass has not reached keeps the slot
   it had, so nothing regresses.
3. **The pass** — `crunch --describe-figures NAME`: the cited pictures only, **92** of **147**, one call each, cached
   beside the pictures in `figures/descriptions.json`.
4. **A re-cut carries them** — `--recut-entry` reads the cache and hands it to the writer, so the readings survive
   the cut that writes the chapters again.
5. **Re-measure on the book** — re-cut and re-assemble, and count the slots left.
6. **A repeating picture is not reproduced** (the reader's bug report, 2026-12-21: *"inside figures an image with
   similar fingerprint should not be reproduced p00063-00.png and should not be converted to webp p00063-00.webp This
   is to preserve space and unecessary computing time"*). One copy per fingerprint, the first name in the document's
   order carrying it, and `--assemble-entry` refreshes the manifest so the record is the entry's own.

## Verification

- **The number is read, not guessed**, and a name that carries no shape comes back empty.
- **A paragraph is refused** rather than trimmed into a line, so the bound holds.
- **The cache survives the write and the read**, and a missing file is an empty set and not a failure.
- **The cited set is 92** and matches what the assembled book resolves against.
- **The slots fall** on the re-cut, and the caption count does not move.
- **A repeating picture is not reproduced**, and the manifest names what the entry holds.

## Measured

**The duplicate rule, measured on this entry before it ran: 147** pictures carry **96** distinct fingerprints, so
**51** were reproductions in **3** groups — **27 + 17 + 10** pictures — holding **3 463 689** bytes of master and
**406 602** bytes of small copy. `p00063-00` is in the largest group (**27** pictures, all blank pages at **450 × 450**,
mean brightness **252.4** of **255**); the book cites none of the **27**.

**After the rule ran: 96** masters and **96** small copies, the folder down from **69 014 953** to **65 144 662** bytes.
`--verify-archive` reports **0** absent members after the manifest is refreshed; before it, **51**.

**Tests:** **131** pass in `crates/cli`, clippy clean on the crate. **6** pass in `crates/chunk` over the readings.

**The reading pass, run to completion: 92 described, 0 left as they were**, in **57 min 38 s** at **37.6 s** a picture.
Every reading is inside the bound — the longest is **138** characters against **160**, the most words **24** against
**25**, the mean **102**. The model is `Gemma-4-E4B-Q6_K_P`, named in the cache.

**The first re-cut carried none of them, and the cause is a key.** `--describe-figures` files a reading under
`p00021-00`, the file's stem with no extension; a chapter cites `../figures/p00021-00.png`, with it. The lookup took
the path's last stretch verbatim, so it asked for `p00021-00.png` and found nothing — measured: **0** of **92** carried
and **92** slots still `Description: [pending]` against a cache holding **92** readings. `descriptions::key_of` is now
one function for all three forms, and a test asks for the stem, the bare name and the path a chapter cites.

**After the fix, measured on the re-cut and the assembly: 92** figure lines in both editions, **0** placeholders,
**0** pending slots, **92** picture references resolving and **0** missing. `book.adoc` **1 266 967** characters,
`book.md` **1 240 487**; small pictures **96** written, **59 626 060 → 5 518 602** bytes (**9.3 %**); `--verify-archive`
verifies.

**The link defect, measured on the same re-cut:** **155** address runs in the chapters, **153** well-formed and **2**
not — `<http://focus.aps.org/v3/st9.html(March 8, 2001)` and `<http://www.exploratorium.edu/skateboarding/ (March 8,
2001)`, where the page's own typesetting ran the closing bracket away. **26** of the **155** carry an underscore inside
the address, which is why an unpaired-mark rule reads them as broken marks. Neither is caught by any of the **19**
declared defect classes.

**The two classes were added, and the reader's three parts are measured** (2026-12-21: *"The links that have wrong
syntax or any element that has wrong markdown syntax should have been caught before we reach that point. Also, the
existing rules should detect and skip links by default right? Also add the 2 rules you mentioned if it will not
regress the other rules output."*):

- **Caught before the assembly.** `address-unclosed` and `address-mark-unpaired` are declared in `CLASSES`, so a zero
  reading is reported and not dropped. **Canonical copy: 2 and 22, over 18 lines. Derived copy: 2 and 0** — the
  derived copy carries both unclosed addresses in one file, `00193_Friction _ Friction.md`, because a bracket the page
  never closed keeps the page's own text through the compaction. The unpaired class reads zero there because the
  derived copy carries the address as a bare domain and has no bracket for a mark to sit inside.
- **The rules do skip links now, and they did not before.** `MACHINERY` carries `<`, but a mark was tested only at a
  line's **opening**, so an address mid-line was read as prose. `links::masked` takes the addresses out at the same
  length so a column still points where it did.
- **The regression gate, before and after on the same pages:** the suspicion scan over the canonical chapters went
  **552 → 350** — `broken-mark` **302 → 104**, `glued-digit` **67 → 63**, and `lowercase-start` and `article-slip`
  unchanged at **100** and **83**, so **202** false alarms left and none arrived. The triage moved
  **163 → 179** rows over **7 → 9** classes on the canonical copy and **2 149 → 2 150** rows over **8 → 9** on the
  derived one, with no existing class's count moving.

**Tests: 575** pass in `crates/chunk`, three of them new. **Clippy clean on both roots** at `--all-targets`; three test
fixtures in `crates/editorial` and `crates/summarize` had been missing `00374`'s `thinking` field since it landed, so
those test targets did not compile — `cargo test -p` and the lint both skip a target that will not build.

## Notes

- **The description is a reading**, so it is cached and named with its model. Two models' readings are not evidence
  about one another, which is why the cache carries the model and not only the text.
- **Only cited pictures are read.** The other **55** would be described and never opened by anyone.

## Done — 2026-12-21

**What was done.** Every cited picture in both editions of the book now carries its number and one line of what it
shows, the two placeholder lines became one, and a repeating picture is no longer reproduced. The reading leg ran to
completion over **92** pictures in **57 min 38 s**. The duplicate rule cut **51** reproductions out of **147**
pictures. Two link classes and the link skip landed alongside it, at the reader's request.

**How to verify.**

```bash
crunch --describe-figures <entry>          # the readings, cached beside the pictures
crunch --recut-entry <entry>               # the cut that carries them into both editions
crunch --assemble-entry <entry>            # the book, and the manifest naming what the entry holds
crunch --verify-archive <entry>            # 0 absent members
crunch --assess-entry <entry>              # the triage, and the two link classes read
```

The figures a reader can check: **92** figure lines in each edition, **0** placeholders, **92** references resolving
and **0** missing; **96** pictures and **96** small copies; `--verify-archive` **0** absent.

**What the next round inherits.** The picture leg is measured, not tuned: `00326` step 7 still owns blur → upscale →
sharpen → resize before the webp, and the archived pictures are the page's own embedded objects at native size with no
render and no sharpen, which is why step 7 exists.