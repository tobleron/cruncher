//! **The figure redrawn as vector graphics** (task `00289`).
//!
//! The reader, 2026-12-16: *"we will also use the LLM vision capabilities to re-generate some stuff with vector
//! web graphics and embed it inside the markdown to re-generate the PDF content perfectly."* This module is the
//! judgement and the check; `crates/cli`'s `--redraw-entry` route is the reading and the writing, which is the
//! same split [`crate::assess`] and `commands/assess.rs` already carry.
//!
//! **Step 1 is a reading and not a pixel rule**, and the measurement is why. A chart is a handful of flat tones
//! and a photograph is a continuum, so a deterministic bar on the pixels looked available — and on this scanned
//! book it is not: over the **147** pictures the entry carries, the tone count sits at **241–256** across nearly
//! every one after resampling, and two pictures carry as few as **2** tones for no reason a rule could read. The
//! scan destroyed the signature the rule would have used. The endpoint's own reading makes the call in **24.6 s**
//! per picture, measured over six at `temperature 0.0`: **5 photographs, 1 diagram**.
//!
//! **The vector form is checked and refused, not smoothed over.** The model's first answer carried `/* … */`
//! comments inside `d=` attribute values, and the measurement says a parse alone would not have caught it: the whole
//! **2 937**-character answer parsed clean, root `svg`, with **12** element comments a renderer ignores and **4 of 7**
//! `d=` values carrying a CSS comment — XML allows one inside an attribute value. SVG path data has no comment
//! syntax, so [`comments_in_attributes`] is the check that refuses it and the route names the picture.

use regex::Regex;

/// **What a picture turned out to be**, read off the reading's own first line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// Axes, a drawn figure, a table of numbers, a geometric shape — content a vector form carries.
    Plot,
    /// A picture of a real thing or person, including a drawn portrait.
    Photograph,
    /// The reading answered neither, which is reported and not guessed at.
    Unclassified,
}

impl Kind {
    /// The name the artefact carries.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Kind::Plot => "plot",
            Kind::Photograph => "photograph",
            Kind::Unclassified => "unclassified",
        }
    }

    /// **Whether this kind merits a redraw** (task `00289`, step 1: *"charts, diagrams, tables of numbers,
    /// mathematical shapes — and leave photographs alone"*).
    #[must_use]
    pub const fn merits_a_redraw(self) -> bool {
        matches!(self, Kind::Plot)
    }

    /// **The reading's verdict, from its first line.**
    ///
    /// **The photographs are asked first, and the order is the measurement.** `graph` is a substring of
    /// `photograph`, so a reading that answered `PHOTOGRAPH` matched the plot list first and a bust of Einstein
    /// came back as a chart — measured, the first version of this function did exactly that. Asking the
    /// photograph words first settles it without word-boundary machinery.
    ///
    /// `drawing` and `illustration` read as **photographs**, and that is the measurement rather than a guess: the
    /// probe's reading of `p00021-00.png` opened *"This is an illustration/drawing"* and went on to name a
    /// portrait bust of Einstein with **no axes and no plotted values**. A drawn portrait is still a picture of a
    /// person, and redrawing it loses more than it gains.
    #[must_use]
    pub fn of(first_line: &str) -> Self {
        let line = first_line.to_lowercase();

        if ["photo", "portrait", "drawing", "illustration", "painting", "screenshot"].iter().any(|word| line.contains(word)) {
            return Kind::Photograph;
        }
        if ["plot", "diagram", "chart", "graph", "table of numbers", "geometric"].iter().any(|word| line.contains(word)) {
            return Kind::Plot;
        }

        Kind::Unclassified
    }
}

/// **A picture the edition cites**, with the page it came from and the caption the book printed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Citation {
    /// The path the citation carries, relative to the chapter file — `../figures/p00011-00.png`.
    pub path: String,
    /// The source page, from the picture's own file name.
    pub page: u32,
    /// The plate's class — `figure`, `plate`, `icon` — the alt text `crates/chunk` writes.
    pub alt: String,
    /// The author's caption, where the book printed one.
    pub caption: Option<String>,
}

impl Citation {
    /// **The file name the vector form takes** — the picture's own stem with an `.svg` extension.
    ///
    /// The vector sits **beside the picture it redraws** and under the same stem, which is what step 5 asks for:
    /// the entry already carries `figures/` and every citation already resolves against it, so a second
    /// directory would be a second home for the same figure.
    #[must_use]
    pub fn svg_name(&self) -> String {
        // **The extension is read and not assumed** (task `00404`), so a picture stored under another extension
        // still resolves to one vector name and not to a name with two extensions on it.
        let stem = crate::figures::stem_of(&self.path);

        format!("{stem}.svg")
    }

    /// **The path the vector line carries** — the picture's own directory and its stem.
    ///
    /// The same relative path the citation resolves against (`../figures/…`, from the chapter file), so the two
    /// references sit in one directory and neither has to be rewritten to point at the other.
    #[must_use]
    pub fn svg_path(&self) -> String {
        let directory = self.path.rsplit_once('/').map_or(String::new(), |(head, _)| format!("{head}/"));
        format!("{directory}{}", self.svg_name())
    }
}

/// One citation line: `Picture (../figures/p00011-00.png) — figure: A CLOTHOID LOOP`.
fn citation_pattern() -> Regex {
    Regex::new(r"(?m)^Picture \((\.\./figures/[^)]+)\)\s*—\s*(.*)$").expect("the citation pattern compiles")
}

/// **Every picture a chunk cites**, in the order it prints them.
///
/// The `Picture (…)` line is the derived copy's own mark ([`crate::syntax::figure`]) and the canonical copy's is
/// `image::`, so a route that reads one copy reads that copy's mark. The page comes off the **file name** and not
/// off a `*Source:*` line, because the chunk carries none — `00325`'s finding, and it fails on every chapter.
#[must_use]
pub fn citations_of(markdown: &str) -> Vec<Citation> {
    citation_pattern()
        .captures_iter(markdown)
        .filter_map(|capture| {
            let path = capture.get(1)?.as_str().to_string();
            let tail = capture.get(2)?.as_str();

            // **The alt text is the plate's class and the caption comes after it** (`00336`, the reader,
            // 2026-12-18): the writer emits `Picture (…) — {alt}: {caption}`, so the first `: ` is the seam.
            let (alt, caption) = match tail.split_once(':') {
                Some((alt, caption)) => (alt.trim(), caption.trim().to_string()),
                None => (tail.trim(), String::new()),
            };

            Some(Citation {
                page: page_of(&path)?,
                path,
                alt: alt.to_string(),
                caption: (!caption.is_empty()).then_some(caption),
            })
        })
        .collect()
}

/// **The source page a picture's file name carries** — `p00011-00.png` is page 11, image 00 of that page.
///
/// The book prints several pictures on one page and numbers them `-00`, `-01`, …, so the page is the leading run
/// and the index is the one after the dash. A name that carries neither is `None` rather than page `0`.
#[must_use]
pub fn page_of(path: &str) -> Option<u32> {
    let name = path.rsplit('/').next()?;
    let digits: String = name.chars().skip_while(|character| *character != 'p').skip(1).take_while(|character| character.is_ascii_digit()).collect();
    digits.parse().ok()
}

/// **The SVG out of a model's answer**, and nothing else.
///
/// The answer arrives with prose around it — *"Here is the redraw:"* and a fenced block — so the lift takes the
/// fenced block first and the `<svg … </svg>` span inside it. An answer with no SVG in it is `None`, and the
/// route reports the picture as unanswered rather than writing prose into the entry.
#[must_use]
pub fn svg_of(answer: &str) -> Option<String> {
    let parts: Vec<&str> = answer.split("```").collect();

    // **The fenced blocks are the odd-indexed pieces** — what sits between two fences is a block's body, and the
    // language tag arrives at its front, so a body that opens `svg` is still the block's own content.
    parts
        .iter()
        .skip(1)
        .step_by(2)
        .filter_map(|body| svg_span(body))
        .next()
        // An answer the model left unfenced is read the same way, so the route does not care which shape it took.
        .or_else(|| svg_span(answer))
}

/// The `<svg … </svg>` span inside a stretch of text, if there is one.
fn svg_span(text: &str) -> Option<String> {
    let opening = text.find("<svg")?;
    let closing = text.find("</svg>")? + "</svg>".len();

    if closing <= opening {
        return None;
    }
    Some(text[opening..closing].trim().to_string())
}

/// **Whether the vector form is a well-formed SVG document** (task `00289`, step 3).
///
/// A parse, and a root that is an `<svg>` rather than a stray `<html>` wrapper. **It does not catch the model's
/// own defect**, and the measurement says so: the whole 2 937-character answer parsed clean, root `svg`, with **12**
/// element comments a renderer ignores and **4 of 7** `d=` values carrying `/* … */` — XML allows a comment inside
/// an attribute value. What catches it is [`comments_in_attributes`].
pub fn well_formed(svg: &str) -> Result<(), String> {
    let document = roxmltree::Document::parse(svg).map_err(|error| error.to_string())?;

    let root = document.root_element();
    if root.tag_name().name() != "svg" {
        return Err(format!("the root element is <{}>, not <svg>", root.tag_name().name()));
    }

    Ok(())
}

/// **Every attribute value carrying a CSS comment**, named by the attribute it sits in.
///
/// **This is the check the model's defect needs.** Its first answer wrote `/* Top of head/forehead curve */` inside
/// `d="…"` path data: legal XML, but SVG path data has no comment syntax, so a renderer reads the garbage and drops
/// the path — the drawing loses an edge and the reader is left with a figure that is not the book's.
///
/// `style` is exempt because a CSS comment there *is* content: `style="/* note */ fill: #333"` is a stylesheet, and
/// refusing it would refuse a legitimate form.
#[must_use]
pub fn comments_in_attributes(svg: &str) -> Vec<String> {
    // [`well_formed`] runs first, so an unparseable document has already been refused; nothing to scan.
    let document = match roxmltree::Document::parse(svg) {
        Ok(document) => document,
        Err(_) => return Vec::new(),
    };

    document
        .descendants()
        .flat_map(|node| node.attributes())
        .filter(|attribute| attribute.name() != "style")
        .filter(|attribute| attribute.value().contains("/*"))
        .map(|attribute| attribute.name().to_string())
        .collect()
}

/// **Whether the vector form may be written into the entry** (task `00289`, step 3) — both checks, in order.
///
/// One call so the route cannot take one and forget the other, and so the refusal names the picture rather than the
/// stage that caught it.
pub fn check(svg: &str) -> Result<(), String> {
    well_formed(svg)?;

    let commented = comments_in_attributes(svg);
    if !commented.is_empty() {
        return Err(format!(
            "a CSS comment sits inside {} attribute value(s) — {}, which a renderer does not read",
            commented.len(),
            commented.join(", ")
        ));
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **A photograph and a plot are told apart on the reading's own words** — and a drawn portrait is a
    /// photograph, which is the case the probe measured (`00289`: *"an illustration/drawing"* over an Einstein
    /// bust with no axes).
    #[test]
    fn the_reading_names_the_kind_and_a_drawing_of_a_person_is_not_a_plot() {
        assert_eq!(Kind::of("PHOTOGRAPH"), Kind::Photograph);
        assert_eq!(Kind::of("Line 1: Diagram"), Kind::Plot);
        assert_eq!(Kind::of("This is a chart of velocity over time"), Kind::Plot);
        assert_eq!(Kind::of("a table of numbers"), Kind::Plot);
        assert_eq!(Kind::of("This is an illustration/drawing."), Kind::Photograph, "the probe's own answer");
        assert_eq!(Kind::of("a portrait of Albert Einstein"), Kind::Photograph);
        assert_eq!(Kind::of("something else entirely"), Kind::Unclassified);
    }

    /// **Only a plot merits the redraw** (task `00289`, step 1).
    #[test]
    fn the_redraw_is_taken_on_the_plots_alone() {
        assert!(Kind::Plot.merits_a_redraw());
        assert!(!Kind::Photograph.merits_a_redraw());
        assert!(!Kind::Unclassified.merits_a_redraw(), "an unanswered reading is not redrawn on a guess");
    }

    /// **A citation is read with its page, its class and its caption** — the three the route needs beside it.
    #[test]
    fn a_citation_carries_its_page_its_class_and_its_caption() {
        let citations = citations_of(
            "the page's text\n\nPicture (../figures/p00051-00.png) — figure: A CLOTHOID LOOP IN HAINES CITY\n\nmore text",
        );

        assert_eq!(citations.len(), 1, "one citation, got {}", citations.len());
        assert_eq!(citations[0].page, 51, "the page comes off the picture's own name");
        assert_eq!(citations[0].alt, "figure");
        assert_eq!(citations[0].caption.as_deref(), Some("A CLOTHOID LOOP IN HAINES CITY"));
    }

    /// **A citation with no caption carries none**, and the alt text is still the plate's class.
    #[test]
    fn a_citation_without_a_caption_carries_an_alt_and_no_caption() {
        let citations = citations_of("Picture (../figures/p00002-01.png) — figure");

        assert_eq!(citations[0].alt, "figure");
        assert_eq!(citations[0].caption, None);
    }

    /// **The page is the leading run and nothing else**, and a name that carries none is absent and not zero.
    #[test]
    fn a_picture_name_yields_its_page_and_a_bad_one_yields_none() {
        assert_eq!(page_of("../figures/p00245-00.png"), Some(245));
        assert_eq!(page_of("figures/p00003-01.png"), Some(3));
        assert_eq!(page_of("../figures/cover.png"), None, "no digits, no page");
        assert_eq!(page_of(""), None);
    }

    /// **The vector takes the picture's stem**, so the two sit beside each other under one name.
    #[test]
    fn the_vector_sits_beside_the_picture_under_one_stem() {
        let citation = Citation {
            path: "../figures/p00011-00.png".to_string(),
            page: 11,
            alt: "figure".to_string(),
            caption: None,
        };

        assert_eq!(citation.svg_name(), "p00011-00.svg");
        // **The citation's own directory is kept**, so a reference the chapter file already resolves lands beside
        // the picture and not one directory up.
        assert_eq!(citation.svg_path(), "../figures/p00011-00.svg");
    }

    /// **The SVG is lifted out of the answer's prose and its fence** (task `00289`, step 3).
    #[test]
    fn the_vector_is_lifted_out_of_the_answer() {
        let answer = "Here is the redraw:\n```svg\n<svg viewBox=\"0 0 10 10\"><rect x=\"1\" y=\"1\"/></svg>\n```\nDone.";

        assert_eq!(svg_of(answer).as_deref(), Some("<svg viewBox=\"0 0 10 10\"><rect x=\"1\" y=\"1\"/></svg>"));
    }

    /// **A bare SVG with no fence is lifted too**, because the model does not always fence.
    #[test]
    fn an_unfenced_vector_is_still_lifted() {
        assert_eq!(svg_of("<svg><circle r=\"2\"/></svg>").as_deref(), Some("<svg><circle r=\"2\"/></svg>"));
        assert_eq!(svg_of("no vector here"), None, "an answer with no SVG is unanswered");
    }

    /// **The model's own defect is refused — and it is not the parse that refuses it** (task `00289`, measured).
    /// `/* … */` inside an attribute value is legal XML, so `well_formed` passes it; the comment scan is what
    /// catches it, and the entry never carries a path a renderer would drop.
    #[test]
    fn a_vector_with_comments_inside_an_attribute_is_refused() {
        let broken = "<svg><path d=\"M 0 0 /* start */ L 10 10\"/></svg>";

        assert!(well_formed(broken).is_ok(), "XML allows a comment inside an attribute value");
        assert_eq!(comments_in_attributes(broken), vec!["d".to_string()], "the attribute is named");
        assert!(check(broken).is_err(), "{}", check(broken).expect_err("a path a renderer drops"));

        let good = "<svg><path d=\"M 0 0 L 10 10\"/></svg>";
        assert!(check(good).is_ok(), "{:?}", check(good));
    }

    /// **Element comments are not the defect** — a renderer ignores them, and the model's answer carried **12** of
    /// them alongside the **4** bad attribute values. Refusing the document for them would refuse a good figure.
    #[test]
    fn comments_between_elements_are_left_alone() {
        let commented = "<svg>\n  <!-- a note the model wrote -->\n  <path d=\"M 0 0 L 10 10\"/>\n</svg>";

        assert_eq!(comments_in_attributes(commented), Vec::<String>::new());
        assert!(check(commented).is_ok(), "{:?}", check(commented));
    }

    /// **A CSS comment inside `style` is content**, so it is not refused.
    #[test]
    fn a_comment_in_a_style_attribute_is_content_and_not_refused() {
        let styled = "<svg><path d=\"M 0 0 L 10 10\" style=\"/* note */ fill: #333\"/></svg>";

        assert_eq!(comments_in_attributes(styled), Vec::<String>::new());
        assert!(check(styled).is_ok(), "{:?}", check(styled));
    }

    /// **A document whose root is not an SVG is refused**, so a stray `<html>` answer does not land in the entry.
    #[test]
    fn a_document_that_is_not_an_svg_is_refused() {
        let failure = well_formed("<html><svg><rect/></svg></html>").expect_err("the root is not the vector");

        assert!(failure.contains("html"), "{}", failure);
    }
}