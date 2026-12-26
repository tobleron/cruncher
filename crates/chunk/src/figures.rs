//! Which plates a chunk cites, and the markdown that cites them (task `00287`).
//!
//! `00286` step 1 measured **88.6 % of the library's image objects as not pictures** — 7 476 of 9 688 are
//! whole pages stored as one image and 1 107 are rules — so this module owns **no bar of its own**. The
//! exclusion is `crates/extract`'s [`Plate::travels`]: a figure and an icon are cited, a page scan and a
//! rule are not. What arrives here is the *shape* the two remaining steps ask for — step 4's reference with
//! the page beside it, and step 6's caption carried with the picture.
//!
//! The citation sits **after the page's own text**, inside the page block, and not in a list at the end of
//! the chunk. The reason is the reader the chunk is written for: a figure listed after the last page is
//! attached to nothing, and a picture a few lines from the sentence that names it is what lets a reader — a
//! person or a model — tell which page it was on. The reader's item 6 is *"an accurate representation of each
//! chunk (chapter) in markdown format that is easy for an LLM to process, which should also include images,
//! graphs, diagrams if they include it"*; the marker has to be where the text it belongs to is.
//!
//! **The block carries no separator of its own** (task `00288`). `chunk.rs` joins a page's blocks with
//! `\n\n`, so the citation is one block among them; the leading break `body_for` used to concatenate around
//! went with that function.
//!
//! The caption comes from [`caption_line`], the same marker `crates/extract`'s figure leg selects on, so
//! there is one pattern and one place that knows it — and the limit recorded there holds here too: a
//! caption the book does not label with a marker is not detected, and the citation says so by carrying the
//! class name instead.

use extract::engine::figures::caption_line;
use extract::engine::plates::Plate;
use crate::syntax;
use crate::syntax::Form;

/// The directory an entry's figures are archived under, and the path a chunk cites them by.
pub const FIGURES_DIR: &str = "figures";

/// **The extension a picture is stored and cited under** (task `00404`, the reader, 2026-12-24: *"no more storing of
/// images other than the webp that will be used for the asciidoc, epub and pdf"*).
///
/// **The rendition is the recovery and not a copy of the page's bitmap** — the plate is scanned for blur, sharpened at
/// the strength the scan asks for, upscaled ×4, resized back to its own pixel size, sharpened again, and only then
/// encoded as a WebP (`crates/cli/src/commands/assemble.rs`, `write_pictures`). **The encode is lossless** (task
/// `00411`, the reader, 2026-12-26: *"Then make it lossless."*), so the published edition carries the restoration
/// whole and not a lossy copy of it — the lossy writer this replaced painted a green frame on the last rows and
/// columns of **116 of 154** plates. The archived original is what makes re-making the master possible, and
/// `--replate-entry` is the leg that does it, which is the reader's own reason for letting the master go.
pub const PICTURE_EXTENSION: &str = "webp";

/// **A picture's own name with its extension taken off** — the key a reading and a vector line are stored under.
///
/// **The extension is read and not assumed** (task `00404`). A lookup that stripped a hard-coded `.png` asked for the
/// whole name and found nothing, which is the defect measured on the re-cut of 2026-12-21: **0** of **92** descriptions
/// carried and all **92** slots left `Description: [pending]` while the cache held **92** readings.
#[must_use]
pub fn stem_of(figure: &str) -> &str {
    let name = figure.rsplit('/').next().unwrap_or(figure);

    name.rsplit_once('.').map_or(name, |(head, _)| head)
}

/// One plate a chunk cites, with the caption the page's own text carries.
#[derive(Debug, Clone, PartialEq)]
pub struct Citation<'a> {
    /// The plate itself — its page, its position, its size and its resolution are what the citation
    /// reports, so a caller that wants the geometry does not have to keep a second copy.
    pub plate: &'a Plate,

    /// The caption the page carries, `None` when the book does not label the figure. Recorded as absent
    /// rather than defaulted, because an empty alt text and a missing caption are different facts.
    pub caption: Option<String>,
}

impl Citation<'_> {
    /// The archived path: the plate's own name, under [`FIGURES_DIR`], in [`PICTURE_EXTENSION`].
    ///
    /// `Plate::name()` is the name `crates/extract` archives the artefact under, so the path a chunk cites and the
    /// file the entry writes are the same stem built once, and [`PICTURE_EXTENSION`] is what both ends append.
    pub fn path(&self) -> String {
        format!("{FIGURES_DIR}/{}.{}", self.plate.name(), PICTURE_EXTENSION)
    }

    /// The alt text: **the plate's own class**, and not the caption.
    ///
    /// **The reason is the reader's two parts** (task `00336`, 2026-12-18): the author's caption is carried as
    /// a caption — [`Citation::caption`], written under the picture — and the description a vision pass adds
    /// later (`00335`) is carried as metadata on the block. The alt text is neither, so it stays the class and
    /// is populated rather than empty: a figure the book does not label still names itself.
    pub fn alt(&self) -> String {
        self.plate.kind.name().to_string()
    }

    /// The caption the page prints, **the author's own line**, sanitised for the mark it is written in.
    ///
    /// Sanitised because it is the book's own text: a bracket in it would close an AsciiDoc attribute early.
    /// `00286` step 2's caption carries parentheses, and they are dropped rather than escaped because the line
    /// is a caption and not a link.
    pub fn caption(&self) -> Option<String> {
        self.caption.as_deref().map(|caption| {
            caption.chars().filter(|c| !matches!(c, '[' | ']' | '(' | ')')).collect::<String>()
        })
    }
}

/// The citations for one page: the traveling plates, in position order, each with the caption the page's
/// own text carries.
///
/// A page carrying two figures gets the same caption on both, and that is the honest reading rather than a
/// defect to hide — `00286` step 1 measured **27 pages carrying two or more figures**, 21 of them in
/// *Netter Atlas*, and the text layer carries one labelled line per page. Which caption belongs to which
/// plate is leg D's question (`00290`), and it needs the picture read, not the geometry.
///
/// **The page's own design is refused** (task `00339`, the reader, 2026-12-18: *"there interwined circles image
/// that is actually part of the book design that is being included everywhere… so as not to include them in
/// asciidoc"*). [`crate::design::Designs`] is built once over the whole book and a plate whose fingerprint
/// repeats is the page's furniture, not the book's figure — **55** of this entry's **147** pictures.
pub fn citations<'a>(plates: &'a [Plate], designs: &crate::design::Designs, page: u32, text: &str) -> Vec<Citation<'a>> {
    let caption = caption_line(text).or_else(|| unlabelled(text));
    plates
        .iter()
        .filter(|plate| plate.page == page && plate.travels() && !designs.is(plate))
        .map(|plate| Citation { plate, caption: caption.clone() })
        .collect()
}

/// **The caption a page carries**, for a page that cites a picture — the same line [`citations`] gives every
/// plate on it, and [`None`] when the page cites nothing, so the caption stays in the page's prose.
///
/// **The labelled marker first, and the page's own capitals after it** (task `00339`, round 5). The marker
/// answers only where the book prints `Figure 3` or `Table 2.12`; a book that labels none of its plates came
/// back with **146** pictures and **0** captions, every one carrying `Description: [pending]` in place of a
/// caption the page does print. The unlabelled leg reads the same window the defect class reads, so the class
/// and the fix are one measurement.
#[must_use]
/// **The page's own design carries no caption** (task `00339`, round 21), so a page whose only picture is the
/// ornament keeps its caption in the prose rather than losing it under a picture that is no longer cited.
pub fn caption_of(plates: &[Plate], designs: &crate::design::Designs, page: u32, text: &str) -> Option<String> {
    let travels = plates
        .iter()
        .any(|plate| plate.page == page && plate.travels() && !designs.is(plate));

    travels
        .then(|| caption_line(text).or_else(|| unlabelled(text)))
        .flatten()
}

/// **The caption a page prints without a label** — the first fused capitals run on the page.
///
/// A heading and a picture line are skipped, because a section name is all capitals too and promoting one to a
/// caption would take it out of the chapter. [`crate::captions::lift`] keeps prose ahead of the run, which is
/// the same guard read from the other side.
fn unlabelled(text: &str) -> Option<String> {
    crate::captions::lift(text).map(|(_, caption)| caption)
}

/// **The page's own text with the caption line taken out**, so the caption is written **once** and under the
/// picture (task `00336`, the reader, 2026-12-18) and not also in the prose above it.
///
/// **The duplication is measured at the chunk level**, which is where it was visible: a page carrying
/// `Table 2.12` over `The atria and ventricles.` came back with the label kept in the prose *and* written
/// under the picture — the same words twice, one above and one below the picture. The line the book prints as
/// the picture's caption is the picture's caption, and the earlier reading that kept it in the prose as well
/// was written before the caption moved under the picture.
#[must_use]
/// **The cut is a substring and not a whole line**, and the measurement is why (task `00339`, round 5): a
/// caption the book does not label is **fused into the sentence around it**, so the line holding it is prose
/// and the caption is a part of that line. Dropping the line would take the prose with it; comparing the line
/// to the caption matches nothing. The run is cut out of the line that holds it and the prose stays.
pub fn text_without_caption(page: &extract::PageText, caption: Option<&str>) -> extract::PageText {
    let Some(caption) = caption.map(str::trim).filter(|caption| !caption.is_empty()) else {
        return page.clone();
    };

    let mut removed = false;
    let kept: Vec<String> = page
        .text
        .lines()
        .map(|line| {
            let trimmed = line.trim();

            if removed {
                return trimmed.to_string();
            }
            if trimmed == caption {
                removed = true;
                return String::new();
            }
            if trimmed.contains(caption) {
                removed = true;
                return crate::captions::cut(trimmed, caption);
            }

            trimmed.to_string()
        })
        .collect();

    let text: Vec<&str> = kept.iter().map(String::as_str).collect();

    extract::PageText { baseline_columns: false, text: text.join("\n"), ..page.clone() }
}

/// The markdown block for one page: every citation, and nothing at all when the page cites none.
///
/// Empty is the common case and it has to be empty — `00286` measured 8 583 of 9 688 image objects as not
/// traveling, so most pages carry no citation and a chunk built from them must come out byte for byte as
/// it did before (`crates/chunk/tests/oracle_parity.rs` compares 3 265 captured chunks).
pub fn block(
    plates: &[Plate],
    designs: &crate::design::Designs,
    page: u32,
    text: &str,
    form: Form,
    descriptions: &crate::descriptions::Descriptions,
) -> String {
    citations(plates, designs, page, text)
        .iter()
        .map(|citation| cite(citation, form, descriptions))
        .collect::<String>()
}

/// The block that cites one plate: **the picture and the page's own caption under it**.
///
/// The reader: *"The image references should be handled carefully with minimal syntax."* Measured over the
/// archived book: **147 citations and 147 provenance lines** across 143 chunks, every one of them the same
/// shape — `*Physical page N, image object N, N×N at N ppi — figure.*` — so two blocks per figure and one
/// of them repeating identically 147 times.
///
/// The **page and the object survive in the path**, because [`Citation::path`] is the archived artefact's own name —
/// `figures/p00040-00.png` is page 40, object 00 — so the citation still says where the picture came from. The
/// **pixel size** is written from the plate beside the citation; the **resolution** is not written, because a chunk
/// is read for its text.
///
/// **The caption moves under the picture** (task `00336`, the reader, 2026-12-18) — see [`syntax::figure`].
///
/// **And the reading of the plate is looked up here** (task `00376`), because this is the one place that knows a
/// citation's own file name, and the number the reader asked for is read off that name. An entry the vision pass has
/// not reached carries nothing, so `descriptions::lookup` answers `None` and [`syntax::figure`] keeps the slot it
/// had — the same rule a missing file is an empty set rather than a failure.
pub fn cite(citation: &Citation<'_>, form: Form, descriptions: &crate::descriptions::Descriptions) -> String {
    let path = citation.path();
    let description = descriptions.lookup(&path).map(|text| {
        let number = crate::descriptions::number_of(&path);
        crate::descriptions::line(&number, text)
    });

    format!(
        "{}\n",
        syntax::figure_with_size(
            form,
            citation.alt().as_ref(),
            path.as_ref(),
            Some((citation.plate.width, citation.plate.height)),
            citation.caption().as_deref(),
            description.as_deref(),
        )
    )


}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::design::Designs;
    use extract::engine::plates::Kind;

    fn plate(page: u32, index: usize, width: i32, height: i32, dpi: f32, kind: Kind) -> Plate {
        Plate { page, index, width, height, dpi, coverage: Some(0.5), kind, fingerprint: extract::engine::plates::BLANK }
    }

    // `00286` step 2's two measured plates: *Table 2.12* on *Netter*, and the 1932 poster.
    fn netter_table() -> Plate {
        plate(184, 0, 916, 1_188, 144.0, Kind::Figure)
    }

    fn poster() -> Plate {
        plate(764, 0, 1_500, 2_195, 300.0, Kind::Figure)
    }

    fn scan() -> Plate {
        plate(1, 0, 6_592, 5_120, 600.0, Kind::PageScan)
    }

    fn rule() -> Plate {
        plate(45, 0, 922, 49, 145.0, Kind::Rule)
    }

    #[test]
    fn a_citation_names_the_directory_the_entry_archives_the_figure_under() {
        let citation = Citation { plate: &netter_table(), caption: Some("Table 2.12".to_string()) };
        assert_eq!(citation.path(), "figures/p00184-00.webp");
        assert_eq!(Citation { plate: &plate(39_877, 1, 384, 250, 96.0, Kind::Icon), caption: None }.path(), "figures/p39877-01.webp");
    }

    #[test]
    fn a_page_scan_and_a_rule_are_not_cited() {
        // Step 5 and `00286` step 4's exclusions, through the one rule the pipeline has.
        let plates = vec![scan(), rule(), netter_table()];
        let cited = citations(&plates, &Designs::default(), 184, "Table 2.12");
        assert_eq!(cited.len(), 1, "one figure travels: {cited:?}");
        assert_eq!(cited[0].plate.kind, Kind::Figure);

        assert!(citations(&plates, &Designs::default(), 1, "Spinoza").is_empty(), "a whole scanned page is a render or a text, not a figure");
        assert!(citations(&[rule()], &Designs::default(), 45, "a band").is_empty(), "a rule is not a picture");
    }

    #[test]
    fn a_citation_on_a_page_with_no_picture_is_empty_and_not_a_placeholder() {
        assert_eq!(block(&[netter_table()], &Designs::default(), 7, "body text", crate::syntax::Form::Markdown, &crate::descriptions::Descriptions::empty()), "", "the common case has to stay empty");
        assert_eq!(citations(&[], &Designs::default(), 3, "body text"), Vec::new());
    }

    /// **Step 6, on `00286` step 2's measured caption** (task `00336`, the reader's two parts): the caption
    /// travels whole as the author's own line and the alt text is the plate's class, not the caption.
    #[test]
    fn the_caption_travels_whole_and_the_alt_text_is_the_plate_class() {
        let text = "Figure 2  Front Cover of The Devil's Camera: Menace of a Film-ridden World (London: Epworth Press, 1932)";
        let plates = vec![poster()];
        let citation = citations(&plates, &Designs::default(), 764, text).remove(0);

        assert_eq!(citation.caption.as_deref(), Some(text), "the author's line travels whole");
        assert_eq!(citation.alt(), "figure", "the alt text is the class and not the caption");
        assert_eq!(
            citation.caption().as_deref(),
            Some("Figure 2  Front Cover of The Devil's Camera: Menace of a Film-ridden World London: Epworth Press, 1932")
        );
        assert!(
            !citation.caption().unwrap().contains('(') && !citation.caption().unwrap().contains(')'),
            "the parentheses are dropped"
        );
    }

    #[test]
    fn a_figure_the_book_does_not_label_carries_its_class_instead_of_a_caption() {
        let plates = vec![netter_table()];
        let citation = citations(&plates, &Designs::default(), 184, "no marker here").remove(0);
        assert_eq!(citation.caption, None);
        assert_eq!(citation.alt(), "figure", "the class names it, so the alt text is never empty");
    }

    /// **Round 5, the reader's second complaint** (task `00339`): *"the images are not referenced."* Measured
    /// over the book, **146** pictures came back with **0** captions, because the marker answers only on a
    /// labelled figure and this book labels none of them. The page's own capitals are the caption.
    #[test]
    fn an_unlabelled_picture_carries_the_page_own_words_under_it() {
        let text = "…seated some distance away. THE LEVER, LIKE THIS HYDROELECTRIC ENGINE LEVER, IS A SIMPLE MACHINE";
        let plates = vec![poster()];

        assert_eq!(
            caption_of(&plates, &Designs::default(), 764, text).as_deref(),
            Some("THE LEVER, LIKE THIS HYDROELECTRIC ENGINE LEVER, IS A SIMPLE MACHINE"),
            "the caption is the page's own, not a placeholder"
        );

        let page = extract::PageText { baseline_columns: false,
            n: 764,
            text: text.to_string(),
            ocr: false,
            images: 1,
            folio: None,
            indents: Vec::new(),
            columns: Vec::new(),
            regions: Vec::new(),
            edges: Vec::new(),
            spans: Vec::new(),
        };
        let stripped = text_without_caption(&page, caption_of(&plates, &Designs::default(), 764, text).as_deref());

        assert!(stripped.text.ends_with("away."), "the prose keeps its sentence: {}", stripped.text);
        assert!(!stripped.text.contains("HYDROELECTRIC"), "the caption is out of the prose");
    }

    /// **The labelled marker still wins**, so a book that does label its figures is not changed by the leg.
    #[test]
    fn a_labelled_caption_is_taken_before_the_page_own_capitals() {
        let text = "Table 2.12 The atria and ventricles.";
        let plates = vec![netter_table()];

        assert_eq!(caption_of(&plates, &Designs::default(), 184, text).as_deref(), Some(text));
    }

    #[test]
    fn an_unknown_resolution_is_absent_and_not_zero() {
        // `Plate::coverage` is an `Option` for the same reason: a zero would read as a measurement of zero.
        let citation = Citation { plate: &plate(3, 0, 600, 600, 0.0, Kind::Figure), caption: None };
        assert_eq!(
            cite(&citation, crate::syntax::Form::Markdown, &crate::descriptions::Descriptions::empty()),
            "Picture (../figures/p00003-00.webp) — figure\nDescription: [pending]\n",
            "the derived copy carries no picture, and no zero ppi"
        );
    }

    /// **Step 4 and remark 3** (task `00311`), the caption carried beside the description's slot in the derived
    /// one (task `00336`) and in the mark AsciiDoc defines in the canonical one (task `00390`). The page and
    /// the object are **in the path** — `p00184-00` — so dropping the provenance line costs the size and the
    /// resolution and not the provenance.
    #[test]
    fn the_citation_carries_its_path_and_the_caption_in_both_forms() {
        let citation = Citation { plate: &netter_table(), caption: Some("Table 2.12".to_string()) };

        assert_eq!(
            cite(&citation, crate::syntax::Form::Markdown, &crate::descriptions::Descriptions::empty()),
            "Picture (../figures/p00184-00.webp) — figure: Table 2.12\nDescription: [pending]\n",
            "the caption kept beside the description's slot, and no picture"
        );
        assert_eq!(
            cite(&citation, crate::syntax::Form::AsciiDoc, &crate::descriptions::Descriptions::empty()),
            ".Table 2.12\nimage::../figures/p00184-00.webp[figure, 916, 1188]\n",
            "the caption in the block's own title mark, above the picture"
        );
    }

    /// The composition `chunk.rs` makes: the citation is **one block among the page's**, joined by `\n\n`,
    /// so it carries no separator of its own and no page break.
    #[test]
    fn the_block_is_one_of_the_page_blocks_and_carries_no_separator() {
        let plates = vec![netter_table()];
        let block = block(&plates, &Designs::default(), 184, "Table 2.12", crate::syntax::Form::Markdown, &crate::descriptions::Descriptions::empty());

        assert_eq!(
            block,
            "Picture (../figures/p00184-00.webp) — figure: Table 2.12\nDescription: [pending]\n",
            "one block per figure, the caption and the slot the vision pass fills"
        );

        let assembled = ["the page's text", block.trim_end()].join("\n\n");

        assert_eq!(
            assembled,
            "the page's text\n\nPicture (../figures/p00184-00.webp) — figure: Table 2.12\nDescription: [pending]"
        );
    }

    #[test]
    fn every_plate_on_one_page_is_cited_in_position_order() {
        // `00286` measured 27 pages carrying two or more figures.
        let plates = vec![plate(9, 0, 400, 400, 200.0, Kind::Figure), plate(9, 1, 500, 500, 200.0, Kind::Icon)];
        let cited = citations(&plates, &Designs::default(), 9, "Figure 1");
        assert_eq!(cited.iter().map(|c| c.plate.index).collect::<Vec<_>>(), vec![0, 1]);
        assert!(cited.iter().all(|c| c.caption.as_deref() == Some("Figure 1")), "one labelled line per page");
    }

    /// **The edition cites the rendition and not the master** (task `00404`, the reader, 2026-12-24), and the
    /// extension is one constant so the writer and the citation cannot disagree about it.
    #[test]
    fn the_citation_names_the_rendition_the_editions_carry() {
        assert_eq!(PICTURE_EXTENSION, "webp");
        assert_eq!(Citation { plate: &plate(184, 0, 916, 1188, 96.0, Kind::Figure), caption: None }.path(), "figures/p00184-00.webp");
    }

    /// **The extension is read and not assumed** — a lookup that stripped a hard-coded `.png` asked for the whole
    /// name and found nothing, which is the defect measured on 2026-12-21: **0** of **92** descriptions carried.
    #[test]
    fn a_stem_is_taken_off_whatever_the_extension_is() {
        assert_eq!(stem_of("figures/p00021-00.webp"), "p00021-00");
        assert_eq!(stem_of("../figures/p00021-00.png"), "p00021-00");
        assert_eq!(stem_of("cover"), "cover");
    }
}
