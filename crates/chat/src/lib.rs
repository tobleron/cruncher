//! Chat retrieval and citations (task 00244, Phase 4, second half).
//!
//! What a question gets back from the library: the entry resolved, the chunks read and
//! cached, the index chosen, the candidates scored and ranked, the evidence chosen for
//! them, and the citation each of them carries. The BM25 itself is `crates/search` and
//! the entry layout is `crates/archive`; nothing here reimplements either.
//!
//! **Where the seam sits.** The prompt side arrived last (task `00244`, Phase 4): `prompt`
//! assembles the messages and `answer` runs the two context paths and posts the completion
//! through `crates/llm`, so the Python `chat.py`/`evidence.py`/`llm.py` trio has a Rust peer
//! here. Two consequences of what did **not** move still stand:
//!
//! - the **semantic lane** is an injected per-chunk score map rather than a model, because
//!   `SentenceTransformer` has no Rust equivalent yet (`fastembed` is the planned stand-in,
//!   task `00244`'s dependency map). Every path runs keyword-only today, which is also
//!   what the Phase 0 oracle recorded;
//! - the **PDF page count** arrives as an argument to `citation::book_metadata`, because
//!   PyMuPDF is on the Python side of the extraction contract.
//!
//! Modules, one concern each: `entry` (which directory an entry resolves to),
//! `chunks` (a chunk file read into a candidate), `question` (what the question asks for,
//! and whether it can stand on its own), `score` (the per-candidate arithmetic),
//! `budget` (the trim and the evidence ladder), `retrieve` (the sequence that ties them
//! together), `citation` (the metadata and the page ranges a hit carries), `cross` (the
//! whole library for one query, which is what the web app's search route answers with),
//! `prompt` (the message assembly and the output contract) and `answer` (the two context
//! paths, and the answer that comes off them).

pub mod answer;
pub mod budget;
pub mod chunks;
pub mod citation;
pub mod cross;
pub mod entry;
pub mod error;
pub mod prompt;
pub mod question;
pub mod retrieve;
pub mod score;
pub mod text;

pub use answer::{Answer, Engine, Prepared, Source, CLARIFICATION, GREETING_ANSWER, NO_SOURCE};
pub use budget::{
    evidence_blocks, split_chunk_paragraphs, trim_chunk_content, EvidenceHit, DEFAULT_TRIM_CHARS,
    DEFAULT_TRIM_PARAGRAPHS,
};
pub use chunks::Chunk;
pub use citation::{
    book_metadata, chapter_summary_map, is_page_count_question, page_count_payload, read_map,
    read_summary, summary_page_range, summary_pages, BookMetadata, ChapterSummaryMap, PageCountSource,
    PAGE_KIND_NOTE, SUMMARY_SCOPE,
};
pub use cross::{canonical_name, content_fingerprint, cross_document, Ranked};
pub use entry::ArchiveEntry;
pub use error::ChatError;
pub use prompt::{
    assemble_messages, evidence_budget, fit_summary_evidence, persona_note,
    python_json, requires_raw_evidence, structure_notes, PersonaNote, StructureNote, CHAT_HISTORY_LIMIT,
    OUTPUT_CONTRACT, PERSONA_PROMPTS,
};
pub use question::{
    asks_about_index, conversation_terms, is_ambiguous_followup, is_greeting, parse_chapter_token,
    question_signals, resolve_query, QuestionSignals, QUESTION_STOPWORDS, Turn,
};
pub use retrieve::{Request, Retriever, TrimSettings, trim_settings};
pub use score::{
    ensure_one_per_document, reciprocal_rank_fusion, score_chunk, minmax, unit_vector, Hit, MatchKind,
    ScoringPlan,
};