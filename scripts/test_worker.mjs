import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import vm from "node:vm";

const wasm = await readFile(new URL("../target/wasm32-unknown-unknown/release/lojban_peg_rs.wasm", import.meta.url));
const source = await readFile(new URL("../web/parser-worker.js", import.meta.url), "utf8");
const results = [];
const self = { postMessage: (value) => results.push(value) };
vm.runInNewContext(source, {
  self, WebAssembly, Uint8Array, performance,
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

// Test the real UI scheduler with deterministic timers and a fake worker.
// This checks cancellation logic without depending on browser timer precision.
const html = await readFile(new URL("../web/index.html", import.meta.url), "utf8");
const script = html.match(/<script>([\s\S]*?)<\/script>/)[1];
const elements = Object.fromEntries(["inp", "rule", "status"].map((key) => [
  key, { value: key === "inp" ? "mi klama" : "0", handlers: {},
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
assert.equal(timers.size, 0);
console.log("Wasm worker protocol and UI scheduling regressions passed");
