"""Real loopback HTTP regression tests for the CRUNCHER local web app."""

import json
import sys
import tempfile
import threading
import time
import unittest
import urllib.request
from http.server import ThreadingHTTPServer
from pathlib import Path
from unittest.mock import patch

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "scripts"))
sys.path.insert(0, str(ROOT / "legacy" / "web_app"))

import webserver


def _build_multipart(fields: dict, files: list) -> tuple[bytes, str]:
    boundary = "----DataCruncherTestBoundary7e2a"
    chunks = []
    for name, value in fields.items():
        chunks.append(
            f"--{boundary}\r\n"
            f'Content-Disposition: form-data; name="{name}"\r\n\r\n'
            f"{value}\r\n".encode("utf-8")
        )
    for field_name, filename, content_type, payload in files:
        chunks.append(
            f"--{boundary}\r\n"
            f'Content-Disposition: form-data; name="{field_name}"; filename="{filename}"\r\n'
            f"Content-Type: {content_type}\r\n\r\n".encode("utf-8")
            + payload
            + b"\r\n"
        )
    chunks.append(f"--{boundary}--\r\n".encode("utf-8"))
    return b"".join(chunks), f"multipart/form-data; boundary={boundary}"


class WebServerHttpTests(unittest.TestCase):
    def test_page_template_matches_served_page(self):
        template = (Path(webserver.__file__).resolve().parent / "templates" / "page.html").read_text(encoding="utf-8")
        expected = template.replace("__CHAT_HISTORY_LIMIT__", str(webserver.CHAT_HISTORY_LIMIT))
        self.assertEqual(webserver.PAGE, expected)
        self.assertNotIn("__CHAT_HISTORY_LIMIT__", webserver.PAGE)

    def test_history_window_constants_are_unified(self):
        from chat.chat import CHAT_HISTORY_LIMIT as CHAT_LIMIT
        from chat.modes import HISTORY_LIMIT as MODE_LIMIT
        self.assertEqual(webserver.CHAT_HISTORY_LIMIT, CHAT_LIMIT)
        self.assertEqual(webserver.CHAT_HISTORY_LIMIT, MODE_LIMIT)

    def test_upload_progress_settings_and_chat_over_http(self):
        with tempfile.TemporaryDirectory(prefix="webserver-http-") as tmp:
            tmp_root = Path(tmp)
            (tmp_root / "archive").mkdir()
            (tmp_root / "input").mkdir()
            (tmp_root / "output").mkdir()
            settings_path = tmp_root / "output" / "web_settings.json"
            saved_settings = {
                "base_url": "http://localhost:8080/v1",
                "model": "granite",
                "api_key": "local",
            }

            server = ThreadingHTTPServer(("127.0.0.1", 0), webserver.Handler)
            port = server.server_address[1]
            thread = threading.Thread(target=server.serve_forever, daemon=True)
            thread.start()

            try:
                with patch.object(webserver, "ROOT", tmp_root), \
                     patch.object(webserver, "SETTINGS_PATH", settings_path), \
                     patch.object(webserver, "JOBS_PATH", tmp_root / "output" / "jobs.json"), \
                     patch.dict(webserver.SETTINGS, saved_settings, clear=True):
                    base = f"http://127.0.0.1:{port}"
                    token = webserver._CSRF_TOKEN

                    # 1. GET /
                    with urllib.request.urlopen(f"{base}/", timeout=5) as resp:
                        self.assertEqual(resp.status, 200)
                        html = resp.read().decode("utf-8")
                    self.assertTrue(html.startswith(webserver.PAGE), "served page must be byte-for-byte the PAGE template")
                    self.assertIn('id="upload"', html)
                    self.assertIn('id="files"', html)
                    self.assertIn('id="docSearch"', html)
                    self.assertIn('id="docSearchAll"', html)
                    self.assertIn('id="conversationSearch"', html)
                    self.assertIn('slice(-' + str(webserver.CHAT_HISTORY_LIMIT) + ')', html)
                    self.assertNotIn('__CHAT_HISTORY_LIMIT__', html)
                    self.assertIn('id="summarizeSelected"', html)
                    self.assertIn('.drop{display:block;', html)
                    self.assertIn('id="chatForm"', html)

                    # 2. POST /api/settings (non-secret persisted; api_key stays in memory)
                    req = urllib.request.Request(
                        f"{base}/api/settings",
                        data=json.dumps({
                            "base_url": "http://127.0.0.1:8080/v1",
                            "model": "granite-local",
                            "api_key": "secret-in-memory",
                        }).encode("utf-8"),
                        headers={"Content-Type": "application/json", "X-DC-Token": token},
                        method="POST",
                    )
                    with urllib.request.urlopen(req, timeout=5) as resp:
                        self.assertEqual(json.loads(resp.read().decode())["saved"], True)
                    stored = json.loads(settings_path.read_text(encoding="utf-8"))
                    self.assertEqual(stored["model"], "granite-local")
                    self.assertNotIn("api_key", stored)

                    # 3. POST /api/upload with two files and poll /api/jobs/<job_id>
                    txt_bytes = (
                        b"Chapter 1\nThe Alpha Signal\n\nAlpha signal evidence in the first section.\n\n"
                        b"Chapter 2\nThe Beta Result\n\nBeta conclusion in the second section.\n"
                    )
                    html_bytes = (
                        b"<html><body><h1>Overview</h1><p>HTML overview paragraph.</p>"
                        b"<h2>Details</h2><p>HTML detail paragraph.</p></body></html>"
                    )
                    body, ctype = _build_multipart(
                        {"summarize": "false", "ocr": "false"},
                        [
                            ("files", "notes.txt", "text/plain", txt_bytes),
                            ("files", "guide.html", "text/html", html_bytes),
                        ],
                    )
                    upload_req = urllib.request.Request(
                        f"{base}/api/upload",
                        data=body,
                        headers={"Content-Type": ctype, "X-DC-Token": token},
                        method="POST",
                    )
                    with urllib.request.urlopen(upload_req, timeout=10) as resp:
                        self.assertEqual(resp.status, 202)
                        upload_info = json.loads(resp.read().decode())
                    job_id = upload_info["job_id"]
                    self.assertEqual(upload_info["files"], ["notes.txt", "guide.html"])

                    # Poll until background worker finishes
                    job = None
                    seen_progress = []
                    deadline = time.time() + 15
                    while time.time() < deadline:
                        with urllib.request.urlopen(f"{base}/api/jobs/{job_id}", timeout=5) as resp:
                            job = json.loads(resp.read().decode())
                        seen_progress.append(job["progress"])
                        if job["status"] in {"completed", "completed_with_warnings", "failed"}:
                            break
                        time.sleep(0.05)

                    self.assertIsNotNone(job)
                    self.assertEqual(job["status"], "completed")
                    self.assertEqual(job["progress"], 100)
                    self.assertEqual(job["completed_files"], 2)
                    # Upload dir is cleaned up after processing completes
                    self.assertFalse((tmp_root / "input" / "uploads" / job_id / "notes.txt").exists(),
                                     "Upload file should be deleted after archiving")
                    self.assertFalse((tmp_root / "input" / "uploads" / job_id / "guide.html").exists(),
                                     "Upload file should be deleted after archiving")

                    # 4. GET /api/documents lists both processed archives
                    with urllib.request.urlopen(f"{base}/api/documents", timeout=5) as resp:
                        docs = json.loads(resp.read().decode())["documents"]
                    self.assertEqual(len(docs), 2)
                    doc_names = [d["name"] for d in docs]

                    # 5. POST /api/chat over HTTP with mocked LLM response
                    class FakeLlmReply:
                        def __enter__(self): return self
                        def __exit__(self, *args): return False
                        def read(self):
                            return json.dumps({
                                "choices": [{"message": {"content": "Alpha signal evidence is in Chapter 1."}}]
                            }).encode("utf-8")

                    with patch("chat.llm.urllib.request.urlopen", return_value=FakeLlmReply()):
                        import http.client
                        conn = http.client.HTTPConnection("127.0.0.1", port, timeout=10)
                        conn.request(
                            "POST",
                            "/api/chat",
                            body=json.dumps({
                                "doc_names": doc_names,
                                "question": "What does Chapter 1 say about the Alpha Signal?",
                            }).encode("utf-8"),
                            headers={"Content-Type": "application/json", "X-DC-Token": token},
                        )
                        resp = conn.getresponse()
                        self.assertEqual(resp.status, 200)
                        chat_data = json.loads(resp.read().decode())
                        conn.close()
                    self.assertIn("Alpha signal evidence", chat_data["answer"])
                    self.assertTrue(len(chat_data["sources"]) >= 1)

                    # 6. POST /api/chat/stream SSE telemetry & token streaming
                    sse_lines = [
                        b'data: {"model":"Granite-4.0-H-350M","choices":[{"delta":{"content":"Alpha "}}]}\n\n',
                        b'data: {"model":"Granite-4.0-H-350M","choices":[{"delta":{"content":"signal."}}]}\n\n',
                        b'data: {"model":"Granite-4.0-H-350M","choices":[],"usage":{"prompt_tokens":42,"completion_tokens":2,"total_tokens":44},"timings":{"prompt_n":42,"prompt_per_second":120.5,"predicted_n":2,"predicted_per_second":85.0,"predicted_ms":23.5}}\n\n',
                        b'data: [DONE]\n\n',
                    ]

                    class FakeSseReply:
                        def __enter__(self): return self
                        def __exit__(self, *args): return False
                        def __iter__(self): return iter(sse_lines)

                    with patch("webserver.urllib.request.urlopen", return_value=FakeSseReply()):
                        import http.client
                        conn = http.client.HTTPConnection("127.0.0.1", port, timeout=10)
                        conn.request(
                            "POST",
                            "/api/chat/stream",
                            body=json.dumps({
                                "doc_names": doc_names,
                                "question": "What does Chapter 1 say about the Alpha Signal?",
                                "persona": "concise",
                            }).encode("utf-8"),
                            headers={"Content-Type": "application/json", "X-DC-Token": token},
                        )
                        resp = conn.getresponse()
                        self.assertEqual(resp.status, 200)
                        stream_body = resp.read().decode("utf-8")
                        conn.close()
                    self.assertIn("event: sources", stream_body)
                    self.assertIn("event: token", stream_body)
                    self.assertIn("event: done", stream_body)
                    self.assertIn('"predicted_per_second": 85.0', stream_body)
            finally:
                server.shutdown()
                server.server_close()

    def test_cross_document_search_endpoint(self):
        with tempfile.TemporaryDirectory(prefix="webserver-search-") as tmp:
            tmp_root = Path(tmp)
            archive_root = tmp_root / "archive"
            archive_root.mkdir(parents=True)
            entry = archive_root / "book_alpha"
            chunks_dir = entry / "chunks"
            chunks_dir.mkdir(parents=True)
            original = entry / "original.txt"
            original.write_text("Alpha source text.", encoding="utf-8")
            checksum = webserver.DataCruncher(str(tmp_root)).compute_checksum(original)
            (entry / "cksum").write_text(f"{checksum}  original.txt\n", encoding="utf-8")
            (entry / "map.yaml").write_text(
                json.dumps({"entries": [{"title": "Chapter 1"}, {"title": "Chapter 2"}]}),
                encoding="utf-8",
            )
            (chunks_dir / "chunk_001_Chapter_1.md").write_text(
                "# Chapter One\n\n*Source: original.txt, pages 1-3*\n\nThe town charter grants the river to the abbey.",
                encoding="utf-8",
            )
            (chunks_dir / "chunk_002_Chapter_2.md").write_text(
                "# Chapter Two\n\n*Source: original.txt, pages 4-6*\n\nPotatoes and harvest festivals.",
                encoding="utf-8",
            )

            server = ThreadingHTTPServer(("127.0.0.1", 0), webserver.Handler)
            port = server.server_address[1]
            thread = threading.Thread(target=server.serve_forever, daemon=True)
            thread.start()

            try:
                with patch.object(webserver, "ROOT", tmp_root):
                    base = f"http://127.0.0.1:{port}"
                    token = webserver._CSRF_TOKEN

                    # Missing query -> 400
                    try:
                        urllib.request.urlopen(f"{base}/api/search", timeout=5)
                        self.fail("expected 400 for missing q")
                    except urllib.error.HTTPError as exc:
                        self.assertEqual(exc.code, 400)

                    # Cross-document search returns the chunk that matches.
                    with urllib.request.urlopen(f"{base}/api/search?q=river&top=10", timeout=10) as resp:
                        self.assertEqual(resp.status, 200)
                        data = json.loads(resp.read().decode())
                    self.assertEqual(data["query"], "river")
                    self.assertEqual(data["count"], len(data["results"]))
                    self.assertEqual(len(data["results"]), 1)
                    hit = data["results"][0]
                    self.assertEqual(hit["name"], "book_alpha")
                    self.assertEqual(hit["chunk"], "chunk_001_Chapter_1.md")
                    self.assertEqual(hit["page_range"], [1, 3])
                    self.assertIn("river", hit["snippet"])

                    # Non-matching query returns no results (no crash).
                    with urllib.request.urlopen(f"{base}/api/search?q=zzzznotathing", timeout=10) as resp:
                        self.assertEqual(resp.status, 200)
                        data2 = json.loads(resp.read().decode())
                    self.assertEqual(data2["results"], [])

            finally:
                server.shutdown()
                server.server_close()


if __name__ == "__main__":
    unittest.main()


class ContextEstimateTests(unittest.TestCase):
    def _harness(self, body):
        import webserver
        captured = {}
        class Harness(webserver.Handler):
            def __init__(self):
                pass
            def read_json(self):
                return body
            def send_json(self, code, payload):
                captured["code"] = code; captured["payload"] = payload
        h = Harness(); h.path = "/api/context-estimate"; h.command="POST"; h.headers={}
        with __import__("unittest").mock.patch.object(webserver, "_CSRF_TOKEN", "", create=True), \
             __import__("unittest").mock.patch.object(Harness, "_require_safe_request", lambda self: None):
            h.do_POST()
        return captured

    def test_empty_selection_returns_zeroed_200(self):
        cap = self._harness({"doc_names": []})
        self.assertEqual(cap["code"], 200, cap)
        self.assertEqual(cap["payload"]["selection_tokens"], 0)
        self.assertEqual(cap["payload"]["payload_tokens"], 0)
        self.assertFalse(cap["payload"]["over"])

    def test_invalid_name_returns_400(self):
        cap = self._harness({"doc_names": ["../etc"]})
        self.assertEqual(cap["code"], 400)

    def test_single_discovery_call_per_request(self):
        from unittest.mock import patch
        import webserver
        webserver._DISCOVER_LLM_CACHE.clear()
        with patch("webserver.discover_llm_info", wraps=webserver.discover_llm_info) as spy:
            self._harness({"doc_names": []})
        self.assertEqual(spy.call_count, 1)


class HttpSecurityHardeningTests(unittest.TestCase):
    def _server(self, tmp_root):
        import threading
        from http.server import ThreadingHTTPServer
        (tmp_root / "archive").mkdir(exist_ok=True)
        (tmp_root / "input").mkdir(exist_ok=True)
        (tmp_root / "output").mkdir(exist_ok=True)
        server = ThreadingHTTPServer(("127.0.0.1", 0), webserver.Handler)
        thread = threading.Thread(target=server.serve_forever, daemon=True); thread.start()
        return server, server.server_address[1]

    def _post(self, port, path, body, headers=None, method="POST"):
        req = urllib.request.Request(f"http://127.0.0.1:{port}{path}", data=body,
                                     headers=headers or {}, method=method)
        try:
            with urllib.request.urlopen(req, timeout=5) as resp:
                return resp.status, json.loads(resp.read().decode() or "{}")
        except urllib.error.HTTPError as exc:
            try:
                return exc.code, json.loads(exc.read().decode() or "{}")
            except Exception:
                return exc.code, {}

    def test_tokenless_and_foreign_origin_requests_rejected(self):
        import tempfile
        with tempfile.TemporaryDirectory() as tmp:
            server, port = self._server(Path(tmp))
            try:
                body = json.dumps({}).encode()
                # no token
                code, _ = self._post(port, "/api/settings", body, {"Content-Type": "application/json"})
                self.assertEqual(code, 403)
                # foreign origin
                code, _ = self._post(port, "/api/settings", body,
                                     {"Content-Type": "application/json", "X-DC-Token": webserver._CSRF_TOKEN,
                                      "Origin": "http://evil.example"})
                self.assertEqual(code, 403)
                # text/plain json rejected
                code, _ = self._post(port, "/api/settings", body,
                                     {"Content-Type": "text/plain", "X-DC-Token": webserver._CSRF_TOKEN})
                self.assertEqual(code, 415)
            finally:
                server.shutdown()

    def test_valid_token_request_succeeds(self):
        import tempfile
        with tempfile.TemporaryDirectory() as tmp:
            server, port = self._server(Path(tmp))
            try:
                body = json.dumps({"base_url": "http://127.0.0.1:8080/v1", "model": "granite"}).encode()
                code, _ = self._post(port, "/api/settings", body,
                                     {"Content-Type": "application/json", "X-DC-Token": webserver._CSRF_TOKEN})
                self.assertEqual(code, 200)
            finally:
                server.shutdown()

    def test_405_with_allow_for_wrong_method(self):
        import tempfile
        with tempfile.TemporaryDirectory() as tmp:
            server, port = self._server(Path(tmp))
            try:
                req = urllib.request.Request(f"http://127.0.0.1:{port}/api/chat", method="PUT", data=b"{}")
                try:
                    urllib.request.urlopen(req, timeout=5)
                    self.fail("expected error")
                except urllib.error.HTTPError as exc:
                    self.assertEqual(exc.code, 405)
            finally:
                server.shutdown()

    def test_validate_doc_name_rejects_traversal(self):
        for bad in ("..", ".", "../x", "a/b", "a\\b", "", "a/../b"):
            with self.assertRaises(ValueError, msg=bad):
                webserver._validate_doc_name(bad)
        self.assertEqual(webserver._validate_doc_name("book_abc-123"), "book_abc-123")


class SseDisconnectTests(unittest.TestCase):
    """Task 0110: aborting a stream mid-generation must stop server-side work,
    and JSON responses must stay correctly framed under HTTP/1.1."""

    def test_stream_stops_generating_after_client_abort(self):
        import http.client
        frames = []   # upstream frames the server-side generator produced
        closed = []   # upstream response closed on break-out

        class SlowSseReply:
            def __enter__(self):
                return self

            def __exit__(self, *args):
                closed.append(True)
                return False

            def __iter__(self):
                for i in range(300):
                    frames.append(i)
                    payload = json.dumps({"choices": [{"delta": {"content": f"tok{i} "}}]}).encode()
                    yield b"data: " + payload + b"\n\n"
                    time.sleep(0.005)

        class FakeChat:
            model = "granite"
            base_url = "http://127.0.0.1:9/v1"
            api_key = "local"
            GREETING_ANSWER = "hi"

            def is_greeting(self, question):
                return False

            def prepare_question_payload(self, docs, question, history, persona=None):
                return {"messages": [{"role": "user", "content": question}],
                        "sources": [], "context_mode": "deterministic"}

        server = ThreadingHTTPServer(("127.0.0.1", 0), webserver.Handler)
        port = server.server_address[1]
        thread = threading.Thread(target=server.serve_forever, daemon=True)
        thread.start()
        try:
            with patch.object(webserver.Handler, "_validated_chat_request",
                              lambda self: (FakeChat(), ["doc"], "question", [], "default")), \
                 patch("webserver.urllib.request.urlopen", return_value=SlowSseReply()):
                conn = http.client.HTTPConnection("127.0.0.1", port, timeout=20)
                conn.request(
                    "POST", "/api/chat/stream",
                    body=json.dumps({"doc_names": ["doc"], "question": "q"}).encode(),
                    headers={"Content-Type": "application/json", "X-DC-Token": webserver._CSRF_TOKEN},
                )
                resp = conn.getresponse()
                self.assertEqual(resp.status, 200)
                self.assertEqual(resp.version, 11, "task 0110: HTTP/1.1 framing")
                # Let a few tokens flow, then abort mid-stream (AbortController analogue).
                deadline = time.time() + 10
                while len(frames) < 5 and time.time() < deadline:
                    time.sleep(0.01)
                self.assertGreaterEqual(len(frames), 5)
                # Abort mid-stream. resp.close() releases the response's
                # dup'd socket fd (what the browser's AbortController does);
                # closing only the connection would leave the TCP socket alive.
                resp.close()
                conn.close()
                time.sleep(0.5)
                after_abort = len(frames)
                time.sleep(0.5)
                self.assertEqual(len(frames), after_abort, "generation must stop after the client aborts")
                self.assertLess(after_abort, 60, "must stop far short of the 300-frame stream")
                self.assertTrue(closed, "upstream response must close when the loop breaks out")
        finally:
            server.shutdown()
            server.server_close()
