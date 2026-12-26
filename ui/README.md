# CRUNCHER

The app is **CRUNCHER** (`docs/UI_Preferences.md` §12 — the name is what a reader sees, and
`<title>CRUNCHER</title>` is the one place it appears). The **crate and its binary are
`cruncher`** (`ui/Cargo.toml`), which is what the run commands below invoke, and the npm
package is **`cruncher-ui`** (`frontend/package.json`) — the frontend of the same app, so
the bare name stays with the whole product (task `00230`).

A small web chat UI in the look and feel of llama.cpp's web interface
(ported from `llama.cpp/ui/` — Llama Sans/Mono fonts, 0.625rem radius scale,
paper-white / frosted-glass surfaces, near-black primary actions), rebuilt on
**Rust + Svelte** with the **sidebar on the right**. Copied from
`~/Desktop/Local_AI/llama-chat-rs/` on 2026-12-11.

## Stack

- **Backend** (`src/main.rs`): Axum. Relays OpenAI-compatible endpoints from a
  llama-server instance — `/health`, `/v1/models`, streaming `/v1/chat/completions`
  (SSE pass-through). Conversation history (list/create/rename/delete) persisted
  to `data/conversations.json`. Serves the built frontend from `static/`.
- **Frontend** (`frontend/`): Svelte 5 (runes) + Vite + marked. Streams tokens live, shows
  prompt/completion token counts and tok/s from llama-server's final `timings`
  chunk, light/dark themes, Enter sends / Shift+Enter newline, stop button while
  streaming.

## Run

```bash
# 1. build the frontend (outputs to ../static)
cd frontend && npm install && npm run build && cd ..

# 2. build + run the server (listens on 0.0.0.0:8090)
cargo build
./target/debug/cruncher
```

Environment overrides:

| Variable         | Default              | Meaning                          |
| ---------------- | -------------------- | -------------------------------- |
| `PORT`           | `8090`               | listen port                       |
| `LLAMA_BASE_URL` | `http://127.0.0.1:8080` | any OpenAI-compatible backend |
| `UPSTREAM_API_KEY` | *(unset)*          | bearer token for the backend, when it requires auth (e.g. LiteLLM's master key) |

This machine serves models through **LiteLLM** (`~/.config/litellm/config.yaml`,
port 4000, master-key auth; upstream: llama.cpp on the LAN desktop). Run:

```bash
cd ui && LLAMA_BASE_URL=http://127.0.0.1:4000 UPSTREAM_API_KEY=<master key> ./target/debug/cruncher
```

Dev mode: `npm run dev` in `frontend/` (proxies `/api` to the Rust server on 8090).

### Local data

`ui/data/conversations.json` and `ui/data/study_notes.json` are **local runtime data —
gitignored** (task `00221`): the relay recreates them empty on first save (missing file →
empty store, `data/…` relative to `ui/`), so a fresh clone starts with no conversations or
notes. They are the reader's own work product, not source.

## The pipeline runs through the `crunch` binary

The relay is not only a proxy: the app reads the archive and starts pipeline runs
(task `00244`, Phase 7). `src/pipeline.rs` resolves the binary the workspace at the
repository root builds — `DATA_CRUNCHER_BIN` when it names a file, else
`target/release/crunch`, else `target/debug/crunch` — and resolves it **before** a job
exists, so a server with no build answers `503` with the command that fills it rather
than queueing a run that can only fail. An upload is `crunch data/input/<file>`, a summarising
run is `crunch --summarize-entry <entry>`, both started in the project directory so the
argument and the archive resolve against the same root. `src/jobs.rs` runs them and keeps
the exit code and log tail; `src/library.rs` and `src/search.rs` read entries and rank
across them in-process (`crates/chat` is a path dependency, so the ranking exists once).

There is no Python on that path: the binary reads the document in process (task `00249`), and
**nothing falls into the reference** (task `00282`) — it is reached only by naming
`DATA_CRUNCHER_EXTRACTION_ENGINE=python`, which is the parity jobs' route. A job over a PDF needs the
Pdfium library bound in `DATA_CRUNCHER_PDFIUM`; with nothing bound the run stops and the binary names
that variable in its own log, so the reader sees it in the job panel rather than here.

## Notes

- Modularity is a project default: one component per concern in `frontend/`, one
  handler per route group in `src/` (see `AGENTS.md` → Engineering Awareness).
- The configured model (served via LiteLLM) streams reasoning as separate
  `reasoning_content` deltas; the UI surfaces those as sidebar thought bubbles
  (task 0125), and the chat column shows only the final answer.
- Fonts (`LlamaSans.woff2`, `LlamaMono.woff2`) copied from
  `llama.cpp/ui/lib/ui/src/lib/assets/fonts/` under their OFL license
  (`OFL.txt` included).
- Icons: the mode × length figure is drawn from the **Iconoven** set (**MIT**, 18 236 icons,
  Appic Marketing) through `@iconify/svelte`'s offline renderer, one icon per subpath import so
  the bundle carries the thirteen glyphs used and not the collection (task 00173). The runner-up
  was Coolicons (MIT, 28 770); Solar was dropped on licence (CC BY 4.0). `node_modules/` is
  gitignored, so the notices ship in `frontend/LICENCES.md`.
## Provenance

Copied into this repo on 2026-12-11 from `~/Desktop/Local_AI/llama-chat-rs/`
(the Local_AI git history stays there; that copy remains the origin). `target/` is not
carried over — rebuild locally with `cargo build`. `frontend/node_modules/` is present
on disk but gitignored; `static/` ships the pre-built frontend so the server runs
without npm.
