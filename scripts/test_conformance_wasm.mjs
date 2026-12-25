// Wasm ABI conformance on the shared corpus (#46): every case of
// tests/conformance/cases.txt must give the Native results recorded in
// tests/conformance/expected.tsv, except inputs longer than the Wasm input
// buffer, which the ABI rejects with parse_error 1 (docs/CONFORMANCE.md).
// Requires a built wasm32-unknown-unknown library and Node.js (test only).
//   node scripts/test_conformance_wasm.mjs [path/to/lojban_peg_rs.wasm]
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { ROOT, RULES, cases } from './conformance_corpus.mjs';

const path = process.argv[2] ?? 'target/wasm32-unknown-unknown/release/lojban_peg_rs.wasm';
const { instance } = await WebAssembly.instantiate(readFileSync(path));
const e = instance.exports;
const ERRORS = { '-': 0, InputTooLong: 1, RecursionLimit: 2, WorkBudget: 4 };

function fnv1a64(words) {
  let hash = 0xcbf29ce484222325n;
  const bytes = new Uint8Array(words.buffer, words.byteOffset, words.byteLength);
  for (const b of bytes) hash = BigInt.asUintN(64, (hash ^ BigInt(b)) * 0x100000001b3n);
  return hash.toString(16).padStart(16, '0');
}

const all = cases();
const rows = readFileSync(ROOT + 'tests/conformance/expected.tsv', 'utf8').split('\n')
  .filter((l) => l && !l.startsWith('#') && !l.startsWith('line\t'));
assert.equal(rows.length, all.length, 'expected.tsv is out of date; regenerate it');
const cap = e.input_cap();
assert.equal(cap, 256 * 1024);

function run(c, ast) {
  // The buffer may hold fewer bytes than c.bytes; the length still says what to parse.
  const n = Math.min(c.bytes.length, cap);
  new Uint8Array(e.memory.buffer, e.input_ptr(), n).set(c.bytes.subarray(0, n));
  const end = ast ? e.parse_ast(c.bytes.length, c.id) : e.parse(c.bytes.length, c.id);
  const words = new Uint32Array(e.memory.buffer, e.ast_ptr(), e.ast_len());
  return { end, maxPos: e.max_pos(), error: e.parse_error(), truncated: e.ast_truncated(),
           astLen: e.ast_len(), hash: fnv1a64(words.slice()), work: String(e.work_used()) };
}

const failures = [];
let tooLong = 0;
all.forEach((c, i) => {
  const f = rows[i].split('\t');
  const label = `cases.txt:${c.line} ${RULES[c.id]} (${c.bytes.length} bytes)`;
  assert.equal(f.slice(0, 3).join('\t'), `${c.line}\t${RULES[c.id]}\t${c.bytes.length}`,
    'expected.tsv is out of date; regenerate it');
  const plain = run(c, false);
  const ast = run(c, true);
  let want;
  if (c.bytes.length > cap) {
    // Over the Wasm buffer: rejected before parsing, observable state cleared.
    tooLong++;
    const rejected = { end: -1, maxPos: 0, error: 1, truncated: 0, astLen: 0, hash: fnv1a64(new Uint32Array(0)), work: '0' };
    want = [rejected, rejected];
  } else {
    want = [
      { end: +f[3], maxPos: +f[4], error: ERRORS[f[5]], truncated: 0, astLen: 0, hash: fnv1a64(new Uint32Array(0)), work: f[12] },
      { end: +f[6], maxPos: +f[7], error: ERRORS[f[8]], truncated: +f[9], astLen: +f[10], hash: f[11], work: f[13] },
    ];
  }
  for (const [mode, got, exp] of [['parse', plain, want[0]], ['parse_ast', ast, want[1]]]) {
    try { assert.deepEqual(got, exp); } catch { failures.push(`${label} ${mode}: ${JSON.stringify(got)} expected ${JSON.stringify(exp)}`); }
  }
});
assert.ok(tooLong > 0, 'the corpus must cross the Wasm input buffer boundary');

// Work budget (#45): the Native count is enough, one less is parse_error 4 with
// no AST, 0 restores the unlimited default, and the next parse is unaffected.
let budgetChecked = 0;
all.forEach((c, i) => {
  if (c.bytes.length > cap || budgetChecked >= 200) return;
  const f = rows[i].split('\t');
  const label = `cases.txt:${c.line} ${RULES[c.id]} (${c.bytes.length} bytes)`;
  for (const [ast, work, limit] of [[false, BigInt(f[12]), f[5]], [true, BigInt(f[13]), f[8]]]) {
    const free = run(c, ast);
    e.set_work_budget(work);
    const exact = run(c, ast);
    if (work > 1n) {
      e.set_work_budget(work - 1n);
      const short = run(c, ast);
      const want = limit === 'RecursionLimit' ? short.error : 4;
      if (short.end !== -1 || short.error !== want || short.astLen !== 0 || short.work !== String(work)) {
        failures.push(`${label} ast=${ast} budget-1: ${JSON.stringify(short)}`);
      }
    }
    e.set_work_budget(0n);
    const again = run(c, ast);
    try { assert.deepEqual([exact, again], [free, free]); } catch { failures.push(`${label} ast=${ast} budget: ${JSON.stringify([exact, again, free])}`); }
  }
  budgetChecked++;
});
if (failures.length) {
  console.error(failures.slice(0, 20).join('\n'));
  throw new Error(`${failures.length} Wasm differences from the Native results`);
}
console.log(`wasm conformance: ${all.length} cases, ${tooLong} over the input buffer, ${budgetChecked} work-budget boundaries, 0 differences (${path})`);
