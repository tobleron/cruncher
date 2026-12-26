# The picture route is standardised into the pipeline

- **When:** 2026-12-24 23:29 (local)
- **Branch / HEAD at close:** `main` at `9aa65be3a`
- **Goal of the session:** carry the picture leg the reader approved — sharpen at the figure the picture's own measurement computes, Real-ESRGAN at four times, back to the plate's size — into the pipeline, and write the specification down where a reader looks it up.

## Summary of progress

**Done.** The reader approved the route on two photographs (*"Perfect. Approve of it and standardize this."*) and asked for the specification to exist (*"Also document the specification to exist where appropriate."*). The leg now runs the route: the first pass is computed from the picture's own edge smear over one constant and reproduces the reader's own figure of **40** exactly on the plate they named it for. Two instruments moved with it, each on a measurement. **The standardised leg reproduces the pictures the reader approved** — within **0.24** and **0.09** of detail — and the mean comes off by **0.2** and **0.0**, so the **11–12 levels** of lift the published edition carried is gone. The specification is in `docs/base_book_rules.md` → *Pictures* and three rows of `docs/GLOSSARY.md`; the requirements file deliberately takes no copy.

Mid-turn the reader asked why a document under the archive talks about the algorithm, and that turned into a change: the entry's mark is a flag read for its presence alone, so its essay was prose no reader met and had already drifted from the copy in the code.

## What was done

- `crates/extract/src/engine/sharpen.rs` — `edge_smear`, `percentile`, `SHARPEN_CONSTANT` (**155.1**) and `SHARPEN_CONSTANT_VARIABLE`, `first_pass` recomputed; six tests added and three rewritten. `feat: the picture leg runs the approved route (00405)`.
- `crates/extract/src/engine/pictures.rs` — step two runs the new strength at `PRE_PASS_RADIUS`; `Outcome` carries `edge_smear`. Same commit.
- `crates/extract/src/engine/upscale.rs` — `BASE_FILTER` is **Lanczos3** and not the bicubic filter. Same commit.
- Three examples report the smear (`picture_route`, `picture_steps`, `picture_variants`). Same commit.
- `docs/base_book_rules.md`, `docs/GLOSSARY.md`, the task file — the specification and the record. `docs: the picture route is written down where a reader looks it up (00405)`.
- `crates/cli/src/commands/assemble.rs`, the entry's `_Picture_leg.md`, `integrity.json` — the mark carries a count. `refactor: the entry's picture mark carries a count and not the algorithm (00405)`.

## Decisions

- **The fifth step stays.** The reader's approved route is three steps and the leg runs five. The reader's own gate quote names the finishing pass, and the three-step route was the **comparison** the leg was measured against, not a removal. **Open figure:** the finishing pass has never been measured against a three-step run, and its radius stayed at **1** on the code's own reasoning rather than a measurement. Lands in the task file.
- **The pre-pass runs at the radius the scan reads at.** The reader's **40** was given against a radius-two window, so a constant calibrated on it and run at a narrower one is miscalibrated. Lands in `docs/base_book_rules.md`.
- **`docs/CRUNCHER_REQUIREMENTS.txt` takes no copy** of the route. It carries the instructions an agent works to and the route is a pipeline behaviour; a second copy is the one that drifts.
- **The entry's mark is a record and not an explanation.** Read for its presence alone, so its content is never read; it now carries the picture count and points at the glossary.

## Verification

- `cargo test -p extract --lib` — **335 passed, 0 failed, 7 ignored**. `cargo test -p cli --bins assemble` — **15 passed, 0 failed**.
- `cargo clippy --locked --workspace --all-targets -- -D warnings` — clean, at the workspace root.
- The leg over the two photographs, `cargo run -p extract --example picture_route --release -- <plates> .tmp/route-leg p00044-00 p00058-00`: `smear 0.2555  first 40  second 0` and `smear 0.2388  first 37  second 16`.
- Against the plates, measured with `_python_scripts/quality/compare_pictures.py` at each picture's own size: the baseball player **22.08 → 26.00** of detail, colour gap **0.00 → 2.28**, row peaks **80 → 94**, mean **162.9 → 162.7**, against the approved route's **25.76 / 2.34 / 93 / 162.4**; Jack Buchanan **5.54 → 7.00**, **0.00 → 1.33**, **48 → 59**, mean off by **0.0**, against **6.91**.
- The two arithmetics over **147** plates, `sharpness_estimate.py`'s own measures: the old form **45** at zero, **58** under **10**, **59** over **80**, median **48.4**; the new **0**, **0**, **1**, median **30.8**. The measure runs **0.107–0.405** over the **146** plates that carry an edge, and one plate (`p00002-01`, **96.82 %** of pixels carrying no gradient) has a zero top decile.
- The instruments isolated on one plate: the same sharpened plate through a Lanczos base and a bicubic one reads **24.58** and **22.51**, while the two four-times pictures read **23.28** and **23.26**; the same four-times picture put back by the leg's filter and by Pillow's reads **22.51** and **22.53**; the leg's own mask at radius **1 / 2 / 3** reads **24.58 / 25.96 / 25.95** against the approved instrument's **25.76**.

## Open items / blocked on

- **The finishing pass against a three-step run** — unmeasured; tracked in `tasks/01_In_Progress/00405_Stage4_the_paragraph_is_joined_across_a_break_and_the_picture_is_measured.md`.
- **The route over every book** — criterion 4 of that task, and the other two books that carry pictures (**1** Rumi, **57** Icke).
- Carried and untouched: the two text defects (`crates/chunk/src/running_head.rs:184`, `crates/chunk/src/headings.rs:136`), the reference book's Pass 1, `[ai]#word#` with no caller, and the seven conflicts from the audit.

## Next steps, in order

1. `cargo run -p extract --example picture_route --release -- data/archive/_superseded/3eca697a132ba109134bab55af64983ddef07cf08237296ae843e61569f68293/1797627571360731/Science_of_Everyday_Things_-_Volume_2_-_Real-Life_Physics_3eca697a132ba109/figures .tmp/route-all` — the standardised leg over all **147** plates, so the strength distribution is measured on the whole book and not on two photographs.
2. `portable_tools/venv_data_cruncher/bin/python -I _python_scripts/quality/compare_pictures.py .tmp/route-all` — the detail and colour gap over every plate, against the plates beside them.
3. `cargo run -p extract --example picture_route --release -- <a second book's plates> .tmp/route-second` with `DATA_CRUNCHER_SHARPEN_CONSTANT` unset, then set to that book's own anchor, to see what the constant costs a second scanner.
4. Measure the finishing pass against a three-step run on the two photographs before keeping or dropping step five — `crates/extract/examples/picture_steps.rs` writes both.