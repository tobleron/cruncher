#!/usr/bin/env python3
"""
evidence.py — shaping what the model is given (task 00247).

The two context paths and everything that builds their payload: complete
generated summaries when every selected document has one, and ranked raw chunks
as the fallback — plus the evidence fitting, the raw-evidence detector and the
shared message assembly both paths end with. Split out of `chat.py` by recurring
`00001`, which measured `_prepare_summary_payload` at 163 lines and
`prepare_question_payload` at 172 inside a 37-method `DocumentChat`, with the
message assembly duplicated between them.

`chat` is passed in rather than imported: the functions read the archive through
``chat._archive_path`` and take metadata through ``citation.book_metadata``, so
the dependency runs one way — `chat` imports this module, never the reverse. That
is the shape `_hybrid_raw_with_summary_orientation` already had, which took the
chat object as `method_self`.

`CHAT_HISTORY_LIMIT` is defined here because this module builds the messages;
`chat.py` re-exports it, which is what `modes.py` and the retired web app import.
"""

from __future__ import annotations

import json
import os
import re
from pathlib import Path

try:  # imported as scripts.chat.evidence or chat.evidence (a package parent exists)
    from .citation import (PAGE_KIND_NOTE, book_metadata, is_page_count_question, page_count_payload,
                           read_summary, summary_page_range, summary_pages)
    from .retrieval import ensure_one_per_document, reciprocal_rank_fusion, resolve_query
except ImportError:  # bare top-level sibling: scripts/chat on sys.path, no package parent
    import sys as _sys
    from pathlib import Path as _Path

    _here = str(_Path(__file__).resolve().parent)
    if _here not in _sys.path:
        _sys.path.insert(0, _here)
    from citation import (PAGE_KIND_NOTE, book_metadata, is_page_count_question, page_count_payload,
                          read_summary, summary_page_range, summary_pages)
    from retrieval import ensure_one_per_document, reciprocal_rank_fusion, resolve_query

# Shared conversation-history window (task 061): the web UI and LLM payloads
# must send the same number of recent messages.
CHAT_HISTORY_LIMIT = 8

OUTPUT_CONTRACT = (
    "\n\nOutput contract: structure the answer as 'Answer:' then 'Evidence:' (with citations), "
    "'Confidence:' (high/medium/low + why), 'Gaps:' (what is not established; explicitly say "
    "insufficient evidence rather than guessing), and 'Suggested follow-ups:'."
)

_RAW_REQUIRED_PATTERNS = [
    r"\bexact(?:ly|\s+word|\s+wording|\s+text|\s+quote)?\b", r"\bword[ -]for[ -]word\b",
    r"\bverbatim\b", r"\bquot(e|ation|ed)\b", r"\bexact words\b", r"\bas written\b",
    r"\bon page\b", r"\bp(?:age)?\s*\.?\s*\d+\b", r"\bpage\s+\d+\b",
    r"\bwhat does (?:the\s+)?(?:book|text|author|it)\s+say\b",
    r"\bcompare\b", r"\bcontrast\b", r"\bdifference between\b", r"\bvs\.?\b", r"\bversus\b"]
_RAW_REQUIRED_RES = [re.compile(pat, re.IGNORECASE) for pat in _RAW_REQUIRED_PATTERNS]
_SUMMARY_PREFERRED_RE = re.compile(
    r"\b(overview|summar(y|ize|ise)|tl;?dr|key points|main points|in general|broadly)\b", re.IGNORECASE)


def requires_raw_evidence(question: str) -> bool:
    """True when the question needs page-level source text, not a generated summary."""
    if not question:
        return False
    if _SUMMARY_PREFERRED_RE.search(question) and not re.search(r"\bexact|\bquote\b|verbatim", question, re.I):
        return False
    return any(pattern.search(question) for pattern in _RAW_REQUIRED_RES)


def fit_summary_evidence(blocks, question, max_chars, structure_notes=None):
    """Reduce whole summary blocks to the ones this question actually concerns."""
    question_terms = {t for t in re.findall(r"[\w'-]+", question.lower()) if len(t) > 2}
    boilerplate_prefixes = (
        "PDF_PHYSICAL_PAGE", "PAGE RANGE IN BOOK", "ACTUAL PDF PAGE RANGE",
        "CHAPTER TITLE PDF PAGE", "CHAPTER TITLE PRINTED PAGE", "PRINTED PAGE RANGE",
        "SUMMARY PAGE RANGE PDF", "SUMMARY PAGE RANGE PRINTED", "SUMMARY SCOPE",
        "SUMMARY AVAILABLE", "RAW TEXT AVAILABLE",
        "The page range identifies source pages", "This is the complete generated")

    def section_lines(block_text):
        return "\n".join(ln for ln in block_text.splitlines()
                         if not any(ln.strip().startswith(pfx) for pfx in boilerplate_prefixes)).strip()

    def relevance(text):
        lower = text.lower()
        return sum(lower.count(t) for t in question_terms)

    reduced = sorted((section_lines(b) for b in blocks), key=relevance, reverse=True)
    out = []
    used = 0
    for text in reduced:
        if not text:
            continue
        if used + len(text) + 2 > max_chars:
            break
        out.append(text)
        used += len(text) + 2
    if structure_notes:
        notes = "\n\n".join(f"[DOCUMENT MAP: {n.get('document')}]\n{n.get('excerpt', '')}" for n in structure_notes)
        if used + len(notes) + 2 <= max_chars:
            out.append(notes)
    return "\n\n".join(out)


def hybrid_orientation(chat, doc_names, budget_chars: int):
    """Framing block of complete generated summaries, for questions needing raw evidence.

    task 0102: this used to be `return None`, so `context_mode: "raw-chunk-hybrid"`
    described a context that was never built. It now returns the summary framing —
    all-or-nothing, because orientation that covers only some selected documents
    would misdescribe the rest — and the caller labels the context from the result.
    """
    blocks = []
    used = 0
    for doc_name in doc_names:
        summary = (chat._summary_md(doc_name) or "").strip()
        if not summary:
            return None  # at least one document has no summary: not a hybrid context
        room = budget_chars - used
        if room < 1000:
            return None  # budget exhausted before every document was framed
        if len(summary) > room:
            summary = summary[:room] + "\n[... summary truncated to fit chat context budget ...]"
        blocks.append(f"[SUMMARY: document={doc_name}]\n{summary}")
        used += len(blocks[-1]) + 2
    return "\n\n".join(blocks) if blocks else None


def chapter_summary_map(chat, doc_name: str) -> dict:
    """Chapter lookup for the raw-evidence path (task 00237).

    Returns ``{"by_file": {chunk file name: summary},
    "by_title": {casefold title: summary}}`` from the generated
    ``summaries/summary.json`` ledger. A chapter's summary is the lossy
    stand-in for its full text when the text does not fit the request's
    share; both are available once the pipeline has finished. Empty maps
    when the document has no summaries.
    """
    data = read_summary(chat._archive_path(doc_name))
    by_file, by_title = {}, {}
    for chapter in data.get("chapter_summaries") or []:
        if not isinstance(chapter, dict):
            continue
        text = str(chapter.get("summary") or "").strip()
        if not text:
            continue
        if chapter.get("chunk_file"):
            by_file[Path(str(chapter["chunk_file"])).name] = text
        title = str(chapter.get("title") or "").strip().casefold()
        if title:
            by_title.setdefault(title, text)
    return {"by_file": by_file, "by_title": by_title}


def structure_notes(chat, doc_names: list, question: str) -> list:
    """Map warnings about an absent printed index, for a question asking about one."""
    asks_about_index = bool(re.search(r"\bindex\b", question, re.IGNORECASE))
    notes = []
    for doc_name in doc_names:
        try:
            import yaml

            map_data = yaml.safe_load((chat._archive_path(doc_name) / "map.yaml").read_text(encoding="utf-8")) or {}
            for warning in map_data.get("warnings", []):
                if asks_about_index and "index" in warning.lower():
                    notes.append({"document": doc_name, "title": "Document structure warning",
                                  "chunk": "map.yaml", "pages": None, "excerpt": warning})
        except (OSError, ValueError):
            continue
    return notes


def evidence_budget() -> int:
    """Conservative ceiling on retrieved evidence characters for one request."""
    return max(4000, int(os.environ.get("DATA_CRUNCHER_LLM_MAX_CHAT_CHARS", "120000")))


def assemble_messages(chat, system_prompt: str, persona: str, history, question: str,
                      evidence: str, evidence_label: str) -> list:
    """System prompt + persona + output contract, the history window, then the question."""
    persona_note = chat._persona_note(persona)
    if persona_note:
        system_prompt = f"{system_prompt}\n\n{persona_note}"
    system_prompt = system_prompt + OUTPUT_CONTRACT
    messages = [{"role": "system", "content": system_prompt}]
    for message in (history or [])[-CHAT_HISTORY_LIMIT:]:
        role, content = message.get("role"), str(message.get("content", ""))
        if role in {"user", "assistant"} and content.strip():
            messages.append({"role": role, "content": content[:4000]})
    messages.append({"role": "user", "content": f"Question: {question}\n\n{evidence_label}\n{evidence}"})
    return messages


def prepare_summary_payload(chat, doc_names: list, question: str, history: list = None,
                            persona: str = "default") -> dict | None:
    """Send complete ingestion-time summaries instead of ranked raw excerpts.

    Returns None unless every selected document has a usable generated summary,
    allowing the existing raw-chunk retrieval path to remain a fallback.
    """
    blocks = []
    sources = []
    for doc_name in doc_names:
        data = read_summary(chat._archive_path(doc_name))
        if not data:
            continue
        chapters = data.get("chapter_summaries") if isinstance(data.get("chapter_summaries"), list) else []
        overall = str(data.get("overall_summary") or "").strip()
        has_section_summary = any(
            isinstance(chapter, dict) and str(chapter.get("summary") or "").strip()
            for chapter in chapters
        )
        if not has_section_summary and not overall:
            continue
        metadata = book_metadata(chat, doc_name)
        document_title = metadata["document_title"]
        total_pages = metadata["total_pdf_pages"]
        block = [
            f"[BOOK SUMMARY BEGIN: document={doc_name}]",
            f"Document title: {document_title}",
            f"Total physical PDF pages: {total_pages if total_pages is not None else 'not available'}",
            PAGE_KIND_NOTE,
            "Page-count source: " + metadata["page_count_source"] + ("; metadata mismatches=" + "; ".join(metadata["page_count_mismatch"]) if metadata["page_count_mismatch"] else ""),
            "Summary scope: complete generated chapter-summary ledger; lossy; not raw full text. Raw source is available for exact detail.",
            "DOCUMENT METADATA: " + json.dumps({k: v for k, v in metadata.items() if k not in {"chapter_map", "summary_map", "page_numbering", "printed_page_map", "unnumbered_pdf_pages"}}, ensure_ascii=False),
            "CHAPTER MAP (title page + actual/summary ranges; PDF and printed pages separate): " + json.dumps(metadata["chapter_map"], ensure_ascii=False),
            "SUMMARY MAP: " + json.dumps(metadata["summary_map"], ensure_ascii=False),
            "This is the complete generated book-summary ledger for this document; no sections have been ranked away or omitted.",
        ]
        if overall:
            block.extend(["", "## Overall generated summary", overall])
        if chapters:
            block.extend(["", "## Complete chapter/section summary list"])
        for index, chapter in enumerate(chapters, 1):
            if not isinstance(chapter, dict):
                continue
            title = str(chapter.get("title") or f"Section {index}").strip()
            summary_text = str(chapter.get("summary") or "").strip()
            if not summary_text:
                continue
            page_range_value = chapter.get("page_range_pdf", chapter.get("page_range", "not available"))
            page_range = summary_page_range(page_range_value)
            pages = summary_pages(page_range_value)
            start_pdf = chapter.get("start_pdf_page")
            end_pdf = chapter.get("end_pdf_page")
            title_pdf = chapter.get("title_pdf_page", start_pdf)
            printed_range = chapter.get("page_range_printed")
            summary_scope = chapter.get("summary_scope", "generated summary of this chunk/section; not raw full text")
            block.extend([
                "",
                f"### {index}. {title}",
                f"PAGE RANGE IN BOOK: {page_range}",
                f"PAGE RANGE IN BOOK (PDF physical pages): {page_range}",
                f"ACTUAL PDF PAGE RANGE: {start_pdf if start_pdf is not None else page_range}-{end_pdf if end_pdf is not None else 'unknown'}",
                f"CHAPTER TITLE PDF PAGE: {title_pdf if title_pdf is not None else 'unknown'}",
                f"CHAPTER TITLE PRINTED PAGE: {chapter.get('title_printed_page') if chapter.get('title_printed_page') is not None else 'not inferred/unknown'}",
                f"PRINTED PAGE RANGE: {printed_range or 'not inferred/unknown'}",
                f"SUMMARY PAGE RANGE PDF: {page_range}",
                f"SUMMARY PAGE RANGE PRINTED: {printed_range or 'not inferred/unknown'}",
                f"SUMMARY SCOPE: {summary_scope}",
                f"SUMMARY AVAILABLE: {chapter.get('summary_available', True)}",
                f"RAW TEXT AVAILABLE: {chapter.get('raw_text_available', True)}",
                "The page range identifies source pages in this same book; the summary itself is not raw full text.",
                summary_text,
            ])
            sources.append({
                "document": doc_name,
                "document_title": document_title,
                "chunk": str(chapter.get("chunk_file") or f"summaries/summary.json#chapter-{index}"),
                "pages": pages,
                "source_range": chapter.get("source_range"),
                "title": title,
                "excerpt": summary_text[:500],
                "match": "ingestion-summary",
                "page_range": page_range,
                "start_pdf_page": start_pdf, "end_pdf_page": end_pdf,
                "title_pdf_page": title_pdf, "title_printed_page": chapter.get("title_printed_page"),
                "start_printed_page": chapter.get("start_printed_page"), "end_printed_page": chapter.get("end_printed_page"),
                "summary_page_range_pdf": page_range, "summary_page_range_printed": printed_range,
                "summary_available": chapter.get("summary_available", True),
                "summary_scope": summary_scope, "raw_text_available": chapter.get("raw_text_available", True),
                "chapter": title,
            })
        key_topics = data.get("key_topics") or []
        if key_topics:
            block.extend(["", "## Generated key topics", ", ".join(map(str, key_topics))])
        block.append(f"[BOOK SUMMARY END: document={doc_name}]")
        blocks.append("\n".join(block))
        if not any(s["document"] == doc_name and s["match"] == "ingestion-summary" for s in sources):
            pages = [1, total_pages] if isinstance(total_pages, int) and total_pages > 0 else None
            sources.append({
                "document": doc_name, "document_title": document_title,
                "chunk": "summaries/summary.json", "pages": pages, "source_range": None,
                "title": document_title, "excerpt": overall[:500], "match": "ingestion-summary",
                "page_range": f"1-{total_pages}" if pages else "not available",
            })
    if not blocks or len({item["document"] for item in sources}) < len(set(doc_names)):
        return None

    notes = structure_notes(chat, doc_names, question)
    evidence = "\n\n".join(blocks)
    if notes:
        evidence += "\n\n" + "\n\n".join(
            f"[DOCUMENT MAP: document={item['document']}; file=map.yaml]\n{item['excerpt']}"
            for item in notes
        )
    max_chat_chars = evidence_budget()
    context_status = "complete"
    if len(evidence) > max_chat_chars:
        evidence = fit_summary_evidence(blocks, question, max_chat_chars, notes)
        context_status = "reduced"
        if len(evidence) > max_chat_chars:
            evidence = evidence[:max_chat_chars] + "\n\n[evidence truncated to fit chat context budget]"
            context_status = "truncated"
    system_prompt = (
        "Answer only from the supplied complete generated book summaries. Use every supplied section when relevant; "
        "do not claim to have searched raw pages. Cite factual claims with document, section, and the exact PAGE RANGE IN BOOK "
        "shown in metadata. Page ranges identify which part of the same selected book the summary summarizes. "
        "Generated summaries can omit fine detail; if a very specific requested fact is not present in the supplied summaries, "
        "say it is not in the supplied summaries rather than guessing; do not invent quotations. "
        "Use DOCUMENT METADATA and CHAPTER MAP as app-generated facts, but respect page_count_mismatch and unknowns. "
        "Total PDF page count is deterministic metadata; do not infer total pages from a chapter end, chunk, or summary range. "
        "Distinguish PDF_PHYSICAL_PAGE from PRINTED_PAGE, CONTENT_PAGE, ACTUAL_PAGE_RANGE, SUMMARY_PAGE_RANGE, and CHUNK_PAGE_RANGE. "
        "Chapter title pages, start/end PDF pages, printed pages, and summary source ranges are separate. "
        "A chapter summary is lossy evidence for its stated source range, not raw full text; use raw source for exact detail. "
        "Conversation history may resolve references but is not evidence. "
        "Cite every factual claim with the exact document, chapter, chunk filename, and source page range "
        "(e.g., 'Chapter 3, pages 12-15'); for each claim include the specific page range(s) the answer draws from."
    )
    messages = assemble_messages(chat, system_prompt, persona, history, question, evidence,
                                 "Complete generated book summaries:")
    return {"messages": messages, "sources": sources + notes, "context_mode": "ingestion-summary",
            "context_evidence": evidence, "context_status": context_status}


def prepare_question_payload(chat, doc_names: list, question: str, history: list = None,
                             top_n: int = 5, persona: str = "default") -> dict:
    """Prefer complete generated summaries; retrieve ranked raw chunks only as fallback."""
    if is_page_count_question(question):
        return page_count_payload(chat, doc_names, question)
    raw_required = requires_raw_evidence(question)
    if not raw_required:
        summary_payload = prepare_summary_payload(chat, doc_names, question, history=history, persona=persona)
        if summary_payload is not None:
            return summary_payload
    retrieval_question, inherited_terms = resolve_query(question, history)
    per_doc = [chat.find_relevant_chunks(doc_name, retrieval_question, top_n=top_n,
                                         inherited_terms=inherited_terms) for doc_name in doc_names]
    results = reciprocal_rank_fusion(per_doc, k=60)[:top_n]
    results = ensure_one_per_document(results, per_doc, doc_names, top_n)
    asks_about_index = bool(re.search(r"\bindex\b", question, re.IGNORECASE))
    notes = structure_notes(chat, doc_names, question)
    # When the map explicitly says the printed index is absent, body chunks
    # that happen to contain the word "index" are not evidence of an index.
    if asks_about_index and notes:
        results = []
    if not results and not notes:
        return {"messages": None, "sources": [], "context_evidence": "", "context_mode": "raw-chunk-fallback"}
    no_match_fallback = bool(results) and not notes and all(
        item.get("match") == "fallback" for item in results
    )

    max_chat_chars = evidence_budget()

    # Task 00238: everything appended besides the excerpts (orientation,
    # metadata, the fallback note) is built and measured FIRST and
    # reserved out of the budget, so the assembled evidence is bounded
    # as a whole, not just the excerpt loop. If metadata alone would take
    # more than half the budget, each document's block is capped with a
    # marker, so excerpts keep the other half.
    orientation = hybrid_orientation(chat, doc_names, max_chat_chars // 4) if raw_required else None
    orientation_block = None
    if orientation:
        orientation_block = (
            "[SUMMARY ORIENTATION: complete generated summaries for the selected documents. "
            "Use them to orient the answer; cite page-level claims from the ranked excerpts below.]\n"
            + orientation
        )
    coverage_note = (
        "Complete generated summaries frame the answer above; the ranked excerpts below are the "
        "page-level evidence."
        if orientation else
        "Summary is unavailable for at least one selected document; raw ranked chunks follow. "
        "Do not claim complete generated-summary coverage."
    )
    metadata_blocks = []
    for doc_name in doc_names:
        metadata = book_metadata(chat, doc_name)
        metadata_blocks.append(
            f"[RAW-CHUNK DOCUMENT METADATA: document={doc_name}]\n"
            + json.dumps(metadata, ensure_ascii=False)
            + "\n" + coverage_note
        )
    fallback_note = (
        "[NOTE: no excerpt directly matched the query terms; the excerpts below are the "
        "opening/first sections of the document. Answer only if the excerpts support it; "
        "otherwise say the evidence is insufficient.]\n\n"
        if no_match_fallback else ""
    )

    def overhead() -> int:
        return (len(orientation_block or "") + len(fallback_note)
                + sum(len(m) + 2 for m in metadata_blocks))

    metadata_cap = max_chat_chars // 2
    if metadata_blocks and overhead() > metadata_cap:
        per_block = max(400, (metadata_cap - len(orientation_block or "") - 2 * len(metadata_blocks))
                        // len(metadata_blocks))
        metadata_blocks = [
            (m[:per_block] + "\n[... metadata truncated to fit chat context budget ...]")
            if len(m) > per_block else m
            for m in metadata_blocks
        ]
    evidence_budget_chars = max(1000, max_chat_chars - overhead())

    # Task 00237: the evidence for a hit is, in order of preference,
    # (1) the WHOLE chapter when it fits this request's fair share,
    # (2) the chapter's generated summary when the whole text does not
    # fit, and only then (3) the retrieval-trimmed paragraphs. Every
    # hit path (scored and fallback) goes through this one decision,
    # so the bound applies to both and one oversized chunk can no
    # longer consume the budget alone.
    summary_maps = {doc_name: chapter_summary_map(chat, doc_name) for doc_name in doc_names}
    evidence_chunks = []
    used_chars = 0
    for i, item in enumerate(results, 1):
        header = (
            f"[SOURCE {i}: document={item['document']}; file={item['file'].name}; "
            f"{'EPUB source pages=' + item['source_range'] if item.get('source_range') else 'physical PDF pages=' + str(item['page_range'] or 'not available')}]\n"
        )
        remaining = evidence_budget_chars - used_chars - len(header)
        if remaining <= 200 and evidence_chunks:
            break
        # Fair share of what is left, across this hit and the ones after it.
        share = max(200, remaining // max(1, len(results) - i + 1))
        full = item.get("full_content") or item["content"]
        maps = summary_maps.get(item["document"]) or {"by_file": {}, "by_title": {}}
        chapter_summary = maps["by_file"].get(item["file"].name)
        if chapter_summary is None:
            chapter_summary = maps["by_title"].get(str(item.get("title") or "").strip().casefold())
        if len(full) <= share:
            body = full                                  # (1) whole chapter
        elif chapter_summary:
            body = (f"[CHAPTER SUMMARY: file={item['file'].name}; the generated summary of this "
                    f"chapter, not raw full text]\n{chapter_summary}")  # (2) summary
        else:
            body = item["content"]                       # (3) trimmed paragraphs
        if len(body) > share:
            body = body[:max(200, share)] + "\n[... excerpt truncated to fit chat context budget ...]"
        chunk_block = header + body
        evidence_chunks.append(chunk_block)
        used_chars += len(chunk_block) + 2
    evidence_chunks.extend(
        f"[DOCUMENT MAP: document={item['document']}; file=map.yaml]\n{item['excerpt']}"
        for item in notes
    )
    raw_evidence = "\n\n".join(evidence_chunks)
    # (task 0102's orientation framing and the metadata blocks were built
    # above, before the excerpt loop, so their size is part of the budget.)
    evidence = fallback_note + "\n\n".join(
        ([orientation_block] if orientation_block else []) + metadata_blocks + [raw_evidence]
    )
    system_prompt = (
        "Answer only from the supplied document excerpts. Cite factual claims with the exact document, "
        "chunk filename, and the source location shown in the source metadata (physical PDF pages or EPUB source pages). If the excerpts do not "
        "establish an answer, say so and identify the evidence gap. Do not guess or present the author's "
        "claims as independently verified facts. Conversation history may resolve references but is not evidence. "
        "Use explicit DOCUMENT METADATA/CHAPTER MAP when present; respect mismatches and unknowns; "
        "PDF physical pages, printed pages, content pages, actual source ranges, chunk ranges, and summary ranges are distinct; "
        "do not infer total PDF pages from retrieved excerpts."
        " Cite every factual claim with the exact document, chunk filename, chapter, and source page range "
        "(e.g., 'Chapter 3, pages 12-15'); for each claim include the specific page range(s) the answer draws from."
    )
    messages = assemble_messages(chat, system_prompt, persona, history, question, evidence,
                                 "Retrieved source excerpts:")
    sources = [{
        "document": item["document"], "chunk": item["file"].name,
        "pages": item["page_range"], "source_range": item.get("source_range"),
        "title": item["content"].splitlines()[0].lstrip("# ").strip(),
        "excerpt": item["content"][:500],
        "chapter": item.get("chapter") or item["content"].splitlines()[0].lstrip("# ").strip(),
    } for item in results]
    sources.extend(notes)
    return {"messages": messages, "sources": sources, "context_evidence": evidence,
            "context_mode": "raw-chunk-hybrid" if orientation else "raw-chunk-fallback"}