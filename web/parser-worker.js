// One synchronous Wasm instance per Worker; the UI can terminate it on timeout.
const wasmUrl = "../target/wasm32-unknown-unknown/release/lojban_peg_rs.wasm";
let instancePromise;
async function load() {
  const response = await fetch(wasmUrl);
  if (!response.ok) throw new Error("HTTP " + response.status);
  const { instance } = await WebAssembly.instantiate(await response.arrayBuffer());
  return instance.exports;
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
    const end = exp.parse(bytes.length, rule);
    const us = ((performance.now() - t0) * 1000).toFixed(1);
    self.postMessage({ id, kind: "result", end, length: bytes.length, us,
      error: exp.parse_error(), maxPos: exp.max_pos(), memoBytes: exp.memo_bytes() });
  } catch (error) {
    // A trapped instance must not be reused.
    instancePromise = undefined;
    self.postMessage({ id, kind: "error", message: String(error) });
  }
};
