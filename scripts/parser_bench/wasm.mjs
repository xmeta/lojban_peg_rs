import {readFileSync} from "node:fs";
import {strict as assert} from "node:assert";

const [path, mode, batchArg, samplesArg, ruleArg = "0"] = process.argv.slice(2);
const batch = Number(batchArg);
const samples = Number(samplesArg);
const {instance} = await WebAssembly.instantiate(readFileSync(path));
const e = instance.exports;
const input = readFileSync(0);
assert.ok(input.length <= e.input_cap());
new Uint8Array(e.memory.buffer, e.input_ptr(), input.length).set(input);
const parse = mode === "ast" ? e.parse_ast : e.parse;
const rule = Number(ruleArg);
assert.ok(Number.isInteger(rule) && rule >= 0 && rule < 7);
const expected = parse(input.length, rule);
const elapsed = [];
for (let sample = 0; sample < samples + 3; sample++) {
    const start = process.hrtime.bigint();
    for (let i = 0; i < batch; i++) {
        assert.equal(parse(input.length, rule), expected);
    }
    if (sample >= 3) elapsed.push(Number(process.hrtime.bigint() - start));
}
console.log(JSON.stringify({
    elapsed_ns: elapsed, end: expected, error: e.parse_error(), max_pos: e.max_pos(),
    truncated: Boolean(e.ast_truncated()),
    ast: Array.from(new Uint32Array(e.memory.buffer, e.ast_ptr(), e.ast_len())),
    memo_bytes: e.memo_bytes(), memory_bytes: e.memory.buffer.byteLength,
}));
