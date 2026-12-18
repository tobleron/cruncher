#!/usr/bin/env python3
"""
retrieval.py — the retrieval mathematics (task 00247).

Everything here is a free function with no chat state: parsing what a question
asks for, scoring and ranking candidate chunks, the retrieval trim, and the
vector helpers the optional semantic lane scales with. Split out of `chat.py` by
recurring `00001`, which measured 14 module-level functions (~190 lines) carrying
no class state beside a 1 259-line `DocumentChat`, plus the 161-line scoring loop
inside `find_relevant_chunks`.

`find_relevant_chunks` keeps its sequence in `chat.py` — resolve the archive,
load and cache the chunks, choose the index, apply the relevance floor and the
no-signal fallback — and delegates the arithmetic to `question_signals`,
`ScoringPlan` and `score_chunk` here.

`QUESTION_STOPWORDS` lives here because both sides need it: `find_relevant_chunks`
turns a question into search terms with it, and the follow-up resolution below
drops the same words from inherited terms. `DocumentChat.QUESTION_STOPWORDS`
keeps the public class name (imported as `scripts.chat.chat` or `chat.chat`, and
this module as `scripts.chat.retrieval`, `chat.retrieval` or a bare sibling), so
this module must not import from `chat` — the dependency runs one way.
"""

from __future__ import annotations

import re
import sys
from dataclasses import dataclass
from pathlib import Path

try:  # `scripts/` is on sys.path once any entry point has loaded it (chat.py does)
    from utils import bm25_score
except ImportError:  # loaded cold as a bare sibling: add the parent of this folder
    _scripts = str(Path(__file__).resolve().parent.parent)
    if _scripts not in sys.path:
        sys.path.insert(0, _scripts)
    from utils import bm25_score

# Stopwords for question-term extraction (task 056: chunk-level context trimming).
QUESTION_STOPWORDS = frozenset({
    "what", "when", "where", "which", "who", "whom", "why", "how", "does", "did", "the", "and",
    "for", "from", "with", "about", "this", "that", "are", "was", "were", "has", "have", "chapter",
    "section", "document", "book", "discuss", "describe", "tell",
})

# Spelled-out chapter numbers, including hyphenated compounds ("twenty-one").
CHAPTER_WORDS = {
    "one": 1, "two": 2, "three": 3, "four": 4, "five": 5, "six": 6, "seven": 7,
    "eight": 8, "nine": 9, "ten": 10, "eleven": 11, "twelve": 12, "thirteen": 13,
    "fourteen": 14, "fifteen": 15, "sixteen": 16, "seventeen": 17, "eighteen": 18,
    "nineteen": 19, "twenty": 20, "thirty": 30, "forty": 40, "fifty": 50,
    "sixty": 60, "seventy": 70, "eighty": 80, "ninety": 90, "hundred": 100,
}


def parse_chapter_token(token: str):
    """Numeric chapter value from a digit, a spelled-out word, or a hyphenated pair."""
    token = (token or "").strip().casefold()
    if token.isdigit():
        return int(token)
    if token in CHAPTER_WORDS:
        return CHAPTER_WORDS[token]
    if "-" in token:
        parts = token.split("-")
        if len(parts) == 2 and parts[0] in CHAPTER_WORDS and parts[1] in CHAPTER_WORDS:
            return CHAPTER_WORDS[parts[0]] + CHAPTER_WORDS[parts[1]]
    return None


def result_key(item) -> tuple:
    """Identity of a retrieval hit across per-document result lists."""
    file = item.get("file")
    return (str(item.get("document", "")), getattr(file, "name", str(file)))


def reciprocal_rank_fusion(ranked_lists, k: int = 60) -> list:
    """Fuse per-document rankings into one list; `score` becomes the fused rank score."""
    fused = {}
    order = {}
    for ranked in ranked_lists:
        for rank, item in enumerate(ranked):
            key = result_key(item)
            fused[key] = fused.get(key, 0.0) + 1.0 / (k + rank + 1)
            order.setdefault(key, item)
    merged = []
    for key, item in order.items():
        item = dict(item)
        item.setdefault("orig_score", item.get("score", 0.0))
        item["score"] = fused[key]
        item["rrf_score"] = fused[key]
        merged.append(item)
    merged.sort(key=lambda entry: entry["score"], reverse=True)
    return merged


def ensure_one_per_document(results, per_doc, doc_names, top_n):
    """Give every selected document at least one hit, keeping the ranking intact."""
    if len(doc_names) <= 0 or len(doc_names) > top_n:
        return results
    results = list(results)
    present = {item.get("document") for item in results}
    for doc_name, ranked in zip(doc_names, per_doc):
        if doc_name in present or not ranked:
            continue
        candidate = dict(ranked[0])
        candidate.setdefault("orig_score", candidate.get("score", 0.0))
        results.append(candidate)
        present.add(doc_name)
    results.sort(key=lambda entry: entry.get("score", 0.0), reverse=True)
    return results[:max(top_n, len(doc_names))]


# A follow-up resolves against earlier turns; these carry no terms of their own.
_FOLLOWUP_PRONOUNS = {"it", "its", "that", "this", "those", "these", "them", "they", "their", "theirs",
                      "he", "she", "him", "her", "hers", "his", "himself", "herself", "itself", "one",
                      "ones", "one's", "there", "here", "so", "such"}
_FOLLOWUP_ELLIPSIS_RE = re.compile(
    r"^(and|also|what about|how about|more|again|continue|go on|why|how|then|and then|ok|okay|sure)\b",
    re.IGNORECASE)


def conversation_terms(history, max_turns: int = 2) -> list:
    """Searchable terms from the recent user turns, pronouns and stopwords dropped."""
    terms = []
    if not history:
        return terms
    user_turns = [m for m in history
                  if isinstance(m, dict) and m.get("role") == "user" and str(m.get("content", "")).strip()]
    for message in user_turns[-max_turns:]:
        for token in re.findall(r"[\w'-]+", str(message.get("content", "") or "").lower()):
            if len(token) > 2 and token not in _FOLLOWUP_PRONOUNS and token not in QUESTION_STOPWORDS:
                terms.append(token)
    return terms


def resolve_query(question: str, history=None) -> tuple:
    """Resolve a follow-up against the conversation; returns (query, inherited_terms).

    A pronoun or a one-term question inherits terms from the recent user turns, so
    "what does it say about the abbey?" can still retrieve. Returns the question
    untouched and no inherited terms when nothing is ambiguous.
    """
    question = (question or "").strip()
    if not question:
        return question, []
    own_terms = [t for t in re.findall(r"[\w'-]+", question.lower())
                 if len(t) > 2 and t not in _FOLLOWUP_PRONOUNS and t not in QUESTION_STOPWORDS]
    lowered = question.lower().strip(" ?!.")
    has_pronoun = any(w in _FOLLOWUP_PRONOUNS for w in re.findall(r"[\w']+", question.lower()))
    is_short_followup = len(own_terms) <= 1 or bool(_FOLLOWUP_ELLIPSIS_RE.match(lowered))
    inherited = conversation_terms(history)
    if (has_pronoun or is_short_followup) and inherited:
        return (question + " " + " ".join(inherited)).strip(), inherited
    return question, []


def is_ambiguous_followup(question: str, history=None) -> bool:
    """True when a multi-document question cannot be attributed to one document."""
    own_terms = [t for t in re.findall(r"[\w'-]+", (question or "").lower())
                 if len(t) > 2 and t not in _FOLLOWUP_PRONOUNS and t not in QUESTION_STOPWORDS]
    has_pronoun = any(w in _FOLLOWUP_PRONOUNS for w in re.findall(r"[\w']+", (question or "").lower()))
    no_anchor = not conversation_terms(history)
    return (len(own_terms) <= 1) and no_anchor and bool(
        has_pronoun or _FOLLOWUP_ELLIPSIS_RE.match((question or "").lower().strip(" ?!.")))


def minmax(values):
    """Scale every value into 0..1 (span 0 maps to 0.0), keeping the keys."""
    if not values:
        return {}
    lo, hi = min(values.values()), max(values.values())
    span = hi - lo
    return {k: ((v - lo) / span) if span > 0 else 0.0 for k, v in values.items()}


def unit_vector(vec):
    """Normalise a vector to length 1; a zero vector is returned as it came."""
    import numpy as _np

    n = _np.linalg.norm(vec)
    return vec / n if n > 0 else vec


# --- the retrieval budget (tasks 056, 00207, 00218) ---

# Keep at most this many relevant body paragraphs per chunk, and never let a
# trimmed chunk exceed this many characters. This is a *retrieval* budget — chunk
# files themselves are whole sections and routinely exceed it. Measured
# 2026-12-13 on a fresh Bloodlines run: median paragraph 2,830 chars, so the old
# 2,000 budget truncated most best paragraphs mid-thought (the probe term
# survived the trim in only 10/14 cases); at 8,000, 14/14 — and 3 hits × 8,000
# stays far under the 120,000 chat-evidence budget.
DEFAULT_TRIM_PARAGRAPHS = 3
DEFAULT_TRIM_CHARS = 8000

# Weight of terms inherited from earlier conversation turns (task 058).
INHERITED_WEIGHT = 0.4
BONUS_INDEX_BACK_MATTER = 30.0
BONUS_REQUESTED_CHAPTER = 100.0
BONUS_PAGE_MATCH = 8.0


def split_chunk_paragraphs(content: str) -> list:
    """Split chunk markdown content into non-empty paragraphs (heading/metadata/body aware)."""
    parts = re.split(r"\n\s*\n", (content or "").strip())
    return [part.strip() for part in parts if part and part.strip()]


def trim_chunk_content(content: str, question_words: set, max_paragraphs: int = None,
                       max_chars: int = None) -> str:
    """Trim a chunk's body down to the paragraphs relevant to the question (task 056)."""
    max_paragraphs = max_paragraphs if max_paragraphs is not None else DEFAULT_TRIM_PARAGRAPHS
    max_chars = max_chars if max_chars is not None else DEFAULT_TRIM_CHARS
    paragraphs = split_chunk_paragraphs(content)
    if len(paragraphs) < 3 or not question_words:
        return content
    heading = paragraphs[0]
    meta = paragraphs[1] if re.search(r"\bsource\b", paragraphs[1], re.I) else ""
    body = paragraphs[2:] if meta else paragraphs[1:]
    if not body:
        return content

    def tokens(paragraph: str) -> set:
        return set(re.findall(r"[\w'-]+", paragraph.lower()))

    scored = []
    for index, paragraph in enumerate(body):
        shared = sum(1 for word in question_words if word in tokens(paragraph))
        scored.append((shared, len(paragraph), index, paragraph))
    matching = [item for item in scored if item[0] > 0]
    if not matching:
        return content
    matching.sort(key=lambda item: (-item[0], -item[1], item[2]))
    # Keep the best-matching paragraph at all costs (task 00218): the old shrink
    # loop dropped paragraphs over the budget whole, so a chunk whose only match
    # was one long paragraph came back as just its heading and source line.
    # Truncate that paragraph to the budget (with a marker) instead of dropping it.
    marker = "[… excerpt truncated …]"
    header_parts = [heading] + ([meta] if meta else [])
    header = "\n\n".join(header_parts)
    avail = max_chars - len(header) - 2  # room for "\n\n" + first paragraph
    best_index, best = matching[0][2], matching[0][3]
    if len(best) <= avail:
        kept_best = best
    elif avail > len(marker):
        kept_best = best[:avail - len(marker)].rstrip() + marker
    elif avail > 0:
        kept_best = best[:avail]
    else:
        kept_best = best
    kept = [(best_index, kept_best)]
    used = len(header) + 2 + len(kept_best)
    for score, size, index, paragraph in matching[1:]:
        if len(kept) >= max_paragraphs: break
        addition = len(paragraph) + 2
        if used + addition > max_chars: continue
        kept.append((index, paragraph)); used += addition
    # original source order
    ordered = [text for _index, text in sorted(kept)]
    trimmed = "\n\n".join(header_parts + ordered).strip()
    return trimmed if trimmed else content


# --- what the question asks for, and the arithmetic over the candidates ---


@dataclass(frozen=True)
class QuestionSignals:
    """Everything the question says about what to retrieve (parsed once)."""

    question_lower: str
    words: frozenset
    requested_chapters: frozenset
    pages: tuple
    asks_opening: bool = False
    asks_ending: bool = False
    asks_index: bool = False
    asks_bibliography: bool = False

    @property
    def searchable(self) -> bool:
        """True when the question carries a term, a chapter or a position.

        A cited page alone does not count (as before the split): "p. 42" is
        scored by `score_chunk`, and when nothing covers it the caller falls back.
        """
        return bool(self.words or self.requested_chapters or self.asks_opening
                    or self.asks_ending or self.asks_index or self.asks_bibliography)


def question_signals(question: str) -> QuestionSignals:
    """Parse a question into the terms and structural requests retrieval scores by."""
    question_lower = (question or "").lower()
    words = frozenset(w for w in re.findall(r"[\w'-]+", question_lower)
                      if len(w) > 2 and w not in QUESTION_STOPWORDS)
    requested = {num for token in re.findall(r"\bchapter\s+(\d{1,3}|[a-z]+(?:-[a-z]+)?)\b", question_lower)
                 for num in [parse_chapter_token(token)] if num is not None}
    pages = tuple(int(p) for p in re.findall(r"\bp(?:age)?\s*\.?\s*(\d+)\b", question_lower))
    return QuestionSignals(
        question_lower=question_lower,
        words=words,
        requested_chapters=frozenset(requested),
        pages=pages,
        asks_opening=bool(re.search(r"\b(opening|beginning|first)\s+(?:chapter|section)\b", question_lower)),
        asks_ending=bool(re.search(r"\b(last|final|ending)\s+(?:chapter|section)\b", question_lower)),
        asks_index=bool(re.search(r"\bindex\b", question_lower)),
        asks_bibliography=bool(re.search(r"\b(bibliography|references)\b", question_lower)),
    )


@dataclass(frozen=True)
class ScoringPlan:
    """The prepared context every candidate chunk is scored against."""

    document: str
    scoring_index: dict
    query_list: list
    inherited_list: list
    semantic_scores: dict
    max_chapter_number: int
    trim_paragraphs: int
    trim_chars: int


def score_chunk(plan: ScoringPlan, entry: dict, signals: QuestionSignals):
    """Score one chunk against the question; None when it scored nothing.

    Keyword BM25 first, then the title match, then the structural bonuses the
    question asked for (an index back matter, a requested chapter, the opening or
    final chapter, a cited physical page), and the semantic term when the lane is
    on. Task 00237 keeps the whole chapter alongside the trimmed excerpt so the
    evidence assembly can send it entire when it fits the request's share.
    """
    doc_id = entry["file"].name
    text_score = bm25_score(plan.scoring_index, doc_id, plan.query_list)
    if plan.inherited_list:
        text_score += INHERITED_WEIGHT * bm25_score(plan.scoring_index, doc_id, plan.inherited_list)
    score = text_score
    title_tokens = set(re.findall(r"[\w'-]+", entry["title"].lower()))
    title_hits = sum(1 for word in plan.query_list if word in title_tokens)
    score += min(6.0, 2.0 * title_hits)

    # An index question should retrieve the actual index back matter, not
    # chapters that merely discuss an index. Illustration indexes remain
    # eligible when the question asks about illustrations.
    if signals.asks_index:
        title_lower = entry["title"].casefold()
        if re.match(r"^index(?:\s|$)", title_lower):
            score += BONUS_INDEX_BACK_MATTER
        else:
            score *= 0.25

    if signals.asks_bibliography:
        title_lower = entry["title"].casefold()
        if re.match(r"^(?:bibliography|references)(?:\s|$)", title_lower):
            score += BONUS_INDEX_BACK_MATTER
        else:
            score *= 0.25

    chapter_num = entry["chapter_number"]
    if chapter_num is not None and chapter_num in signals.requested_chapters:
        score += BONUS_REQUESTED_CHAPTER
    if signals.asks_opening and chapter_num == 1:
        score += 20
    if signals.asks_ending and chapter_num is not None:
        # Keep the final numbered chapter ahead of appendices/references.
        if chapter_num == plan.max_chapter_number:
            score += 20

    # If the user cites a physical page, prefer the chunk whose source span
    # contains it; don't accidentally reuse another map entry.
    for page in signals.pages:
        if entry["page_range"] and entry["page_range"][0] <= page <= entry["page_range"][1]:
            score += BONUS_PAGE_MATCH

    # Criterion 5: Semantic similarity (fix #3, task 058: hybrid keyword+semantic)
    if doc_id in plan.semantic_scores:
        score += plan.semantic_scores[doc_id]

    if score <= 0:
        return None
    return {
        "score": score,
        "text_score": text_score,
        "file": entry["file"],
        "content": trim_chunk_content(entry["content"], signals.words,
                                      max_paragraphs=plan.trim_paragraphs, max_chars=plan.trim_chars),
        # Task 00237: the whole chapter, kept so the evidence assembly can send
        # it entire when it fits the request's share.
        "full_content": entry["content"],
        "title": entry["title"],
        "document": plan.document,
        "page_range": entry["page_range"],
        "source_range": entry["source_range"],
        "chapter": entry.get("chapter_label") or entry["title"],
    }