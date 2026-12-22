# Legacy Python web app (retired)

This is the old CRUNCHER web app: a stdlib `http.server` relay
(`webserver.py`, ~1,950 lines) serving one single-file page
(`templates/page.html`) that grew its own inline JS. It was **retired on
2026-12-13 (task `00234`)** when the reader decided the Rust/Svelte `ui/` app
is the product. Nothing starts it any more:

- `scripts/crunche.sh` has no `web` command.
- CI does not check it.
- The README describes `ui/` as the web app.

It stays here as study material (the same role as
`archive/_ui_legacy/` for the even older UI), together with the parts that
only it used:

| file | what it was |
|---|---|
| `webserver.py` | the HTTP entry point (upload, jobs, sessions, settings, SSE chat) |
| `templates/page.html` | the single-file page it served |
| `test_web.sh` | start / stop / search / menu driver (default port 8765) |
| `tests/` | the server-specific tests (65 tests, 4 skipped when last run here) |

What did **not** move: `web_docs.py` (document helpers), `chat/` (chat and modes) and the archive pipeline.
They live in **`legacy/scripts/`** — the retired Python pipeline, kept as the **reference implementation** the
Rust parity jobs compare against and the subject of the Python suite in `tests/`. Nothing in the product runs
them any more (`AGENTS.md` → *Folder Structure*), so only the server and the page are legacy *and* unused; the
rest are legacy *and* load-bearing as a reference.

## Running it (not recommended, but it still works)

```bash
bash legacy/web_app/test_web.sh start        # serves on http://127.0.0.1:8765
bash legacy/web_app/test_web.sh stop
cd legacy/web_app && ../../portable_tools/venv_data_cruncher/bin/python -m unittest discover -s tests
```

The app resolves the project root two levels up, so it reads the same
`archive/` and writes the same `output/` runtime files as before.
