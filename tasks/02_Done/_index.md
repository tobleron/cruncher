# Index of archived tasks

One line per task **inside `archived_tasks.tar.xz`**, oldest first — the map of the archive, not of the
folder. A task that has just been completed is **not** listed here: it is a loose file in `02_Done/` until the
compression run (`../04_Recurring/00005_done_archive_compression.md`) moves it into the archive, and that run
adds its row.

**Nothing is deleted** — see `../_Tasks.md` → *Archiving `02_Done/`*. The file is `_index.md`, not `Index.md`
(task 00174): the leading underscore keeps it at the **top** of a filename-sorted listing.

The row count equals `tar -tJf archived_tasks.tar.xz | wc -l` — no member unlisted, and no row without a member.

| Filename | Description | Where it lives |
| --- | --- | --- |
| `00001_editorial-pass-english-editor.md` | Editorial formatting pass (Pass 1) with English-editor system prompt (DONE) | archived_tasks.tar.xz |
| `00002_polished-markdown-chapter-pageranges.md` | Polished per-chapter Markdown with mandatory original page-range marking (DONE) | archived_tasks.tar.xz |
| `00003_aggregate-polished-md.md` | Aggregate polished sections into `_Polished.md` (DONE) | archived_tasks.tar.xz |
| `00004_repoint-summaries-to-polished.md` | Summarize each chapter FROM polished chapters (Pass 2 input = `_Polished.md`) (DONE) | archived_tasks.tar.xz |
| `00005_emit-summary-md.md` | Emit `_Summary.md` aggregated summary artifact (DONE) | archived_tasks.tar.xz |
| `00006_cache-checksum-reuse-artifacts.md` | Cache + reuse all artifacts on identical checksum (DONE) | archived_tasks.tar.xz |
| `00007_post-summary-mode-selection.md` | Post-summary mode selection (DONE) | archived_tasks.tar.xz |
| `00008_keypoints-NN-index.md` | NN key-points index -> numbered topics -> chat on topic (DONE) | archived_tasks.tar.xz |
| `00009_concise-summary-mode.md` | Concise summary mode (DONE) | archived_tasks.tar.xz |
| `00010_deepdive-full-polished-injection.md` | Deep dive: inject entire `_Polished.md`; needle-in-haystack; page citations (DONE) | archived_tasks.tar.xz |
| `00011_exact-token-gating-deepdive.md` | Exact token gating for deep dive vs context window (DONE) | archived_tasks.tar.xz |
| `00012_chat-disabled-when-summary-too-big.md` | Chat disabled when `_Summary.md` too big for context (DONE) | archived_tasks.tar.xz |
| `00013_mode-aware-context-estimate-ui.md` | Mode-aware context estimate + UI state (DONE) | archived_tasks.tar.xz |
| `00014_keep-OCR-for-now-revisit.md` | Keep OCR for now; revise later (DONE) | archived_tasks.tar.xz |
| `00015_validate-polished-fidelity.md` | Validate polished fidelity, pagination, caching, NN, gating (DONE) | archived_tasks.tar.xz |
| `00016_e2e-harness-live-llm-medium-pdf-and-epub.md` | E2E harness live-LLM medium PDF and EPUB (DONE) | archived_tasks.tar.xz |
| `00017_e2e-pass1-editorial-fidelity-on-real-pdf-and-epub.md` | E2E Pass1 editorial fidelity on real PDF and EPUB (DONE) | archived_tasks.tar.xz |
| `00018_e2e-pass2-summaries-from-polished-chapters-live.md` | E2E Pass2 summaries from polished chapters live (DONE) | archived_tasks.tar.xz |
| `00019_e2e-checksum-cache-reuse-no-re-work-live.md` | E2E checksum cache reuse no re-work live (DONE) | archived_tasks.tar.xz |
| `00020_e2e-keypoints-nn-index-live-nn-50-default-10-100.md` | E2E keypoints NN index live NN=50 default 10-100 (DONE) | archived_tasks.tar.xz |
| `00021_e2e-concise-summary-mode-live.md` | E2E concise summary mode live (DONE) | archived_tasks.tar.xz |
| `00022_e2e-deep-dive-full-polished-injection-live---page-citations.md` | E2E deep dive full polished injection live + page citations (DONE) | archived_tasks.tar.xz |
| `00023_e2e-exact-token-gating-vs-real-n-ctx-live.md` | E2E exact token gating vs real n_ctx live (DONE) | archived_tasks.tar.xz |
| `00024_e2e-chat-disabled-when-summary-too-big-live.md` | E2E chat disabled when summary too big live (DONE) | archived_tasks.tar.xz |
| `00025_e2e-mode-selection---context-estimate-ui-contract-live.md` | E2E mode selection + context-estimate UI contract live (DONE) | archived_tasks.tar.xz |
| `00026_e2e-original-page-range-accuracy-vs-original-pdf-and-epub.md` | E2E original-page-range accuracy vs original PDF and EPUB (DONE) | archived_tasks.tar.xz |
| `00027_e2e-ocr-path-preserved-on-scanned-or-low-text-pages-live.md` | E2E OCR path preserved on scanned or low-text pages live (DONE) | archived_tasks.tar.xz |
| `00028_pass1-quality-minimal-change-no-symbolic-residue.md` | Pass-1 quality: exact original, minimum changes, NO symbolic character residue (DONE) | archived_tasks.tar.xz |
| `00029_lzma-compressed-archive-design-and-format.md` | LZMA compressed archive design and format (DONE) | archived_tasks.tar.xz |
| `00030_implement-lzma-store-and-load-helpers.md` | Implement LZMA store and load helpers (DONE) | archived_tasks.tar.xz |
| `00031_integrate-compressed-archive-reuse-into-processing-and-chat.md` | Integrate compressed-archive reuse into processing and chat (DONE) | archived_tasks.tar.xz |
| `00032_e2e-verify-compressed-archive-lifecycle.md` | E2E verify compressed archive lifecycle (DONE) | archived_tasks.tar.xz |
| `00033_archive-migration-and-rollback-for-compressed-format.md` | Archive migration and rollback for compressed format (DONE) | archived_tasks.tar.xz |
| `00034_content-level-dedupe-of-near-duplicate-books.md` | Content-level dedupe of near-duplicate books (DONE) | archived_tasks.tar.xz |
| `00035_speed-up-api-documents-archive-listing.md` | Speed up /api/documents archive listing (DONE) | archived_tasks.tar.xz |
| `00036_prune-and-clear-stale-summarize-jobs.md` | Prune and clear stale summarize jobs (DONE) | archived_tasks.tar.xz |
| `00037_fix-long-summarize-jobs-for-large-archives.md` | Fix long summarize jobs for large archives (DONE) | archived_tasks.tar.xz |
| `00038_human-readable-summarize-errors-and-job-progress.md` | Human-readable summarize errors + polished job progress/status (DONE) | archived_tasks.tar.xz |
| `00039_add-css-transitions-all-interactive-elements.md` | Add CSS Transitions to All Interactive Elements (COMPLETED) | archived_tasks.tar.xz |
| `00039_automatic-ocr-only-when-needed-for-image-only-pages.md` | Automatic OCR only for image-only pages (DONE) | archived_tasks.tar.xz |
| `00040_add-visible-focus-rings-keyboard-navigation.md` | Add Visible Focus Rings for Keyboard Navigation (COMPLETED) | archived_tasks.tar.xz |
| `00041_fix-sidebar-layout-session-list-space.md` | Fix Sidebar Layout — Session List Squeeze and Panel State (COMPLETED) | archived_tasks.tar.xz |
| `00042_add-smooth-scroll-to-bottom-new-messages.md` | Add Smooth Scroll-to-Bottom on New Messages (COMPLETED) | archived_tasks.tar.xz |
| `00043_add-scroll-to-bottom-fab-button.md` | Add Scroll-to-Bottom FAB Button for Long Conversations (COMPLETED) | archived_tasks.tar.xz |
| `00044_improve-empty-state-visual-hierarchy.md` | Improve Empty State with Visual Hierarchy (COMPLETED) | archived_tasks.tar.xz |
| `00045_add-loading-states-skeleton-screens.md` | Add Loading States and Skeleton Screens (COMPLETED) | archived_tasks.tar.xz |
| `00046_improve-chat-composer-ux.md` | Improve Chat Composer UX — Auto-resize, Placeholder, and Visual Feedback (COMPLETED) | archived_tasks.tar.xz |
| `00047_improve-message-bubble-design-sources.md` | Improve Message Bubble Design and Source Citations (COMPLETED) | archived_tasks.tar.xz |
| `00048_add-responsive-design-fixes-mobile.md` | Add Responsive Design Fixes for Mobile and Narrow Viewports (COMPLETED) | archived_tasks.tar.xz |
| `00049_add-dark-light-theme-toggle.md` | Add Dark/Light Theme Toggle (COMPLETED) | archived_tasks.tar.xz |
| `00050_add-keyboard-shortcuts-common-actions.md` | Add Keyboard Shortcuts for Common Actions (COMPLETED) | archived_tasks.tar.xz |
| `00051_improve-markdown-rendering-chat-messages.md` | Improve Markdown Rendering in Chat Messages (COMPLETED) | archived_tasks.tar.xz |
| `00052_add-session-management-rename-pin-archive.md` | Add Session Management — Rename, Pin, and Archive Sessions (COMPLETED) | archived_tasks.tar.xz |
| `00053_improve-document-library-sorting-grouping.md` | Improve Document Library — Sorting, Grouping, and Quick Actions (COMPLETED) | archived_tasks.tar.xz |
| `00054_add-drag-drop-upload-main-area.md` | Add Drag-and-Drop File Upload to Main Area (COMPLETED) | archived_tasks.tar.xz |
| `00055_cross_document_full_text_search.md` | 00055_cross_document_full_text_search (DONE) | archived_tasks.tar.xz |
| `00056_chunk_level_context_trimming.md` | 00056_chunk_level_context_trimming (DONE) | archived_tasks.tar.xz |
| `00057_precomputed_document_search_index.md` | Precomputed Per-Document Search Index (DONE) | archived_tasks.tar.xz |
| `00058_configurable_hybrid_retrieval.md` | 00058_configurable_hybrid_retrieval (DONE) | archived_tasks.tar.xz |
| `00059_richer_citations.md` | 00059_richer_citations (DONE) | archived_tasks.tar.xz |
| `00060_webserver_modularization.md` | 00060_webserver_modularization (DONE) | archived_tasks.tar.xz |
| `00061_conversation_search_and_history.md` | 00061_conversation_search_and_history (DONE) | archived_tasks.tar.xz |
| `00062_retrieval_chunk_caching.md` | 00062_retrieval_chunk_caching (DONE) | archived_tasks.tar.xz |
| `00063_inspect_sample_chunks_for_formatting.md` | 00063_inspect_sample_chunks_for_formatting (DONE) | archived_tasks.tar.xz |
| `00065_archive_checksum_correctness.md` | Make archive checksums verifiable and malformed manifests harmless (DONE) | archived_tasks.tar.xz |
| `00066_supersede_duplicate_archives.md` | Stop duplicate `_forced_*` archives from cluttering the library and skewing retrieval (DONE) | archived_tasks.tar.xz |
| `00067_fix_chunk_format_validator.md` | Make the chunk-format validator actually validate chunks (DONE) | archived_tasks.tar.xz |
| `00068_bm25_scoring_correctness.md` | Use real BM25 scoring with length normalization and corpus-wide statistics (DONE) | archived_tasks.tar.xz |
| `00069_backfill_search_indexes.md` | Backfill precomputed search indexes for all existing archives (DONE) | archived_tasks.tar.xz |
| `00070_summary_context_budget.md` | Token-budget the summary context path and make gating trustworthy (DONE) | archived_tasks.tar.xz |
| `00071_route_specific_questions_to_raw.md` | Route exact-fact, quote and page-specific questions to raw chunks (DONE) | archived_tasks.tar.xz |
| `00072_follow_up_query_resolution.md` | Resolve follow-up questions against conversation history before retrieval (DONE) | archived_tasks.tar.xz |
| `00073_relevance_floor_and_heuristics.md` | Fix relevance floor and heuristic bonuses that discard good chunks (DONE) | archived_tasks.tar.xz |
| `00074_cache_invalidation_and_bounds.md` | Make all retrieval caches invalidation-correct and bounded (DONE) | archived_tasks.tar.xz |
| `00075_semantic_search_hardening.md` | Production-harden hybrid/semantic retrieval (DONE) | archived_tasks.tar.xz |
| `00076_fix_context_estimate.md` | Fix `/api/context-estimate` empty-selection crash and slow double LLM probes (DONE) | archived_tasks.tar.xz |
| `00077_http_security_hardening.md` | Harden the local HTTP server against cross-origin and malformed requests (DONE) | archived_tasks.tar.xz |
| `00078_atomic_session_persistence.md` | Persist chat sessions atomically and bound their growth (DONE) | archived_tasks.tar.xz |
| `00079_job_clear_and_gating_safety.md` | Make clearing jobs safe and scope chat gating to the documents actually in use (DONE) | archived_tasks.tar.xz |
| `00080_stream_uploads.md` | Stream uploads to disk and bound request resources (DONE) | archived_tasks.tar.xz |
| `00081_sse_reliability.md` | Make answer streaming reliable, interruptible and observable (DONE) | archived_tasks.tar.xz |
| `00082_trimmed_excerpt_fidelity.md` | Preserve source fidelity when trimming chunk context (DONE) | archived_tasks.tar.xz |
| `00083_llm_completion_robustness.md` | Unify LLM completion handling with retries, timeouts and response validation (DONE) | archived_tasks.tar.xz |
| `00084_prompt_efficiency_contract.md` | Make prompts token-efficient and define a structured answer contract (DONE) | archived_tasks.tar.xz |
| `00085_source_previews_ui.md` | Let users inspect the evidence behind every answer (DONE) | archived_tasks.tar.xz |
| `00086_research_workflow.md` | Add copy, export, regenerate, feedback and click-through citations (DONE) | archived_tasks.tar.xz |
| `00087_onboarding_and_dialogs.md` | Give new users a first-run path and replace blocking browser dialogs (DONE) | archived_tasks.tar.xz |
| `00088_accessibility_small_screens.md` | Make the chat UI accessible and usable on small screens (DONE) | archived_tasks.tar.xz |
| `00089_bootstrap_and_setup.md` | Add a fresh-clone bootstrap path and declare the Python version (DONE) | archived_tasks.tar.xz |
| `00090_e2e_offline_fixtures.md` | Make the e2e suite deterministic offline and explicitly opt-in for live LLM (DONE) | archived_tasks.tar.xz |
| `00091_browser_tests_and_ci.md` | Add browser smoke tests, CI and test isolation (DONE) | archived_tasks.tar.xz |
| `00092_documentation_consistency.md` | Refresh stale project documentation (DONE) | archived_tasks.tar.xz |
| `00093_document_extraction_robustness.md` | Stop silently dropping DOCX tables and failing opaquely on malformed EPUB/HTML (DONE) | archived_tasks.tar.xz |
| `00094_ocr_correctness_and_performance.md` | Enable OCR before structure detection and make it fast and observable (DONE) | archived_tasks.tar.xz |
| `00095_summarization_and_editorial_robustness.md` | Make long summarization and editorial passes resumable, bounded and content-aware (DONE) | archived_tasks.tar.xz |
| `00096_compressed_archive_lifecycle.md` | Harden compressed archives for updates, corruption and reporting (DONE) | archived_tasks.tar.xz |
| `00097_chunk_quality_cleanup.md` | Split oversized chunks and repair malformed chunk metadata (DONE) | archived_tasks.tar.xz |
| `00098_code_hygiene_cli_help.md` | Remove dead code, fix CLI helpers, and add in-app help (DONE) | archived_tasks.tar.xz |
| `00099_gui-minimalism-and-button-location.md` | GUI minimalism + button-location optimization (Forest-style interface) (DONE) | archived_tasks.tar.xz |
| `00100_process_dir_parallel_pickling.md` | Fix `--process-dir` batch parallelism (PicklingError) (DONE) | archived_tasks.tar.xz |
| `00101_keypoints_history_typeerror.md` | Fix key-points mode `history=` TypeError (DONE) | archived_tasks.tar.xz |
| `00102_hybrid_mode_stub_decision.md` | Resolve the `raw-chunk-hybrid` stub: implement or drop the label (DONE) | archived_tasks.tar.xz |
| `00103_ocr_cache_cross_document_leak.md` | Stop the OCR cache leaking across documents (DONE) | archived_tasks.tar.xz |
| `00104_archive_resolution_consistency.md` | Route archive lookups through one resolver (DONE) | archived_tasks.tar.xz |
| `00105_archive_dir_creation_nameerror.md` | Fix archive-directory creation (`mkdir` returns `None`) (DONE) | archived_tasks.tar.xz |
| `00106_broken_duplicate_archive_entries.md` | Repair broken and duplicate archive entries (DONE) | archived_tasks.tar.xz |
| `00107_superseded_archive_git_decision.md` | Decide what `archive/_superseded/` means to git, and land the pending deletions (DONE) | archived_tasks.tar.xz |
| `00108_search_index_location_and_archive_docs.md` | Reconcile search-index location and the documented archive layout (DONE) | archived_tasks.tar.xz |
| `00109_ci_frontend_syntax_check.md` | Make the CI frontend check real (DONE) | archived_tasks.tar.xz |
| `00110_webserver_sse_and_persistence_reliability.md` | Fix SSE teardown and session-persistence races (DONE (2026-12-11)) | archived_tasks.tar.xz |
| `00114_task_system_hygiene.md` | Close out task-system hygiene (DONE (2026-12-11)) | archived_tasks.tar.xz |
| `00118_declutter_webpage_ui.md` | Declutter the web page UI (DONE) | archived_tasks.tar.xz |
| `00120_ui_frontend_svelte_switch.md` | 0120 — Switch ui/ frontend from Vue 3 to Svelte (DONE (2026-12-11)) | archived_tasks.tar.xz |
| `00121_compact_prompt_composer.md` | 0121 — Compact the prompt composer (DONE (2026-12-11)) | archived_tasks.tar.xz |
| `00122_top_menu_bar.md` | 0122 — Top menu bar (row 1) carrying the legacy-UI features (DONE (2026-12-11)) | archived_tasks.tar.xz |
| `00123_chat_tabs.md` | 0123 — Tabs: every new chat opens a tab (row 2) (DONE (2026-12-11)) | archived_tasks.tar.xz |
| `00124_agents_md_architecture_note.md` | 0124 — Agents.md: architecture-awareness / modularization note (DONE (2026-12-11)) | archived_tasks.tar.xz |
| `00125_thought_bubbles_sidebar.md` | 0125 — Thought bubbles in the right sidebar (with LLM-generated titles) (DONE (2026-12-11)) | archived_tasks.tar.xz |
| `00126_sidebar_footer_model_stats.md` | 0126 — Model name + generation stats at the sidebar bottom (DONE (2026-12-11)) | archived_tasks.tar.xz |
| `00127_thoughts_sidebar_output_chat.md` | 0127 — Split: thoughts in sidebar, final output in chat (DONE (2026-12-11)) | archived_tasks.tar.xz |
| `00128_slash_commands.md` | 0128 — `/` commands in the prompt: rewind and fork (DONE (2026-12-11)) | archived_tasks.tar.xz |
| `00129_user_prompt_hover_actions.md` | 0129 — Hover actions on sent prompts: copy / edit / delete (DONE (2026-12-11)) | archived_tasks.tar.xz |
| `00130_jobs_progress_block.md` | 0130 — Jobs block in the sidebar: processing progress bars (DONE) | archived_tasks.tar.xz |
| `00131_composer_mode_conciseness_dropdowns.md` | 0131 — Composer mode + conciseness dropdowns → system prompt (DONE) | archived_tasks.tar.xz |
| `00132_thought_stack_bottom_up.md` | 0132 — Thought bubbles stack bottom-up with a smooth animation (DONE) | archived_tasks.tar.xz |
| `00133_queue_messages_while_busy.md` | 0133 — Queue a prompt sent while another reply is streaming (DONE) | archived_tasks.tar.xz |
| `00134_prompt_actions_placement.md` | 0134 — Prompt-bubble action buttons: place them under the bubble, keep them visible (DONE) | archived_tasks.tar.xz |
| `00135_jobs_block_standalone_panel.md` | 0135 — Jobs block as a stand-alone panel above the sidebar (DONE) | archived_tasks.tar.xz |
| `00136_copy_on_model_response.md` | 0136 — Copy action on the model's response (DONE) | archived_tasks.tar.xz |
| `00137_chat_scroll_sticks_to_bottom.md` | 0137 — Chat window must let the reader scroll up while a reply streams (DONE) | archived_tasks.tar.xz |
| `00138_tabs_responsive_while_streaming.md` | 0138 — Tabs stay responsive while a chat is processing (DONE) | archived_tasks.tar.xz |
| `00139_async_concurrency_audit.md` | 0139 — Audit every request: what must run concurrently, what may block (DONE) | archived_tasks.tar.xz |
| `00140_tab_archive_overflow.md` | 0140 — Tab bar overflow: an archive dropdown that recycles the oldest tab (DONE) | archived_tasks.tar.xz |
| `00141_topic_naming.md` | 0141 — Tabs are "Topic #N" until the third turn earns a real title (DONE) | archived_tasks.tar.xz |
| `00142_gear_settings_form_theme_dropdown.md` | 0142 — Gear icon for a settings form, icon + dropdown for the theme picker (DONE) | archived_tasks.tar.xz |
| `00143_composer_pickers_inline_no_labels.md` | 0143 — Mode and length pickers sit side by side, tool-tips instead of labels (DONE) | archived_tasks.tar.xz |
| `00144_thought_placeholder_title.md` | 0144 — The "Thinking…" bubble title is a placeholder that lands late (DONE) | archived_tasks.tar.xz |
| `00145_recurring_tasks_folder.md` | Recurring task folder (`tasks/04_Recurring/`) (DONE) | archived_tasks.tar.xz |
| `00146_task_prefix_five_digits.md` | 00146 — Widen the task prefix to five digits (DONE) | archived_tasks.tar.xz |
| `00147_theme_darkness_slider.md` | 00147 — Darkness slider in the theme dialog (DONE) | archived_tasks.tar.xz |
| `00148_topic_label_without_hash.md` | 00148 — Generic tab label without the hash (DONE) | archived_tasks.tar.xz |
| `00149_paperclip_upload_in_composer.md` | 00149 — Paper-clip upload in the composer, Add Book menu removed (DONE) | archived_tasks.tar.xz |
| `00150_file_menu_export_chat.md` | File menu: export the chat to PDF or Markdown (DONE) | archived_tasks.tar.xz |
| `00151_tab_strip_blends_with_chat.md` | The tab strip blends with the chat window, squarish-rounded tabs (DONE) | archived_tasks.tar.xz |
| `00152_theme_panel_square_layout.md` | Theme panel: square shape, centred line, swatches at the bottom (DONE) | archived_tasks.tar.xz |
| `00153_blinking_bulb_idle_state.md` | Slowly blinking bulb instead of the idle reasoning placeholder (DONE) | archived_tasks.tar.xz |
| `00154_composer_controls_form_box.md` | The two composer pickers move into their own form box (DONE) | archived_tasks.tar.xz |
| `00155_browser_shaped_tab_corners.md` | Browser-shaped tab corners, on the chat window's colour (DONE) | archived_tasks.tar.xz |
| `00156_stay_sharp_hero.md` | The empty chat reads "Stay sharp.", smaller, with no slogan (DONE) | archived_tasks.tar.xz |
| `00157_file_menu_rounded_corner.md` | A rounded bottom-right corner on the File menu (DONE) | archived_tasks.tar.xz |
| `00158_file_menu_plain_entries.md` | File menu: a plain program menu, not buttons (DONE) | archived_tasks.tar.xz |
| `00159_mode_switch_bleed.md` | Mode switching: the previous mode's instruction must not reach the model (DONE) | archived_tasks.tar.xz |
| `00160_pick_box_outside_composer.md` | The pick box sits outside the composer, beside it (DONE) | archived_tasks.tar.xz |
| `00161_theme_dialog_compact.md` | The theme dialog, much more compact, without the intro sentence (DONE) | archived_tasks.tar.xz |
| `00162_settings_dialog_compact.md` | The Settings dialog, much more compact, without the explanatory lines (DONE) | archived_tasks.tar.xz |
| `00163_answer_modes_simplify_casual_visual.md` | New answer modes: Simplify, Simplify harder, Casual, Visual ASCII, Visual HTML (DONE) | archived_tasks.tar.xz |
| `00164_menubar_icons_and_mode_dialog.md` | Menubar icons, and the mode pair in a processor-icon dialog (DONE) | archived_tasks.tar.xz |
| `00165_checkmark_column.md` | The checkmark column beside the chat (DONE) | archived_tasks.tar.xz |
| `00165_session_resume.md` | Session resume: the handoff items that have no file of their own (DONE) | archived_tasks.tar.xz |
| `00166_square_chat_and_study_notes.md` | The square chat window and two right side bars (Study Notes) (DONE) | archived_tasks.tar.xz |
| `00167_icon_dialogs_centred.md` | The menubar icons open centred dialogs (DONE) | archived_tasks.tar.xz |
| `00168_vector_pair_figures.md` | Monochrome vector figures for the mode pairs, and the pairs that make no sense (DONE) | archived_tasks.tar.xz |
| `00169_tabs_join_the_window_body.md` | Rounded tabs connect to the chat window body (DONE) | archived_tasks.tar.xz |
| `00170_menubar_off_the_top_edge.md` | The menu bar leaves the top edge and takes rounded top corners (DONE) | archived_tasks.tar.xz |
| `00171_thoughts_placeholder_dimmed.md` | The Study Notes placeholder reads "Thoughts on topic…" and is dimmed (DONE) | archived_tasks.tar.xz |
| `00172_ui_mode_dialog.md` | A UI options icon and dialog with four layout modes (DONE) | archived_tasks.tar.xz |
| `00173_icon_pack_for_the_figures.md` | An installed open-source icon pack replaces the hand-drawn figures (DONE) | archived_tasks.tar.xz |
| `00174_done_index_renamed.md` | The completed-task index is `_index.md`, so it sorts to the top (DONE) | archived_tasks.tar.xz |
| `00175_highlight_text_reads_black.md` | Text inside a highlighted block reads black on black (DONE) | archived_tasks.tar.xz |
| `00176_block_tools_stacked.md` | The block tools stack vertically and say "Copy" and "Note it" (DONE) | archived_tasks.tar.xz |
| `00177_index_maps_the_archive.md` | The index maps the archive, not the folder (DONE) | archived_tasks.tar.xz |
| `00178_library_dialog_books_clickable.md` | The Library dialog: the books load, and the card is shorter (DONE) | archived_tasks.tar.xz |
| `00179_file_becomes_an_export_icon.md` | File becomes an export icon at the right end, and the tabs bleed into the bar (DONE) | archived_tasks.tar.xz |
| `00180_tabs_lose_the_accent_border.md` | The tabs lose the yellow border and blend into the window (DONE) | archived_tasks.tar.xz |
| `00181_settings_dialog_save_cancel.md` | The settings dialog: Save + Cancel, and detection runs on open (DONE) | archived_tasks.tar.xz |
| `00182_more_dark_palettes.md` | More dark palettes, downloaded and tried here (DONE) | archived_tasks.tar.xz |
| `00183_note_opens_its_block.md` | Clicking a note opens the block it is attached to (DONE) | archived_tasks.tar.xz |
| `00184_one_icon_per_pair.md` | One icon per mode × length pair, not two (DONE) | archived_tasks.tar.xz |
| `00185_scrollbar_clear_of_the_block_tools.md` | The scroll slider sits clear of the block tools (DONE) | archived_tasks.tar.xz |
| `00186_page_break_is_pipeline_text.md` | The `PAGE BREAK` marker is pipeline text, not chat text (DONE) | archived_tasks.tar.xz |
| `00187_bulb_centred_larger_fades.md` | The idle bulb: centred in the right bar, larger, dimmed, and it fades (DONE) | archived_tasks.tar.xz |
| `00188_tab_feet_curl_into_the_window.md` | The selected tab's feet curl back into the window, and the seam carries no hairline (DONE) | archived_tasks.tar.xz |
| `00189_attached_note_wears_a_paperclip.md` | An attached note wears a paper clip, top right (DONE) | archived_tasks.tar.xz |
| `00190_paperclip_tick_sounds.md` | Paper-clip tick sounds for attaching a note, numbered and archived (DONE) | archived_tasks.tar.xz |
| `00191_revisit_and_review_the_pipeline.md` | Revisit the pipeline and review it end to end (DONE) | archived_tasks.tar.xz |
| `00192_jobs_bar_on_any_processing_work.md` | The jobs bar opens on any processing work, and says what is happening (DONE) | archived_tasks.tar.xz |
| `00193_loading_a_book_opens_a_titled_chat.md` | Loading an archived book opens a chat titled with the book, asking what to ask (DONE) | archived_tasks.tar.xz |
| `00194_thought_titles_never_crop.md` | The thought label is ultra concise, and the row grows instead of cropping it (DONE) | archived_tasks.tar.xz |
| `00195_stats_maths_match_strata.md` | The token-rate maths matches Strata's, and the stats read at the compact bar width (DONE) | archived_tasks.tar.xz |
| `00196_study_notes_are_global.md` | The Study Notes bar is one bar, not one per tab (DONE) | archived_tasks.tar.xz |
| `00197_attached_source_reads_as_a_link.md` | The attached source reads as a link in the theme's own colour (DONE) | archived_tasks.tar.xz |
| `00198_fused_pair_glyph_or_not.md` | Does "one icon per combination" mean one glyph per *pair*, or one glyph per *mode*? (DONE) | archived_tasks.tar.xz |
| `00199_a_deleted_response_takes_its_bubbles.md` | A deleted response takes its thought bubbles with it (DONE) | archived_tasks.tar.xz |
| `00200_bulb_bigger_dimmer_slower.md` | The idle bulb: bigger, dimmer, and a slower blink (DONE) | archived_tasks.tar.xz |
| `00201_the_desk_line_stops_at_the_selected_tab.md` | The desk line stops at the selected tab, so the tab has no border under it (DONE) | archived_tasks.tar.xz |
| `00202_scroll_to_the_anchor_is_slow.md` | The jump to an attached note's source scrolls slowly (DONE) | archived_tasks.tar.xz |
| `00203_the_provider_is_editable_and_litellm_is_named.md` | The provider's settings are editable, a probe icon retrieves the models, and LiteLLM is named as the gateway (DONE) | archived_tasks.tar.xz |
| `00204_the_scroll_slider_moves_to_the_wall.md` | The chat window's scroll slider moves away from the content, toward the wall (DONE) | archived_tasks.tar.xz |
| `00111_shell_helper_script_bugs.md` | Fix the shell helper scripts (DONE) | archived_tasks.tar.xz |
| `00112_dependency_hygiene.md` | Clean up requirements and dependency wiring (DONE) | archived_tasks.tar.xz |
| `00113_dead_code_and_duplication_sweep.md` | Sweep dead code, duplication, and exception swallowing (DONE) | archived_tasks.tar.xz |
| `00114_prune_superseded_cli.md` | Give `archive/_superseded/` a prune path in the CLI (DONE) | archived_tasks.tar.xz |
| `00115_page_modularity_split.md` | Split the page template into modules (CANCELLED — moot: the Python web app retired (task 00234); the Svelte ui/ replaced the page this task targets) | archived_tasks.tar.xz |
| `00116_frontend_history_and_context_estimate.md` | Decouple chat history from the DOM and fix the context estimate (CANCELLED — moot: the Python web app retired (task 00234); the Svelte ui/ replaced the page this task targets) | archived_tasks.tar.xz |
| `00205_a_compressed_entry_cannot_be_verified_from_inside_it.md` | A compressed entry cannot be verified with `sha256sum -c cksum` (DONE) | archived_tasks.tar.xz |
| `00206_epub_entries_carry_no_page_ranges.md` | EPUB entries map to no source pages at all (DONE) | archived_tasks.tar.xz |
| `00207_the_chunk_size_and_overlap_contract_is_unenforced.md` | The ~2000-char chunk size and the overlap are documented but never applied (DONE) | archived_tasks.tar.xz |
| `00208_documents_folder_is_never_written.md` | `documents/` is documented as working copies and is empty (DONE) | archived_tasks.tar.xz |
| `00209_the_library_predates_the_drop_cap_restore_and_ocr_recording.md` | Archived chunks predate the drop-cap restore and the OCR record (DONE) | archived_tasks.tar.xz |
| `00210_chunk_format_does_not_know_about_ui_legacy.md` | `chunk_format.py` scans `archive/_ui_legacy/` and reports a false issue (DONE) | archived_tasks.tar.xz |
| `00211_readme_line_citations_have_moved.md` | Two `README.md` line citations point at code that has moved (DONE) | archived_tasks.tar.xz |
| `00212_split_the_archive_concern_out_of_crunch.py.md` | Split the archive concern out of `crunch.py` (DONE) | archived_tasks.tar.xz |
| `00213_css_brace_balance_check.md` | A CSS brace-balance check for the frontend styles (DONE) | archived_tasks.tar.xz |
| `00214_repo_orientation_files_are_missing.md` | `GLOSSARY.md`, `docs/adr/` and a `scripts/` package marker are recorded but absent (DONE) | archived_tasks.tar.xz |
| `00215_42_of_45_entries_have_no_summaries.md` | 42 of 45 archived entries have no summaries at all (DONE) | archived_tasks.tar.xz |
| `00217_the_summariser_times_out_and_still_publishes.md` | `--summarize` timed out on every section and still published the summaries (DONE) | archived_tasks.tar.xz |
| `00218_retrieval_hands_the_model_a_heading_and_nothing_else.md` | Retrieval trims a chunk down to its heading and source line (DONE) | archived_tasks.tar.xz |
| `00219_the_cruncher_wordmark_and_the_app_name.md` | The CRUNCHER wordmark at the top of both right bars, and the app's name (DONE — 2026-12-13) | archived_tasks.tar.xz |
| `00220_wordmark_once_and_menu_icons_below_it.md` | The wordmark lives only in the Jobs bar; the menu icons move below it (magnifier stays) (DONE — landed with `00219`'s centring, the release beside the mark, the portalled dialogs) | archived_tasks.tar.xz |
| `00221_github_push_slim_snapshot.md` | Push a slim snapshot of CRUNCHER to GitHub (tobleron/cruncher) (DONE) | archived_tasks.tar.xz |
| `00222_github_readme_and_wordmark.md` | A neat GitHub front page: README from Objectives.md + the CRUNCHER wordmark (DONE) | archived_tasks.tar.xz |
| `00223_ui_preferences_condensed_to_global_guidelines.md` | UI_Preferences.md condensed to global guidelines (DONE — filed and landed in the same turn, because the reader asked for it directly) | archived_tasks.tar.xz |
| `00224_paperclip_bigger_and_bleeding_outward.md` | The paper-clip is too small, and it should hang over the card's edge (DONE) | archived_tasks.tar.xz |
| `00225_generation_stops_before_the_end.md` | A generation stops early, and the app is the likely cause (DONE — landed 2026-12-13; the app is not the cause, and the two defects the search did find are fixed and measured) | archived_tasks.tar.xz |
| `00226_modes_and_lengths_are_one_decision.md` | The two dropdowns mix two axes — revise them and say what to do (DONE — 2026-12-13) | archived_tasks.tar.xz |
| `00228_visual_elaboration_moves_to_mode.md` | Visual elaboration becomes one mode, not two lengths (TO_DO) | archived_tasks.tar.xz |
| `00229_menu_bar_square_feet_and_borderless_idle_tabs.md` | The menu bar loses its bottom corners and its bottom line; idle tabs lose their outline (DONE) | archived_tasks.tar.xz |
| `00230_crate_and_binary_still_named_llama_chat_rs.md` | The crate and its binary are still named `llama-chat-rs` (DONE) | archived_tasks.tar.xz |
| `00232_ui_dead_code_unused_exports_and_unread_assets.md` | The UI's dead code, surplus exports and unread assets (TO_DO) | archived_tasks.tar.xz |
| `00233_ui_module_splits.md` | Split the UI files that carry more than one concern (DONE) | archived_tasks.tar.xz |
