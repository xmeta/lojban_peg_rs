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
  key, { value: key === "inp" ? "mi klama" : "0", checked: false, handlers: {},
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
