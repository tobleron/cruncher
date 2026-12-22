//! The mindmap: the whole book by **relationship**, and not by order (task `00340`).
//!
//! **A skeleton, and the reader asked for one** — *"put the basic skeleton in the code base for future
//! refinement and testing."* So the node and edge shapes are here, nothing is written into an artefact and
//! nothing is presented, and the two association kinds stay shapes rather than measurements: a half-built
//! feature is harder to unwind than an unbuilt one.
//!
//! **Why the map is not the table of contents.** `map.yaml` already answers *where is this chapter*, and the
//! reader's own line for the mindmap is that it lets the reader *"look up the whole book by relationship"*. A
//! chapter and its topics are **contained** by one another and that is an edge the records already carry; what
//! the map adds is the edges they do **not** carry — a chapter that continues another, two topics that share a
//! term — and those are the ones a lookup needs and a listing does not.
//!
//! **The nodes are the records, and the pages are enumerated.** Every node carries the pages it prints on as a
//! list and not a range, for the reader's standing reason (*"it will not be 20-25, it will be pages 20,21,22,
//! 23,24,25 … that way it will reduce guess work for the LLM to deduce that a page was in the range by doing
//! the math"*), which `map.yaml` and `topics::Topic` already keep. A node with no page says so: `topics.rs`
//! measured that falling an unplaced topic back to the chapter's first page made every one of them claim the
//! whole span to the next, and `map.yaml` went **19 456 → 302 784 bytes**.
//!
//! **Reproducible by construction**, and the same property `tags.rs` records: nothing here consults a model,
//! every figure is read off a record the pipeline already wrote, so the same book yields the same map twice.

use crate::map::MapEntry;
use crate::topics::Topic;

/// **One node on the map.**
///
/// A chapter is a node and so is a topic, and the difference is `level` and not the type — because the mindmap
/// has to place a topic **inside** a chapter without losing the chapter, and one type with a level is the shape
/// that lets both sit on the same graph. The reader's line for the boundary is `00339`: the LLM *"will know the
/// boundaries of the chapter"*, so a topic node carries its chapter's span beside its own.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Node {
    /// **Stable identity**, and it is not the title: a chapter's title repeats across a book — `00339` round 1
    /// measured the same name printed **three times in the first 12 lines** of **32 of 34** chapters — so a title
    /// cannot be the key an edge points at.
    pub id: String,

    /// The title as the book prints it, or as `topics::Topic` carries it: `<chapter> — <heading>`.
    pub title: String,

    /// The depth on the book's own hierarchy. A chapter is `0` or `1` as `map.yaml` records it; a topic sits
    /// one below the chapter that contains it.
    pub level: i32,

    /// **The pages it prints on, one entry per page** — and `None` where the book gives none, which is a fact
    /// and not an absence. `topics::Topic::start_page` is `None` on about **939 of 1 287** topics on the
    /// reference book, because the layout model labelled a box on only about a third of the pages.
    pub pages: Option<Vec<u32>>,

    /// The chapter a node belongs to, for a topic node. `None` on a chapter, which contains itself.
    pub chapter: Option<String>,
}

/// **What an edge is for.**
///
/// The three kinds are not interchangeable, and the reason each is here is that a lookup needs a different one
/// than a listing does. `Contains` is derivable from the records; the other two are not, and they are the ones
/// the mindmap exists to answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// **A chapter contains a topic.** Derivable from `map.yaml` — the `topics:` block on the chapter's own
    /// record, present only when the chapter carries more than one.
    Contains,

    /// **One chapter continues another** — the sentence runs past the page break and the next chapter's own head
    /// is the page's running head. This is `seam::continues` read at the chapter grain, and it is the edge that
    /// answers *"what comes after this?"* without the reader walking the table of contents.
    Follows,

    /// **Two nodes share a term.** Read off [`crate::tags`] — the pages a term prints on — so an edge of this
    /// kind exists only once the vocabulary leg is built, and until then it is a shape.
    Shares,
}

/// **One relationship between two nodes.**
///
/// Carries **no weight and no score**, on purpose: a mindmap is a graph the reader walks, and a ranked edge is a
/// search result wearing a diagram. Where a strength belongs — how many pages two nodes share — it is a figure on
/// the edge, not a sort order over the graph.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Edge {
    /// The node the relationship starts at.
    pub from: String,

    /// The node it ends at.
    pub to: String,

    /// What the relationship is.
    pub kind: Kind,

    /// **The pages the relationship covers**, where the two nodes' own pages overlap or abut — enumerated, for
    /// the same reason every node's pages are. `None` where either node carries no page, because an edge between
    /// two unplaced nodes has no span to state.
    pub pages: Option<Vec<u32>>,
}

/// **The map: every node and every edge**, in the order the book prints them.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Mindmap {
    /// The nodes, chapter-first, in the order `map.yaml` records them.
    pub nodes: Vec<Node>,

    /// The edges, `Contains` first and then the associations, so a reader walking the graph meets the book's own
    /// hierarchy before anything the pipeline inferred across it.
    pub edges: Vec<Edge>,
}

/// **The map a book's records carry.**
///
/// Three answers, and each is read off a record the pipeline already wrote:
///
/// 1. **The nodes** — one per `map.yaml` entry and one per `topics::Topic` on that entry, each carrying its
///    title, its depth and its pages as the record holds them, so the map and `map.yaml` cannot disagree about
///    what the book says. That is the same property the two editions rest on.
/// 2. **The containment edges** — a chapter to each of its own topics, from the `topics:` block, and the topics
///    tiled in the order the book prints them, so a chapter's topics carry no page twice.
/// 3. **The association edges** — `Follows` from the seam leg and `Shares` from the vocabulary leg. **Neither is
///    built yet**, and the reason is the same for both: `Follows` needs the seam rule read at the chapter grain
///    and `Shares` needs [`crate::tags::vocabulary`] to return something, which is the skeleton above.
///
/// **Nothing is written and nothing is presented.** The map is an artefact the later stage owns, and emitting it
/// now would put a file in the archive with no figure behind it.
#[must_use]
pub fn build(entries: &[MapEntry], topics: &[Vec<Topic>]) -> Mindmap {
    // **The body is the skeleton's and it returns an empty map.** The nodes are transcriptions of the records
    // above and could be written today; the edges cannot, and a map of nodes with no edges is a table of
    // contents under another name — which is why the empty answer is the honest one until the legs land.
    let _ = (entries, topics);

    Mindmap::default()
}

/// **The node a chapter's record becomes.**
///
/// Held apart because the chapter is the one node whose identity is already stable: `map.yaml` writes one entry
/// per chapter and the entry's own `page_range` is the span the node carries. A topic's identity is not stable
/// the same way, which is why `Node::id` exists and a title does not stand in for it.
#[must_use]
pub fn node_of(entry: &MapEntry) -> Node {
    Node {
        id: entry.page_range.clone().unwrap_or_else(|| entry.title.clone()),
        title: entry.title.clone(),
        level: entry.level,
        pages: entry.pages(),
        chapter: None,
    }
}