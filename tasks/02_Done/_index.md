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
| `00234_two_web_apps_which_one_is_the_product.md` | Two web apps ship in the repo — decide which one is the product (DONE) | archived_tasks.tar.xz |
| `00235_ci_covers_neither_the_rust_suite_nor_the_svelte_build.md` | CI checks the Python side and the legacy page — never the live UI (DONE) | archived_tasks.tar.xz |
| `00236_release_tagging_and_worktree_branches.md` | A tagging policy for a round, and the leftover agent branches claimed (DONE) | archived_tasks.tar.xz |
| `00237_per_chunk_trim_does_not_reach_the_fallback_path.md` | The per-chunk retrieval bound does not reach the fallback path (DONE) | archived_tasks.tar.xz |
| `00238_raw_evidence_budget_excludes_metadata.md` | The raw evidence budget does not count the metadata blocks it appends (DONE) | archived_tasks.tar.xz |
| `00243_one_agent_at_a_time_on_one_local_model.md` | One sub-agent at a time: the machine serves one local model (DONE) | archived_tasks.tar.xz |
| `00244_rust_migration.md` | Rust migration: port everything to Rust, PDF extraction stays Python (DONE) | archived_tasks.tar.xz |
| `00244_subagent_concurrency_cap_of_two.md` | Two sub-agents at a time on the local model, not one (DONE) | archived_tasks.tar.xz |
| `00245_the_library_cannot_ask_for_a_summary_of_a_book_it_holds.md` | The library cannot ask for a summary of a book it already holds (DONE) | archived_tasks.tar.xz |
| `00246_the_pipeline_carries_its_own_pdf_structure_pass.md` | The pipeline carries its own PDF-structure pass, and a second TOC parser beside it (DONE) | archived_tasks.tar.xz |
| `00247_chat_carries_the_retrieval_mathematics_beside_the_chat.md` | Chat carries the retrieval mathematics beside the chat (DONE) | archived_tasks.tar.xz |
| `00248_archive_store_carries_integrity_compression_and_supersession.md` | The archive module carries integrity, compression and the superseded store (DONE) | archived_tasks.tar.xz |
| `00249_the_pdf_engine_moves_to_rust_with_the_python_parity_job.md` | The PDF engine moves to Rust, the Python engine stays as the parity reference (DONE — landed 2026-12-15; the engine is the default, the service is the reference it falls back to, and every difference the two legs show is recorded below) | archived_tasks.tar.xz |
| `00250_the_app_probes_the_model_it_is_given.md` | The app probes the model it is given before trusting it (DONE) | archived_tasks.tar.xz |
| `00251_organizational-structure-audit.md` | Task Plan: Organizational Structure Audit, and the Recommendations That Come Out of It (DONE — the scan, the six findings and all four fixes landed 2026-12-14/15) | archived_tasks.tar.xz |
| `00252_a_stress_library_from_the_external_drive.md` | Task Plan: A Stress Library, One Book Per Failure Mode (DONE — eleven books brought over from the external drive and measured, 2026-12-14/15) | archived_tasks.tar.xz |
| `00253_a_scripted_pipeline_over_a_hard_book.md` | A Scripted Pipeline, Run End to End Over a Hard Book (DONE — 2026-12-15; four books run end to end, every artefact on disk, the seven missing stages named) | archived_tasks.tar.xz |
| `00255_vision_and_ocr_the_model_is_decided_on_measurement.md` | Vision and OCR: Which Model Reads a Bad Page (DONE — 2026-12-15; four pages measured against a hand transcription, and the combination decided) | archived_tasks.tar.xz |
| `00261_how_long_will_this_book_take.md` | How Long Will This Book Take — Calculated Before It Starts (DONE) | archived_tasks.tar.xz |
| `00264_the_pipeline_routes_which_model_reads_a_page.md` | The Pipeline Routes Which Model Reads a Page (DONE) | archived_tasks.tar.xz |
| `00274_the_pipeline_runs_in_model_phases.md` | The Pipeline Runs in Model Phases, One Resident Model at a Time (DONE — 2026-12-15, all five steps landed; step 5 is measured on one book end to end and the stress) | archived_tasks.tar.xz |
| `00276_chunk_ranges_are_the_documents_own.md` | A Chapter's Range Starts and Ends Where the Chapter Does (DONE) | archived_tasks.tar.xz |
| `00277_the_toc_leg_reads_a_clumsy_ebook.md` | The TOC Leg Reads a Clumsy Ebook (DONE) | archived_tasks.tar.xz |
| `00278_the_fallback_leg_groups_on_context.md` | The Fallback Leg Groups on Meaningful Context, and Titles What It Groups (DONE) | archived_tasks.tar.xz |
| `00280_a_confidence_level_per_complex_page.md` | A Confidence Level, Calculated for Every Complex Page (DONE — 2026-12-15, all five steps measured; step 4's per-page half is filed as `00302`) | archived_tasks.tar.xz |
| `00281_measure_against_the_hardware_floor.md` | Measure Against the Hardware Floor — 16 GB RAM, 6 GB VRAM (DONE — 2026-12-15, all four steps measured and the verification delivered: `crates/phases/src/floor.rs`) | archived_tasks.tar.xz |
| `00282_the_python_service_leaves_the_production_pipeline.md` | The Python Service Leaves the Production Pipeline (DONE) | archived_tasks.tar.xz |
| `00283_the_markdown_is_checked_before_it_is_published.md` | The Markdown Is Checked Before It Is Published (DONE) | archived_tasks.tar.xz |
| `00284_ocr_in_rust_instead_of_the_tesseract_binary.md` | OCR in Rust, Instead of the Tesseract Binary (DONE — 2026-12-15, all five steps landed. The reading engine is `oar-ocr` in process and the C++) | archived_tasks.tar.xz |
| `00285_language_and_spelling_across_the_document.md` | The Language Is the Document's, and the English Is Checked (DONE — 2026-12-15, all four steps measured. Steps 1–2 are script counts over the two corpora; step 3 is the same work in two files of `input/` and where its Arabic actually sits; step 4 is the report the copy-edit makes and the one edit it names. The run beside `00284`, whose file set is `crates/ocr` and this one is `chunks/.md` and `crates/editorial` (`docs/plan-2026-12-15.md` §3 names it as one of the four no other task blocks)) | archived_tasks.tar.xz |
| `00286_the_figure_legs_are_a_tested_choice.md` | The Figure Legs Are a Tested Choice, Not an Assumption (DONE — 2026-12-15, steps 1–4 landed on measurement; step 5 is the build, in `00287`, `00288`, `00289` and `00290`) | archived_tasks.tar.xz |
| `00287_figures_travel_with_the_text.md` | The Figures Travel With the Text (DONE — 2026-12-15, all six steps landed and verified end to end over a real book) | archived_tasks.tar.xz |
| `00288_figures_stay_where_the_original_put_them.md` | Figures Stay Where the Original Put Them (DONE — 2026-12-16, measured over five books and recorded below; the precondition was met when) | archived_tasks.tar.xz |
| `00288_meaningful_chunks_titled_and_page_numbered.md` | Meaningful Chunks, Titled, and Page-Numbered (DONE) | archived_tasks.tar.xz |
| `00289_vector_graphics_redrawn_from_the_page.md` | The Figure Is Redrawn as Vector Graphics (DONE — 2026-12-19. The run over the carried book measured 91 pictures over 4 chapters, split) | archived_tasks.tar.xz |
| `00290_vision_verifies_every_complex_page.md` | Vision Reads Back Every Complexly Processed Page (DONE — 2026-12-19, aggregated; the work continues in `00366`. 2026-12-19. Steps 1-4 landed and the read-back is measured on the carried book: 22 pages) | archived_tasks.tar.xz |
| `00292_open_the_original_at_the_cited_page.md` | The Reader Can Open the Original At the Cited Page (DONE — 2026-12-19, aggregated; the work continues in `00368`. IN_PROGRESS — 2026-12-19,) | archived_tasks.tar.xz |
| `00293_the_book_is_assembled.md` | The Book Is Assembled, Not Accumulated (DONE — 2026-12-24, the summary edition has its command: `--assemble-entry NAME` writes) | archived_tasks.tar.xz |
| `00294_fifty_to_one_hundred_keypoint_topics.md` | Fifty to One Hundred Keypoint Topics (DONE — 2026-12-19. The carried book, 365 pages over 31 chapters, yields 70 subjects in 9 requests) | archived_tasks.tar.xz |
| `00295_the_publisher_epub_and_pdf_from_the_canonical_asciidoc.md` | The Publisher — EPUB and PDF From the Canonical AsciiDoc (DONE — 2026-12-19, aggregated; the work continues in `00368`. IN_PROGRESS — 2026-12-19,) | archived_tasks.tar.xz |
| `00297_the_jobs_panel_runs_short_books_beside_long_ones.md` | The Jobs Panel Runs the Short Books Beside the Long Ones (DONE) | archived_tasks.tar.xz |
| `00298_the_reader_reviews_the_troubling_areas.md` | The Reader Reviews the Troubling Areas, and the Model Fixes Them (DONE — 2026-12-19, aggregated; the work continues in `00368`. TO_DO) | archived_tasks.tar.xz |
| `00299_the_math_renderer_in_the_ui.md` | The Math Renderer in the UI (DONE) | archived_tasks.tar.xz |
| `00301_one_walk_one_pricer.md` | One Walk, One Pricer — the Estimate and the Schedule Are One Module (DONE) | archived_tasks.tar.xz |
| `00302_a_per_page_confidence_line_in_the_entry.md` | A Per-Page Confidence Line, in the Archive Entry (DONE — 2026-12-19. All five steps land: the ADR is written (`docs/adr/per-page-confidence.md`), the) | archived_tasks.tar.xz |
| `00303_the_polished_book_is_inspected_visually.md` | The Polished Book Is Inspected Visually, and the Cycle Runs Until It Is Right (DONE — 2026-12-19, aggregated; the work continues in `00366`.) | archived_tasks.tar.xz |
| `00305_the_book_is_published_in_two_forms.md` | The Book Is Published in Two Forms — the Stored AsciiDoc to Print, the Derived Markdown to Chat (DONE — 2026-12-19, aggregated; the work continues in `00368`. TO_DO) | archived_tasks.tar.xz |
| `00307_a_fast_scan_states_what_the_book_is_about.md` | A Fast Scan States What the Book Is About (DONE — 2026-12-19, aggregated; the work continues in `00369`. TO_DO) | archived_tasks.tar.xz |
| `00308_detect_the_data_forms_in_the_chunk.md` | Detect the data forms in the chunk (DONE — 2026-12-19, aggregated; the work continues in `00367`. TO_DO) | archived_tasks.tar.xz |
| `00311_the_chunk_carries_a_title_and_not_a_page_range.md` | The chunk carries a title, and not a page range (DONE — 2026-12-19. All eight steps landed and the verification was measured over the run: 584 tests) | archived_tasks.tar.xz |
| `00312_the_chunk_is_formatted_as_prose.md` | The chunk is formatted as prose, and the front matter is one chunk (DONE) | archived_tasks.tar.xz |
| `00313_the_dictionary_is_available_in_the_chat_window.md` | The dictionary is available in the chat window (DONE — 2026-12-19. All five steps landed, and the two items this file held open at landing are now) | archived_tasks.tar.xz |
| `00314_the_grouping_does_not_swallow_a_whole_book.md` | The Grouping Does Not Swallow a Whole Book (DONE — 2026-12-19, aggregated; the work continues in `00367`. IN_PROGRESS — 2026-12-19,) | archived_tasks.tar.xz |
| `00315_the_seam_rejoins_and_the_marker_lines_go.md` | The Seam Rejoins the Word and the Marker Lines Go (DONE — 2026-12-16, opened. The wedge is measured at the seam: page 9's text ends at its) | archived_tasks.tar.xz |
| `00316_speed_reading_runs_a_paragraph_at_a_time.md` | Speed Reading Runs One Paragraph At a Time (DONE — 2026-12-19, aggregated; the work continues in `00368`. TO_DO — 2026-12-16,) | archived_tasks.tar.xz |
| `00318_the_part_opener_is_promoted_on_the_contents_page.md` | The Part Opener Is Promoted on the Contents Page (DONE — 2026-12-19, aggregated; the work continues in `00367`. PENDING — 2026-12-16,) | archived_tasks.tar.xz |
| `00319_a_column_is_not_a_split_word.md` | A Column Is Not a Split Word (DONE — 2026-12-19, aggregated; the work continues in `00367`. IN_PROGRESS — relabelled) | archived_tasks.tar.xz |
| `00320_a_fused_word_has_two_roots.md` | The Fused Word Has Two Roots, and Only One of Them Is the Text Layer (DONE — 2026-12-19, aggregated; the work continues in `00367`. IN_PROGRESS — relabelled) | archived_tasks.tar.xz |
| `00321_the_page_head_is_the_leading_run_of_display_lines.md` | The Page's Head Is the Leading Run of Display Lines (DONE — 2026-12-19, aggregated; the work continues in `00367`. IN_PROGRESS — 2026-12-16,) | archived_tasks.tar.xz |
| `00322_the_page_is_read_by_the_layout_model.md` | The Page Is Read By the Layout Model (DONE — 2026-12-16, opened from the reader's element-detection question and the two) | archived_tasks.tar.xz |
| `00323_the_paragraph_marks_come_from_the_reading_the_chunk_reads.md` | The Paragraph Marks Come From the Reading the Chunk Reads (DONE — 2026-12-19, aggregated; the work continues in `00367`. PENDING — 2026-12-17,) | archived_tasks.tar.xz |
| `00324_the_wrapped_sub_title_is_a_pair_of_lines.md` | The Wrapped Sub-Title Is a Pair of Lines, and No Leg Produces It (DONE — 2026-12-19, aggregated; the work continues in `00367`. PENDING — 2026-12-17,) | archived_tasks.tar.xz |
| `00325_the_polished_chapter_loses_its_page_range.md` | The Polished Chapter Loses Its Page Range, and Every One of Them Does (DONE — 2026-12-24, the gate measured on a fresh run over a real entry. Three of the four items are met. The fourth — the physical range on every chapter — lands on 1 of 8, and the gap is the map's own coverage, named below rather than closed here.) | archived_tasks.tar.xz |
| `00326_the_chunks_are_triaged_and_perfected_before_a_second_editorial_pass.md` | The Chunks Are Triaged And Perfected Before A Second Editorial Pass (DONE — 2026-12-26. Rounds 0–9 landed. The triage runs over the entry's 608 files, the instrument was) | archived_tasks.tar.xz |
| `00327_the_layout_model_is_an_input_to_neither_routing_rule.md` | The Layout Model Is An Input To Neither Routing Rule (DONE — 2026-12-19, aggregated; the work continues in `00366`.) | archived_tasks.tar.xz |
| `00328_the_footnote_markers_never_reach_the_chunk.md` | The footnote markers never reach the chunk (DONE — 2026-12-19, aggregated; the work continues in `00367`. TO_DO) | archived_tasks.tar.xz |
| `00329_a_list_of_entries_is_not_one_paragraph.md` | A list of entries is not one paragraph (DONE — 2026-12-19, aggregated; the work continues in `00367`. TO_DO) | archived_tasks.tar.xz |
| `00330_the_bullet_pages_are_measured_against_yolo26.md` | The bullet pages are measured against yolo26 (DONE — 2026-12-19, aggregated; the work continues in `00366`.) | archived_tasks.tar.xz |
| `00331_the_visual_sweep_records_every_defect_with_a_checkbox.md` | The Visual Sweep Records Every Defect, and Each Is Checked Off (DONE — 2026-12-19, aggregated; the work continues in `00366`. 2026-12-19, mid-way. 12 boxes closed and 259 open over the 363 chunks;) | archived_tasks.tar.xz |
| `00332_opencode_takes_the_lanes_that_do_not_collide_with_the_sweep.md` | Opencode Takes the Lanes That Do Not Collide With the Sweep (DONE — 2026-12-19, aggregated; the work continues in `00370`. TO_DO) | archived_tasks.tar.xz |
| `00333_a_raised_glyph_is_an_exponent_and_not_a_digit.md` | A raised glyph is an exponent, not a digit (DONE — 2026-12-19, aggregated; the work continues in `00366`.) | archived_tasks.tar.xz |
| `00335_the_vision_model_describes_a_photo_into_the_edition.md` | The vision model describes a photo, and the description travels as metadata (DONE — 2026-12-19, aggregated; the work continues in `00366`.) | archived_tasks.tar.xz |
| `00336_the_canonical_edition_is_asciidoc_and_the_markdown_is_derived.md` | The canonical edition is AsciiDoc, and the markdown is derived from it (DONE — 2026-12-26, closed on the reader's own queue; the completion note is at the end of this file.) | archived_tasks.tar.xz |
| `00337_a_scanned_page_is_conditioned_before_it_is_read.md` | A scanned page is conditioned before it is read (DONE — 2026-12-19, aggregated; the work continues in `00366`.) | archived_tasks.tar.xz |
| `00338_an_epub_is_read_as_the_book_already_tags_it.md` | An EPUB is read as the book already tags it (DONE — 2026-12-19, aggregated; the work continues in `00369`. TO_DO) | archived_tasks.tar.xz |
| `00339_each_chapter_is_one_file_and_the_markdown_carries_the_topics.md` | Each chapter is one file and the markdown carries the topics (DONE — 2026-12-19, all five steps landed and measured, and the five-step cycle exits 0 on the carried) | archived_tasks.tar.xz |
| `00340_a_mindmap_looks_up_the_whole_book_by_relationship.md` | A mindmap looks up the whole book by relationship (CANCELLED — 2026-12-19, adopted by) | archived_tasks.tar.xz |
| `00341_the_book_is_one_adoc_and_one_markdown_for_the_model.md` | The Book Is One AsciiDoc File and One Markdown File for the Model (DONE — 2026-12-19, steps 1–4 landed and measured; both books are written and on the) | archived_tasks.tar.xz |
| `00343_the_concept_topic_graph_is_built_once_and_traversed_at_query_time.md` | The Concept–Topic Graph Is Built Once and Traversed at Query Time (DONE — 2026-12-19, aggregated; the work continues in `00363`. 2026-12-19, filed by the reader in place of the retrieval question it supersedes.) | archived_tasks.tar.xz |
| `00346_the_complementary_material_is_stored_as_evidence_beside_the_prose.md` | The Complementary Material Is Stored as Evidence Beside the Prose (DONE — 2026-12-19, aggregated; the work continues in `00362`. 2026-12-19, filed from the reader's answer on what "90 % comprehension" is measured against.) | archived_tasks.tar.xz |
| `00347_the_scan_comes_back_as_a_repaired_pdf.md` | The Scan Comes Back as a Repaired PDF (DONE — 2026-12-19, aggregated; the work continues in `00361`. 2026-12-19, filed from the reader's answer on what the "pdf form" of a restoration is.) | archived_tasks.tar.xz |
| `00348_a_chapter_carries_no_heading_where_the_outline_has_no_title.md` | A Chapter Carries No Heading Where the Outline Has No Title (DONE — 2026-12-19, aggregated; the work continues in `00362`. 2026-12-19, filed from the AsciiDoc review the reader asked for. The policy is decided; the stage) | archived_tasks.tar.xz |
| `00349_the_chunks_are_compacted_to_fit_the_context_window_available.md` | The Chunks Are Compacted to Fit the Context Window Available (DONE — 2026-12-19, aggregated; the work continues in `00363`. 2026-12-19, filed from the reader's answer on what the graph pre-calculates and what is not.) | archived_tasks.tar.xz |
| `00350_the_mindmap_is_drawn_from_the_graphs_tags_and_frequencies.md` | The Mindmap Is Drawn From the Graph's Tags and Frequencies (DONE — 2026-12-19, aggregated; the work continues in `00365`. 2026-12-19, filed on the reader's answer that the mindmap returns as its own task.) | archived_tasks.tar.xz |
| `00351_the_depth_of_a_question_sets_the_traversal_and_the_output_length.md` | The Depth Of A Question Sets The Traversal And The Output Length (DONE — 2026-12-19, aggregated; the work continues in `00363`. 2026-12-19, filed from the reader's answer that the graph replaces the retrieval bounds.) | archived_tasks.tar.xz |
| `00352_the_decisions_are_audited_so_every_stage_has_a_task.md` | The Decisions Are Audited So Every Stage Has a Task (DONE — 2026-12-19, aggregated; the work continues in `00370`. TO_DO — 2026-12-19, on the) | archived_tasks.tar.xz |
| `00353_the_key_concept_list_is_unbounded_and_shown_on_request.md` | The Key Concept List Is Unbounded and Shown On Request (DONE — 2026-12-19, aggregated; the work continues in `00363`. 2026-12-19, filed by the audit `00352`: the decision had no task.) | archived_tasks.tar.xz |
| `00354_the_embedding_model_is_fetched_and_verified_before_the_measure_runs.md` | The Embedding Model Is Fetched And Verified Before The Measure Runs (DONE — 2026-12-19, aggregated; the work continues in `00364`. 2026-12-19, filed by the audit `00352`: the decision named a measure and no task fetched it.) | archived_tasks.tar.xz |
| `00355_a_question_with_no_path_is_answered_and_the_improvisation_is_marked.md` | A Question With No Path Is Answered And The Improvisation Is Marked (DONE — 2026-12-19, aggregated; the work continues in `00363`. 2026-12-19, filed by the audit `00352`: the decision had no task.) | archived_tasks.tar.xz |
| `00356_the_graph_s_share_is_named_in_the_job_estimate.md` | The Graph's Share Is Named In The Job Estimate (DONE — 2026-12-19, aggregated; the work continues in `00365`. 2026-12-19, filed by the audit `00352`: the reader took both answers and no task carried them.) | archived_tasks.tar.xz |
| `00357_the_model_configuration_is_an_external_file_and_the_model_is_resolved_from_the_endpoint.md` | The Model Configuration Is An External File And The Model Is Resolved From The Endpoint (DONE — 2026-12-19, aggregated; the work continues in `00364`. 2026-12-19, filed by the audit `00352`, and extended by the reader's own question the same day.) | archived_tasks.tar.xz |
| `00358_the_language_is_detected_over_the_whole_document_and_the_arabic_pair_is_excluded.md` | The Language Is Detected Over The Whole Document And The Arabic Pair Is Excluded (DONE — 2026-12-19, aggregated; the work continues in `00361`. 2026-12-19, filed by the audit `00352`: the decision had no task and no recorded result.) | archived_tasks.tar.xz |
| `00359_the_disagreement_between_the_two_editions_is_resolved_by_vision.md` | The Disagreement Between The Two Editions Is Resolved By Vision (DONE — 2026-12-19, aggregated; the work continues in `00361`. 2026-12-19, filed by the audit `00352`: the rule exists in the requirements and no task carried it.) | archived_tasks.tar.xz |
| `00360_an_entry_s_own_chapters_are_cut_again_in_place.md` | An Entry's Own Chapters Are Cut Again In Place (DONE — 2026-12-26, closed on the reader's own queue; the close is at the end of this file. Previously) | archived_tasks.tar.xz |
| `00361_Stage2_extract_the_reading_leg_repairs_the_scan_names_the_language_and_settles_the_disagreement.md` | The Reading Leg Repairs the Scan, Names the Language and Settles the Disagreement (DONE — 2026-12-26, closed on the reader's own queue; the close is at the end of this file. Previously `IN_PROGRESS` — 2026-12-26, moved in from `00_Pending/` on the reader's queue and step 1 worked: the repaired scan is written and measured on the book whose scan had no text layer. Previously `TO_DO` — 2026-12-19, unstarted: the file sits in the in-progress folder on the reader's instruction and no step has been worked in it yet.) | archived_tasks.tar.xz |
| `00372_the_displayed_equation_gets_its_own_block.md` | The Displayed Equation Gets Its Own Block — Eight of Them in the Book (DONE — 2026-12-24, all three steps measured on the book. `[stem]` blocks 0 → 8 over 31 chapters, the fused equation 1 → 0, `<math>` in the ebook 0 → 8, literal marks in the print 6 → 0. Two decisions were taken unattended and are recorded below: the block replaces the fragments, and the printed edition writes the equation as text rather than Typst mathematics.) | archived_tasks.tar.xz |
| `00373_a_wrapped_caption_is_one_sentence_and_not_two_rows.md` | A Wrapped Caption Is One Sentence and Not Two Rows (DONE — 2026-12-25, measured on a book and re-measured after) | archived_tasks.tar.xz |
| `00374_the_restored_edition_is_polished_in_the_first_pass_and_printed_in_both_forms.md` | The Restored Edition Is Polished in the First Pass and Printed in Both Forms (DONE — 2026-12-21) | archived_tasks.tar.xz |
| `00375_Stage4_chunk_the_defects_are_chosen_per_book_and_not_applied_to_all.md` | 00375 — The defects are chosen per book and not applied to all (DONE, 2026-12-21.) | archived_tasks.tar.xz |
| `00376_the_picture_carries_its_number_and_one_line_of_what_it_shows.md` | The Picture Carries Its Number and One Line of What It Shows (DONE) | archived_tasks.tar.xz |
| `00377_Stage13_the_models_are_in_one_folder_and_not_two.md` | The Models Are in One Folder and Not Two (DONE) | archived_tasks.tar.xz |
| `00383_Stage4_the_words_the_page_printed_apart_stay_apart.md` | 00383 — The words the page printed apart stay apart (DONE — 2026-12-24, the break byte is resolved against the word list on every read, and four books are re-cut against it: the encyclopedia's held-apart rows fall 42 → 39 and `churchof`, `attorneygeneral`, `selffilling`, `wellsettled` are gone) | archived_tasks.tar.xz |
| `00384_Stage4_two_columns_printed_side_by_side_are_read_down_not_across.md` | 00384 — Stage 4: two columns printed side by side are read down, not across (DONE) | archived_tasks.tar.xz |
| `00385_Stage4_the_pages_own_columns_break_the_prose_where_the_geometry_arrives_on_nothing.md` | 00385 — Stage 4: the page's own columns break the prose where the geometry arrives on nothing (DONE) | archived_tasks.tar.xz |
