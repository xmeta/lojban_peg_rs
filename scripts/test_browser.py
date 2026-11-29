"""Real Chromium/HTTP/Worker/Wasm test; fault injection confined to test server."""
import functools
import http.server
import pathlib
import threading
from playwright.sync_api import sync_playwright, expect

ROOT = pathlib.Path(__file__).resolve().parents[1]

class Handler(http.server.SimpleHTTPRequestHandler):
    fail_wasm = False
    def end_headers(self):
        self.send_header("Cache-Control", "no-store")
        super().end_headers()
    def do_GET(self):
        if self.path.endswith(".wasm") and type(self).fail_wasm:
            self.send_error(503, "injected Wasm load failure")
            return
        if self.path == "/web/parser-worker.js":
            source = (ROOT / "web/parser-worker.js").read_text(encoding="utf-8")
            marker = "  const { id, bytes, rule } = data;"
            assert source.count(marker) == 1
            # Only sentinel inputs use an intentionally blocked real Worker.
            source = source.replace(marker, marker + "\n  if (bytes[0] === 33) { self.postMessage({id: -1, auditBusy: true}); while (true) {} }")
            data = source.encode()
            self.send_response(200)
            self.send_header("Content-Type", "text/javascript")
            self.send_header("Content-Length", str(len(data)))
            self.end_headers()
            self.wfile.write(data)
            return
        super().do_GET()

def main():
    handler = functools.partial(Handler, directory=str(ROOT))
    with http.server.ThreadingHTTPServer(("127.0.0.1", 0), handler) as server:
        threading.Thread(target=server.serve_forever, daemon=True).start()
        url = f"http://127.0.0.1:{server.server_port}/web/index.html"
        try:
            with sync_playwright() as p:
                browser = p.chromium.launch()
                page = browser.new_page()
                page.add_init_script("""
                    window.audit = { posts: 0, detached: 0, terminated: 0, ticks: 0, busy: 0 };
                    setInterval(() => audit.ticks++, 25);
                    const post = Worker.prototype.postMessage;
                    Worker.prototype.postMessage = function(data, transfer) {
                        this.addEventListener("message", function onBusy(event) {
                            if (event.data.auditBusy) { audit.busy++; this.removeEventListener("message", onBusy); }
                        });
                        const result = post.call(this, data, transfer);
                        audit.posts++;
                        if (data.bytes.buffer.byteLength === 0) audit.detached++;
                        return result;
                    };
                    const terminate = Worker.prototype.terminate;
                    Worker.prototype.terminate = function() {
                        audit.terminated++;
                        return terminate.call(this);
                    };
                """)
                page.goto(url)
                status = page.locator("#status")
                inp = page.locator("#inp")
                expect(status).to_contain_text("VALID (17/17 B)", timeout=15000)
                inp.fill("mi klama")
                expect(status).to_contain_text("VALID (8/8 B)")
                # Named AST tree rendered from real Wasm events.
                tree = page.locator("#tree")
                page.locator("#ast").check()
                expect(tree).to_contain_text('KOhA [0..2] "mi"')
                expect(tree).to_contain_text('gismu [3..8] "klama"')
                page.locator("#ast").uncheck()
                expect(tree).to_be_empty()
                # Real transfer + cancellation of a synchronously busy Worker.
                busy = page.evaluate("audit.busy")
                inp.fill("!busy")
                page.wait_for_function("(n) => audit.busy > n", arg=busy)
                ticks = page.evaluate("audit.ticks")
                page.wait_for_function("(n) => audit.ticks >= n + 4", arg=ticks, timeout=2000)
                expect(status).to_have_text("解析中...")
                terminated = page.evaluate("audit.terminated")
                inp.fill("do cadzu")
                expect(status).to_contain_text("VALID (8/8 B)")
                assert page.evaluate("audit.terminated") > terminated
                # Actual 10s UI watchdog, not a mocked timer.
                busy = page.evaluate("audit.busy")
                inp.fill("!timeout")
                page.wait_for_function("(n) => audit.busy > n", arg=busy)
                expect(status).to_contain_text("解析時間上限超過", timeout=15000)
                inp.fill("mi tavla do")
                expect(status).to_contain_text("VALID (11/11 B)")
                # New Worker must recover after a real HTTP 503.
                Handler.fail_wasm = True
                page.reload()
                expect(status).to_contain_text("HTTP 503", timeout=15000)
                Handler.fail_wasm = False
                inp.fill("mi klama")
                expect(status).to_contain_text("VALID (8/8 B)")
                inp.fill("a" * (256 * 1024 + 1))
                expect(status).to_contain_text("入力上限超過")
                assert page.evaluate("audit.posts === audit.detached && audit.posts > 0")
                browser.close()
                print("Chromium: real HTTP/Wasm/Worker, transfer, responsiveness, cancellation, watchdog and recovery passed")
        finally:
            server.shutdown()

if __name__ == "__main__":
    main()
