"""Real Chromium/HTTP/Worker/Wasm test; fault injection confined to test server."""
import functools
import http.server
import json
import pathlib
import threading
import time
from playwright.sync_api import sync_playwright, expect

ROOT = pathlib.Path(__file__).resolve().parents[1]
START_RULES = ["lojban_text", "lujvo", "fuhivla", "gismu", "BRIVLA", "CMEVLA", "CMAVO"]

class Handler(http.server.SimpleHTTPRequestHandler):
    fail_wasm = False
    # Playground start-up faults, injected into the served Worker only.
    # Explicit barrier: the Worker's `info` reply long-polls /__init_barrier, which the server
    # holds open until the test sets init_release. barrier_waiting counts requests held now,
    # so "still waiting" is a state check, not a timing guess.
    init_barrier = False
    init_release = threading.Event()
    barrier_lock = threading.Lock()
    barrier_waiting = 0
    fail_init = False
    def end_headers(self):
        self.send_header("Cache-Control", "no-store")
        super().end_headers()
    def log_message(self, format, *args):
        if not self.path.startswith("/__init_barrier"):
            super().log_message(format, *args)
    def do_GET(self):
        if self.path.startswith("/__init_barrier"):
            cls = type(self)
            with cls.barrier_lock:
                cls.barrier_waiting += 1
            try:
                released = cls.init_release.wait(timeout=30)
            finally:
                with cls.barrier_lock:
                    cls.barrier_waiting -= 1
            data = b'{"released": true}' if released else b'{"released": false}'
            self.send_response(200)
            self.send_header("Content-Type", "application/json")
            self.send_header("Content-Length", str(len(data)))
            self.end_headers()
            self.wfile.write(data)
            return
        if self.path.endswith(".wasm") and type(self).fail_wasm:
            self.send_error(503, "injected Wasm load failure")
            return
        if self.path == "/web/parser-worker.js":
            source = (ROOT / "web/parser-worker.js").read_text(encoding="utf-8")
            marker = "  const { id, bytes, rule } = data;"
            assert source.count(marker) == 1
            # Only sentinel inputs use an intentionally blocked real Worker.
            # Batch requests carry `lines`; init/info carry no input at all.
            source = source.replace(marker, marker + "\n  const probe = bytes ?? data.lines?.[0];"
                                    "\n  if (probe && probe[0] === 33) { self.postMessage({id: -1, auditBusy: true}); while (true) {} }")
            if type(self).init_barrier:
                source = source.replace(marker, marker + (
                    '\n  if (data.op === "info") while (!(await (await fetch("/__init_barrier?" + Date.now())).json()).released);'))
            if type(self).fail_init:
                source = source.replace(marker, marker + '\n  if (data.op === "init" || data.op === "info") { self.postMessage({ id, kind: "error", message: "injected init failure" }); return; }')
            data = source.encode()
            self.send_response(200)
            self.send_header("Content-Type", "text/javascript")
            self.send_header("Content-Length", str(len(data)))
            self.end_headers()
            self.wfile.write(data)
            return
        super().do_GET()

def check_playground(browser, url):
    """Playground must run the repository's Wasm offline and separate limits from grammar errors."""
    page = browser.new_page()
    origin = url.split("/web/")[0] if url.startswith("http") else "file://"
    external = []

    def only_local(route):
        if route.request.url.startswith(origin):
            route.continue_()
        else:
            external.append(route.request.url)
            route.abort()

    # Every request outside the test origin is blocked: the page must not need the network.
    page.route("**/*", only_local)
    errors = []
    page.on("pageerror", lambda error: errors.append(str(error)))
    page.goto(url)
    verdict = page.locator("#metricVerdict")
    expect(page.locator("#wasmStatus")).to_have_text("Rust Wasm 稼働中", timeout=15000)
    expect(verdict).to_have_text("VALID (文法適合)")
    # Tab visibility relies on the embedded/served CSS (.hidden), not a CDN.
    expect(page.locator("#panelAst")).to_be_visible()
    expect(page.locator("#panelBrackets")).to_be_hidden()
    page.click("#tabBrackets")
    expect(page.locator("#panelBrackets")).to_be_visible()
    expect(page.locator("#panelAst")).to_be_hidden()
    inp = page.locator("#inputText")
    brackets = page.locator("#bracketsView")
    page.locator("#chkElided").check()
    # Elided terminators are judged by the owning rule: VAU lives inside tail_terms,
    # and free (ui) may follow ku/kei.
    for text, absent, present in [
        ("mi klama", [], ["(vau)"]),
        ("mi klama vau", ["(vau)"], []),
        ("le zarci ku ui cu barda", ["(ku)"], ["(vau)"]),
        ("lo nu mi klama kei ui cu xamgu", ["(kei)"], ["(ku)"]),
        ("li vei pa su'i re du li ci", [], ["(ve'o)"]),
        ("li vei pa su'i re ve'o du li ci", ["(ve'o)"], []),
    ]:
        inp.fill(text)
        expect(verdict).to_have_text("VALID (文法適合)")
        for marker in present:
            expect(brackets).to_contain_text(marker)
        for marker in absent:
            expect(brackets).not_to_contain_text(marker)
    # Connected and nested quantifiers own independent VEhO terminators.
    # Exact marker counts catch both false positives and false negatives.
    for text, marker, count in [
        ("li vei pa ve'o .a re", "(ve'o)", 0),
        ("li pa .a vei re", "(ve'o)", 1),
        ("li vei pa ve'o .a vei re", "(ve'o)", 1),
        ("mi klama le nu do cadzu vau kei ku", "(vau)", 1),
        ("mi klama le nu do cadzu kei ku vau", "(vau)", 1),
        ("mi klama le nu do cadzu vau kei ku vau", "(vau)", 0),
        ("mi klama gi'e cadzu", "(vau)", 3),
    ]:
        inp.fill(text)
        expect(verdict).to_have_text("VALID (文法適合)")
        expect(brackets.locator(".brk-elided").filter(has_text=marker)).to_have_count(count)
    inp.fill("mi klama")
    expect(brackets.locator(".brk-elided").filter(has_text="(vau)")).to_have_count(1)
    page.locator("#chkElided").uncheck()
    expect(brackets.locator(".brk-elided")).to_have_count(0)
    page.locator("#chkElided").check()
    expect(brackets.locator(".brk-elided").filter(has_text="(vau)")).to_have_count(1)
    page.click("#tabAst")
    expect(page.locator("#panelBrackets")).to_be_hidden()
    inp.fill("mi klama le zarci")
    expect(page.locator("#astTreeContainer")).to_contain_text("KOhA")
    # A new input invalidates the previous result before the Worker answers.
    state = page.evaluate("""() => {
        const el = document.getElementById("inputText");
        el.value = "mi dlama";
        el.dispatchEvent(new Event("input"));
        return [document.getElementById("metricVerdict").textContent,
                document.getElementById("jsonView").textContent,
                document.getElementById("astTreeContainer").textContent.includes("KOhA")];
    }""")
    assert state == ["解析中...", "// 有効な構文木がありません", False], state
    expect(verdict).to_have_text("INVALID (構文エラー)")
    expect(page.locator("#errorHint")).to_contain_text("dlama")
    # The JSON export is the document that `lojban-parse --json` prints for the same input.
    rules = page.locator("#startRule")
    recorded = (ROOT / "tests/contract/json_expected.jsonl").read_text(encoding="utf-8").splitlines()
    exported = diagnosed = 0
    # Not here: options, inputs beyond the AST capacity (checked below) and the empty input,
    # for which the page exports nothing.
    for case, line in zip(json.loads((ROOT / "tests/contract/json_cases.json").read_text(encoding="utf-8")), recorded):
        want, args = json.loads(line), case["args"]
        diagnose = args[0] == "--diagnose"
        args = args[diagnose:]
        if args[0].startswith("--") or "repeat" in case or want["input_bytes"] == 0:
            continue
        diagnosis = want.pop("diagnosis", None)
        rules.select_option(str(START_RULES.index(want["start_rule"])))
        inp.fill(args[0])
        page.wait_for_function("document.body.dataset.uiRendered === document.body.dataset.uiRequested")
        shown = page.locator("#jsonView").text_content()
        if want["result"] == "accepted":
            assert json.loads(shown) == want, (args, shown)
            exported += 1
        else:
            assert shown == "// 有効な構文木がありません", (args, shown)
        # The cause of a rejection is the one that `lojban-parse --diagnose --json` prints.
        cause = page.locator("#diagnosis")
        if diagnosis is None:
            if diagnose or want["result"] == "accepted":
                expect(cause).to_be_hidden()
            continue
        expect(cause).to_be_visible()
        got = cause.evaluate("e => ({...e.dataset})")
        assert got == {"cause": diagnosis["cause"], "start": str(diagnosis["start"]),
                       "end": str(diagnosis["end"]), "readTo": str(diagnosis["read_to"])}, (args, got)
        part = args[0].encode()[diagnosis["start"]:diagnosis["end"]].decode()
        expect(cause).to_have_text(f'原因: "{part}" ' + {
            "not_a_word": "は、ロジバンの語として読めません（形態）。",
            "open_quote": "が始める引用が完成していません（引用）。",
            "unexpected": "から先を、前の文の続きとして読めません（構文）。",
        }[diagnosis["cause"]])
        readable = args[0].encode()[:diagnosis["read_to"]].decode()
        assert page.locator("#spanView span").first.text_content() == readable, args
        expect(page.locator("#spanView .caret-pulse")).to_have_text(part)
        diagnosed += 1
    assert (exported, diagnosed) == (5, 3), (exported, diagnosed)
    # The cause is a fact; how to fix it is only a candidate, shown apart from it.
    hint = page.locator("#errorHint")
    rules.select_option("0")
    for text, part, candidate in [
        ("mi klama le", "le", "候補: 文の途中で"),
        ("la .balan. cu prenu", "la", '候補: 名称語 (cmevla) "balan"'),
        ("mi klama ku'o do", "ku'o", None),
        # Nothing is missing after a surplus word, even at the end of the text.
        ("mi klama ku'o", "ku'o", None),
        ("mi cusku zo", "zo", None),
        ("mi cusku lo'u mi", "lo'u", "候補: 誤り引用 lo'u"),
        ("mi klama <img/src=x/onerror=alert(1)>", "<img/src=x/onerror=alert(1)>", "候補: "),
    ]:
        inp.fill(text)
        expect(page.locator("#diagnosis")).to_contain_text(f'原因: "{part}"')
        expect(page.locator("#spanView img")).to_have_count(0)
        if candidate:
            expect(hint).to_contain_text(candidate)
        else:
            expect(hint).to_be_hidden()
    inp.fill("mi klama")
    expect(verdict).to_have_text("VALID (文法適合)")
    expect(page.locator("#diagnosis")).to_be_hidden()
    # Word rules have no diagnosis, only the farthest position and a candidate.
    rules.select_option("1")
    inp.fill("dlama")
    expect(verdict).to_have_text("INVALID (構文エラー)")
    expect(page.locator("#diagnosis")).to_be_hidden()
    expect(page.locator("#inspectorNote")).to_contain_text("最遠到達位置")
    expect(hint).to_contain_text("候補: ")
    rules.select_option("0")
    inp.fill("")
    expect(verdict).to_have_text("VALID (文法適合)")
    expect(page.locator("#jsonView")).to_have_text("// 有効な構文木がありません")
    inp.fill("lu " * 200 + "mi klama" + " li'u" * 200)
    expect(verdict).to_have_text("LIMIT (リソース上限)")
    expect(page.locator("#errorHint")).to_contain_text("再帰上限超過")
    inp.fill("mi klama" + " .i mi klama" * 600)
    expect(page.locator("#metricAstNodes")).to_have_text("AST容量超過")
    expect(page.locator("#jsonView")).to_have_text("// 有効な構文木がありません")
    # Batch validation keeps three states and counts them separately.
    page.click("#tabBatch")
    deep = "lu " * 80 + "mi" + " li'u" * 80
    page.locator("#batchInput").fill("\n".join(["mi klama", "mi dlama", deep, 'zoi gy "quoted" gy']))
    page.click("#btnRunBatch")
    expect(page.locator("#batchSummary")).to_contain_text("VALID 2 ・ INVALID 1 ・ LIMIT 1 / 4")
    statuses = page.locator(".batch-row").evaluate_all("rows => rows.map(r => r.dataset.status)")
    assert statuses == ["valid", "invalid", "limit", "valid"], statuses
    expect(page.locator('.batch-row[data-status="limit"]')).to_contain_text("LIMIT")
    expect(page.locator('.batch-row[data-status="limit"]')).to_contain_text("再帰上限超過")
    assert not errors, errors
    assert not external, external
    page.close()
    print(f"Playground passed offline: {url.split('/')[-1]}")


def check_playground_isolation(browser, url):
    """Playground parsing runs in Workers: the UI stays live, and timeout, cancel and respawn work.

    Uses the test server's sentinel ("!" first byte) that blocks the real Worker forever.
    """
    page = browser.new_page()
    page.add_init_script("""
        window.LOJBAN_PLAYGROUND_TIMEOUTS = { analyze: 2000, batch: 2000, bench: 2000 };
        window.audit = { terminated: 0, busy: 0, ticks: 0 };
        setInterval(() => audit.ticks++, 25);
        const post = Worker.prototype.postMessage;
        Worker.prototype.postMessage = function(data, transfer) {
            if (!this.audited) {
                this.audited = true;
                this.addEventListener("message", (event) => { if (event.data.auditBusy) audit.busy++; });
            }
            return post.call(this, data, transfer);
        };
        const terminate = Worker.prototype.terminate;
        Worker.prototype.terminate = function() { audit.terminated++; return terminate.call(this); };
    """)
    errors = []
    page.on("pageerror", lambda error: errors.append(str(error)))
    page.goto(url)
    verdict = page.locator("#metricVerdict")
    inp = page.locator("#inputText")
    expect(verdict).to_have_text("VALID (文法適合)", timeout=15000)

    def wait_busy(before):
        page.wait_for_function("(n) => audit.busy > n", arg=before)
        ticks = page.evaluate("audit.ticks")
        # The page keeps running timers while the Worker is stuck.
        page.wait_for_function("(n) => audit.ticks >= n + 4", arg=ticks, timeout=2000)

    # A newer input cancels a stuck parse (terminate) and is answered by a fresh Worker.
    busy, terminated = page.evaluate("[audit.busy, audit.terminated]")
    inp.fill("!busy")
    wait_busy(busy)
    expect(verdict).to_have_text("解析中...")
    inp.fill("do cadzu")
    expect(verdict).to_have_text("VALID (文法適合)")
    assert page.evaluate("audit.terminated") > terminated
    expect(page.locator("#astTreeContainer")).to_contain_text("KOhA")

    # While a newer input is still being parsed, the previous verdict, AST and exports are gone.
    downloads = []
    page.on("download", lambda d: downloads.append(d))
    busy = page.evaluate("audit.busy")
    inp.fill("!stale")
    wait_busy(busy)
    expect(verdict).to_have_text("解析中...")
    expect(page.locator("#astTreeContainer")).not_to_contain_text("KOhA")
    page.locator("#chkCompactAst").click()
    expect(page.locator("#astTreeContainer")).not_to_contain_text("KOhA")
    page.click("#tabJson")
    expect(page.locator("#jsonView")).to_have_text("// 有効な構文木がありません")
    page.click("#btnDownloadJson")
    page.click("#btnCopyJson")
    expect(page.locator("#toast")).to_have_text("コピーできる解析結果がありません")
    page.click("#tabBrackets")
    expect(page.locator("#bracketsView .brk-word")).to_have_count(0)
    page.click("#btnCopyBrackets")
    expect(page.locator("#toast")).to_have_text("コピーできる解析結果がありません")
    page.wait_for_timeout(300)
    assert not downloads, "stale AST JSON was downloadable"
    page.click("#tabAst")
    page.locator("#chkCompactAst").click()

    # The watchdog stops a stuck parse; this is not reported as a grammar error.
    busy = page.evaluate("audit.busy")
    inp.fill("!timeout")
    wait_busy(busy)
    expect(verdict).to_have_text("TIMEOUT (時間上限)", timeout=10000)
    expect(page.locator("#errorHint")).to_contain_text("解析時間上限 2 秒超過")
    inp.fill("mi tavla do")
    expect(verdict).to_have_text("VALID (文法適合)")

    # Batch work has its own Worker: editing does not cancel it; the button cancels it.
    page.click("#tabBatch")
    run = page.locator("#btnRunBatch")
    summary = page.locator("#batchSummary")
    busy = page.evaluate("audit.busy")
    page.locator("#batchInput").fill("!stuck\nmi klama")
    run.click()
    wait_busy(busy)
    expect(run).to_have_text("中止")
    inp.fill("mi klama le zarci")
    expect(verdict).to_have_text("VALID (文法適合)")
    expect(summary).to_contain_text("検証中")
    run.click()
    expect(summary).to_have_text("一括検証を中止しました")
    expect(run).to_have_text("一括検証を実行")

    # Batch watchdog, then a normal batch on a respawned Worker.
    busy = page.evaluate("audit.busy")
    run.click()
    wait_busy(busy)
    expect(summary).to_contain_text("時間上限 2 秒を超えたため中止しました", timeout=10000)
    page.locator("#batchInput").fill("mi klama\nmi dlama")
    run.click()
    expect(summary).to_contain_text("VALID 1 ・ INVALID 1 ・ LIMIT 0 / 2")

    # The benchmark also runs in the batch Worker.
    page.click("#btnBench")
    expect(page.locator("#benchContent")).to_contain_text("PASS", timeout=15000)
    assert not errors, errors
    page.close()
    print("Playground Worker isolation passed: responsiveness, cancel, watchdog, batch lane, respawn")


def check_playground_startup(browser, url):
    """Input before the parser is ready must not throw; the latest input is analysed once ready."""
    errors = []
    Handler.init_barrier = True
    Handler.init_release.clear()
    try:
        page = browser.new_page()
        page.on("pageerror", lambda error: errors.append(str(error)))
        page.goto(url)
        # The Worker is now holding the info reply at the barrier.
        deadline = time.monotonic() + 15
        while Handler.barrier_waiting == 0:
            assert time.monotonic() < deadline, "info never reached the barrier"
            page.wait_for_timeout(25)
        page.locator("#inputText").fill("mi klama")
        page.locator("#presetGrid button").first.click()
        page.select_option("#startRule", "1")
        page.select_option("#startRule", "0")
        page.click("#btnBench")
        page.click("#tabBatch")
        page.click("#btnRunBatch")
        page.locator("#inputText").fill("mi dlama")
        page.wait_for_timeout(200)  # let any (buggy) async handler run and reject
        # Every action above happened before the parser was ready: info is still held open.
        assert Handler.barrier_waiting > 0, "info is no longer waiting at the barrier"
        expect(page.locator("#wasmStatus")).not_to_have_text("Rust Wasm 稼働中")
        assert page.locator("#metricVerdict").text_content() == "—"
        Handler.init_release.set()
        expect(page.locator("#wasmStatus")).to_have_text("Rust Wasm 稼働中", timeout=15000)
        expect(page.locator("#metricVerdict")).to_have_text("INVALID (構文エラー)")
        page.close()
    finally:
        Handler.init_barrier = False
        Handler.init_release.set()  # free any held request; cleared again on next use
    Handler.fail_init = True
    try:
        page = browser.new_page()
        page.on("pageerror", lambda error: errors.append(str(error)))
        page.goto(url)
        expect(page.locator("#wasmStatus")).to_have_text("Wasm 初期化失敗", timeout=15000)
        expect(page.locator("#spanView")).to_contain_text("injected init failure")
        page.locator("#inputText").fill("mi klama")
        page.locator("#presetGrid button").first.click()
        page.click("#btnBench")
        page.click("#tabBatch")
        page.click("#btnRunBatch")
        page.wait_for_timeout(500)
        expect(page.locator("#spanView")).to_contain_text("injected init failure")
        page.close()
    finally:
        Handler.fail_init = False
    assert not errors, errors
    print("Playground start-up passed: delayed and failed parser initialisation")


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
                check_playground(browser, f"http://127.0.0.1:{server.server_port}/web/playground.html")
                check_playground_isolation(browser, f"http://127.0.0.1:{server.server_port}/web/playground.html")
                check_playground_startup(browser, f"http://127.0.0.1:{server.server_port}/web/playground.html")
                standalone = ROOT / "target/playground/lojban_peg_playground.html"
                if standalone.exists():
                    check_playground(browser, standalone.as_uri())
                browser.close()
                print("Chromium: real HTTP/Wasm/Worker, transfer, responsiveness, cancellation, watchdog and recovery passed")
        finally:
            server.shutdown()

if __name__ == "__main__":
    main()
