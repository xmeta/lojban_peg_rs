// One synchronous Wasm instance per Worker; the UI can terminate it on timeout.
const wasmUrl = "../target/wasm32-unknown-unknown/release/lojban_peg_rs.wasm";
// Per-node source excerpts are capped so a large AST cannot build a huge string.
const EXCERPT_BYTES = 48;
const decoder = new TextDecoder();
let instancePromise;
let ruleNames;
async function load() {
  const response = await fetch(wasmUrl);
  if (!response.ok) throw new Error("HTTP " + response.status);
  const { instance } = await WebAssembly.instantiate(await response.arrayBuffer());
  return instance.exports;
}

function names(exp) {
  if (ruleNames) return ruleNames;
  ruleNames = [];
  for (let id = 0; id < exp.ast_rule_count(); id++) {
    ruleNames.push(decoder.decode(new Uint8Array(exp.memory.buffer, exp.ast_rule_name_ptr(id), exp.ast_rule_name_len(id))));
  }
  return ruleNames;
}

// Render (rule_id << 1 | exit, pos) pairs as an indented pre-order tree.
function renderTree(exp, bytes) {
  const table = names(exp);
  const events = new Uint32Array(exp.memory.buffer, exp.ast_ptr(), exp.ast_len());
  const nodes = [];
  const stack = [];
  for (let i = 0; i < events.length; i += 2) {
    if (events[i] & 1) {
      nodes[stack.pop()].end = events[i + 1];
    } else {
      stack.push(nodes.length);
      nodes.push({ id: events[i] >>> 1, start: events[i + 1], end: events[i + 1], depth: stack.length - 1 });
    }
  }
  return nodes.map(({ id, start, end, depth }) => {
    const clipped = end - start > EXCERPT_BYTES;
    const text = decoder.decode(bytes.subarray(start, clipped ? start + EXCERPT_BYTES : end)).trimEnd();
    return "  ".repeat(depth) + (table[id] ?? "?") + " [" + start + ".." + end + "] " + JSON.stringify(text) + (clipped ? "…" : "");
  }).join("\n");
}

self.onmessage = async ({ data }) => {
  const { id, bytes, rule } = data;
  try {
    instancePromise ??= load();
    const exp = await instancePromise;
    const cap = exp.input_cap();
    if (bytes.length > cap) {
      self.postMessage({ id, kind: "capacity", length: bytes.length, cap });
      return;
    }
    new Uint8Array(exp.memory.buffer, exp.input_ptr(), bytes.length).set(bytes);
    const t0 = performance.now();
    const end = data.ast ? exp.parse_ast(bytes.length, rule) : exp.parse(bytes.length, rule);
    const us = ((performance.now() - t0) * 1000).toFixed(1);
    const message = { id, kind: "result", end, length: bytes.length, us,
      error: exp.parse_error(), maxPos: exp.max_pos(), memoBytes: exp.memo_bytes() };
    if (data.ast && end === bytes.length && message.error === 0) {
      message.astTruncated = exp.ast_truncated() !== 0;
      message.tree = message.astTruncated ? "" : renderTree(exp, bytes);
    }
    self.postMessage(message);
  } catch (error) {
    // A trapped instance must not be reused.
    instancePromise = undefined;
    ruleNames = undefined;
    self.postMessage({ id, kind: "error", message: String(error) });
  }
};
