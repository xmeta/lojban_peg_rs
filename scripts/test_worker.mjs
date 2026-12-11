import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import vm from "node:vm";

const wasm = await readFile(new URL("../target/wasm32-unknown-unknown/release/lojban_peg_rs.wasm", import.meta.url));
const source = await readFile(new URL("../web/parser-worker.js", import.meta.url), "utf8");
const results = [];
const self = { postMessage: (value) => results.push(value) };
vm.runInNewContext(source, {
  self, WebAssembly, Uint8Array, Uint32Array, TextDecoder, performance,
  fetch: async () => ({ ok: true, arrayBuffer: async () => wasm }),
});
const encoder = new TextEncoder();
async function parse(id, value, rule = 0) {
  await self.onmessage({ data: { id, bytes: encoder.encode(value), rule } });
  const result = results.pop();
  assert.equal(result.id, id);
  return result;
}
let result = await parse(1, "mi klama");
assert.equal(result.kind, "result");
assert.equal(result.end, 8);
assert.equal(result.error, 0);
result = await parse(2, "zoi gy 日本語 gy");
assert.equal(result.end, encoder.encode("zoi gy 日本語 gy").length);
result = await parse(3, "zoi gy hello xy");
assert.equal(result.end, -1);
result = await parse(4, "a".repeat(256 * 1024 + 1));
assert.equal(result.kind, "capacity");
assert.equal(result.cap, 256 * 1024);
result = await parse(5, "mi", 999);
assert.equal(result.error, 3);
assert.equal((await parse(6, "mi klama")).end, 8);
assert.equal(result.tree, undefined);
async function parseAst(id, value, rule = 0) {
  await self.onmessage({ data: { id, bytes: encoder.encode(value), rule, ast: true } });
  return results.pop();
}
result = await parseAst(7, "mi klama");
assert.equal(result.end, 8);
assert.equal(result.astTruncated, false);
const treeLines = result.tree.split("\n");
assert.equal(treeLines[0], 'text [0..8] "mi klama"');
assert.ok(treeLines.some((l) => l.trim() === 'KOhA [0..2] "mi"'), result.tree);
assert.ok(treeLines.some((l) => l.trim() === 'gismu [3..8] "klama"'), result.tree);
result = await parseAst(8, "blanygerku", 1);
assert.equal(result.tree, 'lujvo [0..10] "blanygerku"');
result = await parseAst(9, "mi dlama");
assert.equal(result.tree, undefined);
result = await parseAst(10, "mi klama" + " .i mi klama".repeat(600));
assert.equal(result.astTruncated, true);
assert.equal(result.tree, "");
result = await parseAst(11, "mi cusku lu mi klama le zarci" + " .i mi klama le zarci".repeat(7) + " li'u");
assert.ok(result.tree.split("\n").every((l) => l.length < 200), "excerpts are capped");

// Test the real UI scheduler with deterministic timers and a fake worker.
// This checks cancellation logic without depending on browser timer precision.
const html = await readFile(new URL("../web/index.html", import.meta.url), "utf8");
const script = html.match(/<script>([\s\S]*?)<\/script>/)[1];
const elements = Object.fromEntries(["inp", "rule", "status", "ast", "tree"].map((key) => [
  key, { value: key === "inp" ? "mi klama" : "0", checked: false, handlers: {}, dataset: {},
    addEventListener(event, handler) { this.handlers[event] = handler; } },
]));
let timerId = 0;
const timers = new Map();
function fire(delay) {
  const timer = [...timers].find(([, entry]) => entry.delay === delay);
  assert.ok(timer, "missing timer " + delay);
  timers.delete(timer[0]);
  timer[1].callback();
}
const workers = [];
class FakeWorker {
  constructor() { workers.push(this); }
  terminate() { this.terminated = true; }
  postMessage(data) { this.data = data; }
}
vm.runInNewContext(script, {
  TextEncoder, Worker: FakeWorker,
  document: { getElementById: (id) => elements[id] },
  setTimeout(callback, delay) {
    const id = ++timerId;
    timers.set(id, { callback, delay });
    return id;
  },
  clearTimeout(id) { timers.delete(id); },
});
fire(150);
const first = workers[0];
assert.equal(first.data.id, 1);
elements.inp.value = "do klama";
elements.inp.handlers.input();
assert.equal(first.terminated, true);
fire(150);
const second = workers[1];
assert.equal(first.data.ast, false);
first.onmessage({ data: { id: 1, kind: "error", message: "stale" } });
assert.equal(elements.status.textContent, "解析中...");
fire(10000);
assert.equal(second.terminated, true);
assert.match(elements.status.textContent, /時間上限/);
elements.inp.handlers.input();
fire(150);
const third = workers[2];
third.onmessage({ data: { id: third.data.id, kind: "result",
  end: 8, length: 8, error: 0, us: "1", maxPos: 8, memoBytes: 32768 } });
assert.match(elements.status.textContent, /^VALID/);
// The shown verdict is tagged with the revision it belongs to (the latest edit's).
assert.equal(String(elements.status.dataset.shown), String(elements.status.dataset.revision));
assert.equal(elements.tree.textContent, "");
elements.ast.checked = true;
elements.ast.handlers.change();
fire(150);
const fourth = workers[2];
assert.equal(fourth.data.ast, true);
fourth.onmessage({ data: { id: fourth.data.id, kind: "result", end: 8, length: 8, error: 0,
  us: "1", maxPos: 8, memoBytes: 32768, astTruncated: false, tree: "text [0..8] \"mi klama\"" } });
assert.equal(elements.tree.textContent, 'text [0..8] "mi klama"');
elements.inp.value = "mi dlama";
elements.inp.handlers.input();
fire(150);
fourth.onmessage({ data: { id: fourth.data.id, kind: "result", end: -1, length: 8, error: 0,
  us: "1", maxPos: 8, memoBytes: 32768 } });
assert.match(elements.status.textContent, /^INVALID/);
assert.equal(elements.tree.textContent, "");
assert.equal(timers.size, 0);
console.log("Wasm worker protocol and UI scheduling regressions passed");

// Playground protocol (`op` messages) against the same real Wasm, with a page-compiled module.
{
  const posted = [];
  const pg = { postMessage: (value, transfer) => posted.push({ value, transfer }) };
  vm.runInNewContext(source, {
    self: pg, WebAssembly, Uint8Array, Uint32Array, TextDecoder, performance,
    fetch: async () => { throw new Error("a page-provided module must not be fetched"); },
  });
  const module = await WebAssembly.compile(wasm);
  const call = async (data) => { await pg.onmessage({ data }); return posted.pop(); };
  let { value } = await call({ op: "init", id: 0, module });
  assert.equal(value.kind, "info");
  assert.equal(value.cap, 256 * 1024);
  assert.equal(value.names.length, 187);
  assert.ok(value.names.includes("KOhA"));
  let reply = await call({ op: "analyze", id: 1, bytes: encoder.encode("mi klama"), rule: 0 });
  assert.equal(reply.value.kind, "analysis");
  assert.equal(reply.value.end, 8);
  assert.equal(reply.value.astEnd, 8);
  assert.equal(reply.value.astTruncated, false);
  // The tape is a transferable copy of the Wasm (rule_id << 1 | exit, pos) events.
  const tape = reply.value.tape;
  assert.ok(tape instanceof Uint32Array);
  assert.ok(reply.transfer.length === 1 && reply.transfer[0] === tape.buffer);
  // Its own buffer: Wasm memory itself cannot be transferred (detached).
  assert.equal(tape.buffer.byteLength, tape.byteLength);
  assert.equal(value.names[tape[0] >>> 1], "text");
  assert.deepEqual([tape[0] & 1, tape[1], tape[tape.length - 2] & 1, tape[tape.length - 1]], [0, 0, 1, 8]);
  reply = await call({ op: "analyze", id: 2, bytes: encoder.encode("mi dlama"), rule: 0 });
  assert.equal(reply.value.end, -1);
  assert.equal(reply.value.tape, undefined);
  assert.equal(reply.transfer.length, 0);
  reply = await call({ op: "analyze", id: 3, bytes: encoder.encode("mi klama" + " .i mi klama".repeat(600)), rule: 0 });
  assert.equal(reply.value.astTruncated, true);
  reply = await call({ op: "analyze", id: 4, bytes: new Uint8Array(256 * 1024 + 1), rule: 0 });
  assert.equal(reply.value.kind, "capacity");
  const deep = "lu ".repeat(200) + "mi" + " li'u".repeat(200);
  reply = await call({ op: "batch", id: 5, rule: 0, lines: ["mi klama", "mi dlama", deep].map((l) => encoder.encode(l))
    .concat([new Uint8Array(256 * 1024 + 1)]) });
  assert.equal(reply.value.kind, "batch");
  assert.deepEqual(reply.value.rows.map((r) => r.capacity ? "cap" : r.error ? "limit" : r.end === r.length ? "ok" : "bad"),
    ["ok", "bad", "limit", "cap"]);
  reply = await call({ op: "bench", id: 6, rule: 0, iterations: 2, bytes: encoder.encode("mi klama le zarci") });
  assert.equal(reply.value.kind, "bench");
  assert.equal(reply.value.ok, true);
  reply = await call({ op: "nope", id: 7 });
  assert.equal(reply.value.kind, "error");
  assert.equal(reply.value.id, 7);
  // The instance is rebuilt from the module (not fetched) after an error.
  assert.equal((await call({ op: "analyze", id: 8, bytes: encoder.encode("mi klama"), rule: 0 })).value.end, 8);
}

// Playground ParserClient: cancellation, watchdog, stale replies and respawn with fake timers.
{
  const page = await readFile(new URL("../web/playground.html", import.meta.url), "utf8");
  const start = page.indexOf("      function spawnWorker() {");
  const end = page.indexOf("      function escapeHtml(s) {");
  assert.ok(start > 0 && end > start);
  const fakes = [];
  const timers = new Map();
  let nextTimer = 0;
  class Fake {
    constructor(url) { this.url = url; this.posts = []; fakes.push(this); }
    postMessage(data) { this.posts.push(data); }
    terminate() { this.terminated = true; }
    reply(data) { this.onmessage({ data }); }
  }
  const ctx = {
    WORKER_SRC: "__LOJBAN_WORKER_SRC__", Worker: Fake, workerUrl: null, Error, Object, Promise,
    setTimeout(callback, delay) { timers.set(++nextTimer, { callback, delay }); return nextTimer; },
    clearTimeout(id) { timers.delete(id); },
  };
  vm.runInNewContext(page.slice(start, end) + "\nthis.ParserClient = ParserClient;", ctx);
  const client = new ctx.ParserClient("MODULE");
  const settled = (promise) => promise.then((v) => ({ v }), (e) => ({ e }));
  const flush = () => new Promise((resolve) => setImmediate(resolve));

  let p1 = settled(client.request("analyze", { bytes: 1 }, [], 500));
  const w1 = fakes[0];
  assert.equal(w1.url, "parser-worker.js");
  assert.deepEqual(w1.posts.map((m) => [m.op, m.id]), [["init", 0], ["analyze", 1]]);
  assert.equal(w1.posts[0].module, "MODULE");
  w1.reply({ id: 0, kind: "info" });       // init reply is never a request result
  w1.reply({ id: 99, kind: "analysis" });  // unknown id
  await flush();
  assert.equal(client.busy, true);
  w1.reply({ id: 1, kind: "analysis", end: 3 });
  assert.equal((await p1).v.end, 3);
  assert.equal(timers.size, 0);
  assert.equal(client.busy, false);

  // A new request supersedes a running one: rejected as cancelled, Worker terminated and respawned.
  p1 = settled(client.request("analyze", {}, [], 500));
  const p2 = settled(client.request("analyze", {}, [], 500));
  assert.equal((await p1).e.cancelled, true);
  assert.equal(w1.terminated, true);
  const w2 = fakes[1];
  assert.deepEqual(w2.posts.map((m) => m.op), ["init", "analyze"]);
  w1.reply({ id: 3, kind: "analysis" });   // late reply from the terminated Worker
  await flush();
  assert.equal(client.busy, true);
  w2.reply({ id: 3, kind: "analysis", end: 7 });
  assert.equal((await p2).v.end, 7);

  // Watchdog: terminate, reject as timeout, then a fresh Worker on the next request.
  const p3 = settled(client.request("batch", {}, [], 30000));
  const [timerId, timer] = [...timers][0];
  assert.equal(timer.delay, 30000);
  timers.delete(timerId);
  timer.callback();
  assert.equal((await p3).e.timeout, true);
  assert.equal(w2.terminated, true);
  const p4 = settled(client.request("analyze", {}, [], 500));
  const w3 = fakes[2];
  w3.reply({ id: 5, kind: "error", message: "trap" }); // Wasm error: reject, keep the Worker
  assert.equal((await p4).e.message, "trap");
  assert.equal(w3.terminated, undefined);
  const p5 = settled(client.request("analyze", {}, [], 500));
  let prevented = false;
  w3.onerror({ message: "boom", preventDefault() { prevented = true; } });
  assert.match((await p5).e.message, /boom/);
  assert.equal(prevented, true);
  assert.equal(w3.terminated, true);
  assert.equal(client.cancel(), false);
  assert.equal(timers.size, 0);
}
console.log("Playground Worker protocol and ParserClient regressions passed");
