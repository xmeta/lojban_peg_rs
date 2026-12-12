import {readFileSync} from "node:fs";
import {strict as assert} from "node:assert";
import {createHash} from "node:crypto";

const [originalPath, probePath, topArg] = process.argv.slice(2);
const top = Number(topArg);
const original = readFileSync(originalPath);
const probe = readFileSync(probePath);
assert.ok(WebAssembly.validate(original) && WebAssembly.validate(probe));
const a = (await WebAssembly.instantiate(original)).instance.exports;
const b = (await WebAssembly.instantiate(probe)).instance.exports;
assert.equal(b.probe_sp.value, top);
assert.equal(b.probe_min_sp.value, top);
assert.equal(b.probe_min_access.value, top);
assert.equal(a.memory.buffer.byteLength, b.memory.buffer.byteLength);
assert.equal(a.memo_bytes(), b.memo_bytes());

function run(e, input, rule, mode) {
    assert.ok(input.length <= e.input_cap());
    new Uint8Array(e.memory.buffer, e.input_ptr(), input.length).set(input);
    const parse = mode === "ast" ? e.parse_ast : e.parse;
    const measured = e === b;
    if (measured) {
        assert.equal(e.probe_sp.value, top);
        e.probe_count.value = 0n;
        e.probe_min_sp.value = top;
        e.probe_min_access.value = top;
    }
    const end = parse(input.length, rule);
    let resources;
    if (measured) {
        const count = e.probe_count.value;
        const min = e.probe_min_sp.value;
        const access = e.probe_min_access.value;
        assert.ok(access >= 0 && access <= top);
        assert.ok(count > 0n && count <= BigInt(Number.MAX_SAFE_INTEGER));
        assert.ok(min >= 0 && min <= top);
        assert.equal(e.probe_sp.value, top);
        resources = {instructions: Number(count), linear_stack_bytes: top - min, stack_region_access_bytes: top - access,
            combined_stack_region_bytes: top - Math.min(min, access)};
    }
    const words = Array.from(new Uint32Array(e.memory.buffer, e.ast_ptr(), e.ast_len()));
    const bytes = Buffer.alloc(words.length * 4);
    words.forEach((v, i) => bytes.writeUInt32LE(v, 4*i));
    const error = e.parse_error();
    const semantic = {
        end, error, max_pos: e.max_pos(), truncated: Boolean(e.ast_truncated()),
        accepted: end === input.length && error === 0,
        ast: {words: words.length, sha256_le: createHash("sha256").update(bytes).digest("hex")},
    };
    return {semantic, resources};
}
const requests = JSON.parse(readFileSync(0, "utf8"));
const rows = [];
for (const req of requests) {
    assert.ok(Number.isInteger(req.rule) && req.rule >= 0 && req.rule <= 6);
    assert.ok(req.mode === "parse" || req.mode === "ast");
    assert.match(req.input_hex, /^(?:[0-9a-f]{2})*$/);
    const input = Buffer.from(req.input_hex, "hex");
    const runs = [];
    for (let i = 0; i < 3; i++) {
        const ref = run(a, input, req.rule, req.mode);
        const actual = run(b, input, req.rule, req.mode);
        assert.deepEqual(actual.semantic, ref.semantic);
        runs.push({...actual.resources, semantic: actual.semantic});
    }
    rows.push({...req, runs});
}
console.log(JSON.stringify({stack_top: top, memory_bytes: a.memory.buffer.byteLength,
    memo_bytes: a.memo_bytes(), rows}));
