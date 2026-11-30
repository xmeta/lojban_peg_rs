import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
const path = process.argv[2] ?? "target/audit-work/wasm32-unknown-unknown/release/lojban_peg_rs.wasm";
const { instance } = await WebAssembly.instantiate(await readFile(path));
const e = instance.exports;
const enc = new TextEncoder();
for (const n of [1024, 4096, 16384, 65536, 262144]) {
  for (const pattern of ["y", "aiy", "yya"]) {
    const input = enc.encode(pattern.repeat(Math.ceil(n / pattern.length)).slice(0, n));
    for (const rule of [0, 6]) {
      const results = [];
      for (const parse of [e.parse, e.parse_ast]) {
        new Uint8Array(e.memory.buffer, e.input_ptr(), n).set(input);
        const end = parse(n, rule);
        const error = e.parse_error();
        const work = e.audit_vy_work();
        const builds = e.audit_vy_builds();
        assert.ok(work > 0n && work <= 1024n * BigInt(n) + 4096n,
          `n=${n} pattern=${pattern} rule=${rule} work=${work}`);
        assert.ok(builds <= 1n);
        if (pattern !== "y") assert.equal(builds, 1n);
        if (pattern === "y" && rule === 6) {
          assert.equal(end, n);
          assert.equal(error, 0);
        }
        results.push([end, error]);
        console.log(`vowel work n=${n} pattern=${pattern} rule=${rule}: ${work}`);
      }
      assert.deepEqual(results[0], results[1]);
    }
  }
}
console.log("Wasm deterministic vowel work budgets passed");

const publicCases = (await readFile(new URL("./vy_public_cases.txt", import.meta.url), "utf8")).trimEnd().split("\n");
const reference = process.argv[3] ? JSON.parse(await readFile(process.argv[3], "utf8")) : null;
if (reference) assert.equal(reference.length, publicCases.length);
let witnesses = 0;
for (const [index, text] of publicCases.entries()) {
  const input = enc.encode(text);
  const results = [];
  for (const parse of [e.parse, e.parse_ast]) {
    new Uint8Array(e.memory.buffer, e.input_ptr(), input.length).set(input);
    const end = parse(input.length, 0);
    const error = e.parse_error();
    assert.ok(e.audit_vy_work() <= 1024n * BigInt(input.length) + 4096n);
    results.push([end, error, e.audit_vy_promoted()]);
  }
  assert.deepEqual(results[0].slice(0, 2), results[1].slice(0, 2));
  if (reference) {
    const expected = reference[index];
    assert.equal(expected.hex, Buffer.from(input).toString("hex"));
    assert.equal(expected.rule, 0);
    assert.deepEqual(results[0].slice(0, 2), expected.plain);
    assert.deepEqual(results[1].slice(0, 2), expected.ast);
    assert.equal(e.ast_truncated(), expected.truncated);
    assert.deepEqual(Array.from(new Uint32Array(e.memory.buffer, e.ast_ptr(), e.ast_len())), expected.events);
  }
  if (results.every(([end, error, promoted]) => end === input.length && error === 0 && promoted === 1)) {
    const ast = new Uint32Array(e.memory.buffer, e.ast_ptr(), e.ast_len());
    assert.ok(ast.length >= 4);
    assert.equal(e.ast_truncated(), 0);
    assert.deepEqual(Array.from(ast.slice(0, 2)), [180 << 1, 0]);
    assert.deepEqual(Array.from(ast.slice(-2)), [(180 << 1) | 1, input.length]);
    witnesses++;
  }
  console.log("public multi-run", input.length, results);
}
assert.ok(witnesses > 0, "no fully consumed Wasm public promotion witness");
console.log("Wasm public multi-run promotion witnesses:", witnesses);
