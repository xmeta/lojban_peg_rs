// One synchronous Wasm instance per Worker; the UI can terminate it on timeout.
// Shared by web/index.html (default protocol, no `op`) and web/playground.html
// (`op` protocol below). The single-file playground embeds this source verbatim.
const wasmUrl = "../target/wasm32-unknown-unknown/release/lojban_peg_rs.wasm";
// Per-node source excerpts are capped so a large AST cannot build a huge string.
const EXCERPT_BYTES = 48;
const decoder = new TextDecoder();
let wasmModule;
let instancePromise;
let ruleNames;
async function load() {
  if (wasmModule) return (await WebAssembly.instantiate(wasmModule)).exports;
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

// `cause` names of the public contract (docs/DIAGNOSTICS.md), by the number that `diagnose` returns.
const CAUSES = [null, "not_a_word", "open_quote", "unexpected"];

function copyInput(exp, bytes) {
  new Uint8Array(exp.memory.buffer, exp.input_ptr(), bytes.length).set(bytes);
}

// Why `lojban_text` rejected the input in the input buffer, or null (accepted, or a resource limit).
function diagnosis(exp, length) {
  const cause = CAUSES[exp.diagnose(length)];
  if (!cause) return null;
  const [start, end, readTo] = new Int32Array(exp.memory.buffer, exp.diagnosis_ptr(), 3);
  return { cause, start, end, read_to: readTo };
}

// Playground operations. Each returns [message, transferList].
const OPS = {
  info(exp) {
    return [{ kind: "info", names: names(exp), cap: exp.input_cap(), memoBytes: exp.memo_bytes() }, []];
  },
  // Recognizer timing, then (only for a full match) the AST event tape.
  analyze(exp, { bytes, rule }) {
    const cap = exp.input_cap();
    if (bytes.length > cap) return [{ kind: "capacity", length: bytes.length, cap }, []];
    copyInput(exp, bytes);
    const t0 = performance.now();
    const end = exp.parse(bytes.length, rule);
    const us = (performance.now() - t0) * 1000;
    const message = { kind: "analysis", end, length: bytes.length, us, error: exp.parse_error(), maxPos: exp.max_pos() };
    if (message.error === 0 && end === bytes.length && bytes.length > 0) {
      message.astEnd = exp.parse_ast(bytes.length, rule);
      message.astError = exp.parse_error();
      message.astTruncated = exp.ast_truncated() !== 0;
      // Copy out of Wasm memory so the buffer can be transferred, not cloned.
      message.tape = new Uint32Array(exp.memory.buffer, exp.ast_ptr(), exp.ast_len()).slice();
    } else if (message.error === 0 && end !== bytes.length && rule === 0) {
      message.diagnosis = diagnosis(exp, bytes.length);
    }
    return [message, message.tape ? [message.tape.buffer] : []];
  },
  batch(exp, { lines, rule }) {
    const cap = exp.input_cap();
    const rows = lines.map((bytes) => {
      if (bytes.length > cap) return { capacity: true, length: bytes.length };
      copyInput(exp, bytes);
      const t0 = performance.now();
      const end = exp.parse(bytes.length, rule);
      const us = (performance.now() - t0) * 1000;
      return { end, length: bytes.length, us, error: exp.parse_error(), maxPos: exp.max_pos() };
    });
    return [{ kind: "batch", cap, rows }, []];
  },
  bench(exp, { bytes, rule, iterations }) {
    const cap = exp.input_cap();
    if (bytes.length > cap) return [{ kind: "capacity", length: bytes.length, cap }, []];
    copyInput(exp, bytes);
    exp.parse(bytes.length, rule);
    let end = -1;
    const t0 = performance.now();
    for (let i = 0; i < iterations; i++) end = exp.parse(bytes.length, rule);
    const avgMs = (performance.now() - t0) / iterations;
    return [{ kind: "bench", ok: end === bytes.length && exp.parse_error() === 0, length: bytes.length,
      avgMs, memoBytes: exp.memo_bytes() }, []];
  },
};

self.onmessage = async ({ data }) => {
  const { id, bytes, rule } = data;
  try {
    if (data.op === "init") {
      // A compiled module from the page: no fetch, works for file:// and Blob Workers.
      wasmModule = data.module;
      instancePromise = undefined;
      ruleNames = undefined;
    }
    instancePromise ??= load();
    const exp = await instancePromise;
    if (data.op !== undefined) {
      const op = data.op === "init" ? OPS.info : OPS[data.op];
      if (!op) throw new Error("unknown op " + data.op);
      const [message, transfer] = op(exp, data);
      message.id = id;
      self.postMessage(message, transfer);
      return;
    }
    const cap = exp.input_cap();
    if (bytes.length > cap) {
      self.postMessage({ id, kind: "capacity", length: bytes.length, cap });
      return;
    }
    copyInput(exp, bytes);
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
