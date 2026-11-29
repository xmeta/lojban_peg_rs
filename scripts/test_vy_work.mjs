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
