// Wasm ABI conformance on the shared corpus (#46): every case of
// tests/conformance/cases.txt must give the Native results recorded in
// tests/conformance/expected.tsv, except inputs longer than the Wasm input
// buffer, which the ABI rejects with parse_error 1 (docs/CONFORMANCE.md).
// Requires a built wasm32-unknown-unknown library and Node.js (test only).
//   node scripts/test_conformance_wasm.mjs [path/to/lojban_peg_rs.wasm]
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';

// Corpus paths are relative to the repository root, wherever this runs from.
const ROOT = fileURLToPath(new URL('..', import.meta.url));

const path = process.argv[2] ?? 'target/wasm32-unknown-unknown/release/lojban_peg_rs.wasm';
const { instance } = await WebAssembly.instantiate(readFileSync(path));
const e = instance.exports;
const RULES = ['lojban_text', 'lujvo', 'fuhivla', 'gismu', 'BRIVLA', 'CMEVLA', 'CMAVO'];
const ERRORS = { '-': 0, InputTooLong: 1, RecursionLimit: 2, WorkBudget: 4 };

// Same reader as tests/support/conformance.rs.
function unescape(text, line) {
  const src = Buffer.from(text, 'utf8');
  const out = [];
  let group = null;
  for (let i = 0; i < src.length;) {
    if (src[i] !== 0x5c) { out.push(src[i++]); continue; }
    const next = String.fromCharCode(src[i + 1]);
    i += 2;
    if (next === '\\') out.push(0x5c);
    else if (next === 't') out.push(9);
    else if (next === 'n') out.push(10);
    else if (next === 'r') out.push(13);
    else if (next === 'x') { out.push(parseInt(src.subarray(i, i + 2).toString(), 16)); i += 2; }
    else if (next === '(') { assert.equal(group, null, `line ${line}: nested \\(`); group = out.length; }
    else if (next === ')') {
      assert.notEqual(group, null, `line ${line}: \\) without \\(`);
      assert.equal(src[i], 0x2a, `line ${line}: \\) must be followed by *N`);
      const digits = /^\d+/.exec(src.subarray(i + 1, i + 12).toString())[0];
      i += 1 + digits.length;
      const unit = out.splice(group);
      for (let k = 0; k < Number(digits); k++) for (const b of unit) out.push(b);
      group = null;
    } else throw new Error(`line ${line}: unknown escape \\${next}`);
  }
  assert.equal(group, null, `line ${line}: unclosed \\(`);
  return Uint8Array.from(out);
}

function cases() {
  const result = [];
  readFileSync(ROOT + 'tests/conformance/cases.txt', 'utf8').split('\n').forEach((line0, index) => {
    // Like Rust's str::lines(): a CR before the newline is not part of the line.
    const raw = line0.endsWith('\r') ? line0.slice(0, -1) : line0;
    const line = index + 1;
    if (raw === '' || raw.startsWith('#')) return;
    const tab = raw.indexOf('\t');
    assert.ok(tab >= 0, `line ${line}: expected RULES<TAB>INPUT`);
    const names = raw.slice(0, tab) === '*' ? RULES : raw.slice(0, tab).split(',');
    const ids = names.map((n) => {
      const id = RULES.findIndex((r) => r.toLowerCase() === n.toLowerCase());
      assert.ok(id >= 0, `line ${line}: rule ${n}`);
      return id;
    });
    const input = raw.slice(tab + 1);
    let inputs;
    if (input.startsWith('@file:')) {
      const data = readFileSync(ROOT + input.slice(6));
      inputs = [];
      let start = 0;
      for (let i = 0; i <= data.length; i++) {
        if (i === data.length || data[i] === 0x1e) { inputs.push(data.subarray(start, i)); start = i + 1; }
      }
    } else inputs = [unescape(input, line)];
    for (const bytes of inputs) for (const id of ids) result.push({ line, id, bytes });
  });
  return result;
}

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
