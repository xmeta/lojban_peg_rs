// Wasm runner for scripts/regression_bench.py (#51), same output as native.rs.
// node --no-liftoff wasm.mjs FILE MODE CALLS WARMUP < input
import {readFileSync} from "node:fs";
import {strict as assert} from "node:assert";

const [path, mode, callsArg, warmupArg] = process.argv.slice(2);
const calls = Number(callsArg);
const warmup = Number(warmupArg);
const {instance} = await WebAssembly.instantiate(readFileSync(path));
const e = instance.exports;
const input = readFileSync(0);
assert.ok(input.length <= e.input_cap());
new Uint8Array(e.memory.buffer, e.input_ptr(), input.length).set(input);
const parse = mode === "ast" ? e.parse_ast : e.parse;
const expected = parse(input.length, 0);
const work = e.work_used();
for (let i = 0; i < warmup; i++) assert.equal(parse(input.length, 0), expected);
const elapsed = [];
for (let i = 0; i < calls; i++) {
    const start = process.hrtime.bigint();
    const end = parse(input.length, 0);
    elapsed.push(Number(process.hrtime.bigint() - start));
    assert.equal(end, expected);
}
assert.equal(e.work_used(), work);
const errors = {0: "none", 1: "input_too_long", 2: "recursion_limit", 4: "work_budget"};
console.log(JSON.stringify({
    elapsed_ns: elapsed, end: expected, error: errors[e.parse_error()] ?? "other",
    work: Number(work), max_pos: e.max_pos(), truncated: Boolean(e.ast_truncated()),
    ast: Array.from(new Uint32Array(e.memory.buffer, e.ast_ptr(), e.ast_len())),
    memo_bytes: e.memo_bytes(), memory_bytes: e.memory.buffer.byteLength,
}));
