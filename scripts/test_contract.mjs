// Public contract of the AST, the JSON output and the Wasm ABI (#49, docs/PUBLIC_CONTRACT.md):
// - the rule ids and the Wasm exports are the recorded ones;
// - every event tape is well formed (balanced, nested, ordered);
// - `lojban-parse --json` prints the recorded documents, and on the shared corpus prints
//   exactly what the Wasm ABI gives for the same input, in both modes;
// - every document satisfies docs/parse-result-v1.schema.json.
// Requires the release CLI and a wasm32-unknown-unknown library (test only).
//   node scripts/test_contract.mjs [path/to/lojban_peg_rs.wasm]
// CONTRACT_BLESS=1 rewrites the recorded documents from the CLI; review the difference.
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { readFileSync, writeFileSync } from 'node:fs';
import { ROOT, RULES, cases } from './conformance_corpus.mjs';

const wasmPath = process.argv[2] ?? ROOT + 'target/wasm32-unknown-unknown/release/lojban_peg_rs.wasm';
const CLI = ROOT + 'target/release/lojban-parse' + (process.platform === 'win32' ? '.exe' : '');
const read = (path) => readFileSync(ROOT + path, 'utf8');
const { module, instance } = await WebAssembly.instantiate(readFileSync(wasmPath));
const e = instance.exports;

// --- Wasm exports: name to parameter count -----------------------------------------------
const EXPORTS = { ast_len: 0, ast_ptr: 0, ast_rule_count: 0, ast_rule_name_len: 1, ast_rule_name_ptr: 1,
  ast_truncated: 0, diagnose: 1, diagnosis_ptr: 0, input_cap: 0, input_ptr: 0, max_pos: 0, memo_bytes: 0, parse: 2, parse_ast: 2,
  parse_error: 0, set_mode: 1, set_work_budget: 1, work_used: 0 };
const functions = WebAssembly.Module.exports(module).filter((x) => x.kind === 'function').map((x) => x.name);
assert.deepEqual(Object.fromEntries(functions.sort().map((name) => [name, e[name].length])), EXPORTS);
assert.ok(e.memory instanceof WebAssembly.Memory);
// The parameter count does not show the result type: the work count is 64-bit, the others 32-bit.
for (const name of functions.filter((n) => EXPORTS[n] === 0)) {
  assert.equal(typeof e[name](), name === 'work_used' ? 'bigint' : 'number', name);
}
assert.equal(e.set_work_budget(0n), undefined);
assert.deepEqual([e.parse(0, 7), e.parse_error()], [-1, 3]);
assert.deepEqual([e.parse(-1, 0), e.parse_error()], [-1, 1]);
for (const id of [-1, e.ast_rule_count()]) {
  assert.deepEqual([e.ast_rule_name_ptr(id), e.ast_rule_name_len(id)], [0, -1]);
}

// --- Rule ids ----------------------------------------------------------------------------
const recorded = read('tests/contract/ast_rules.tsv').split('\n').filter((l) => l && !l.startsWith('#'));
const names = Array.from({ length: e.ast_rule_count() }, (_, id) => new TextDecoder().decode(
  new Uint8Array(e.memory.buffer, e.ast_rule_name_ptr(id), e.ast_rule_name_len(id))));
assert.deepEqual(names.map((name, id) => `${id}\t${name}`), recorded);

// --- JSON Schema: the keywords that the schema uses, and no others -------------------------
const KEYWORDS = new Set(['$schema', 'title', 'description', 'type', 'required', 'properties',
  'const', 'enum', 'minimum', 'minLength', 'items']);
const typeOf = (v) => v === null ? 'null' : Array.isArray(v) ? 'array'
  : Number.isInteger(v) ? 'integer' : typeof v;
function schemaErrors(schema, value, at = '$') {
  for (const key of Object.keys(schema)) assert.ok(KEYWORDS.has(key), `unsupported schema keyword ${key}`);
  if (schema.type && ![schema.type].flat().includes(typeOf(value))) return [`${at}: type ${typeOf(value)}`];
  const errors = [];
  if ('const' in schema && value !== schema.const) errors.push(`${at}: const`);
  if (schema.enum && !schema.enum.includes(value)) errors.push(`${at}: enum`);
  if (typeof value === 'number' && value < schema.minimum) errors.push(`${at}: minimum`);
  if (typeof value === 'string' && value.length < schema.minLength) errors.push(`${at}: minLength`);
  if (typeOf(value) === 'object') {
    for (const key of schema.required ?? []) if (!(key in value)) errors.push(`${at}: missing ${key}`);
    for (const [key, sub] of Object.entries(schema.properties ?? {})) {
      if (key in value) errors.push(...schemaErrors(sub, value[key], `${at}.${key}`));
    }
  }
  if (Array.isArray(value) && schema.items) {
    value.forEach((item, i) => errors.push(...schemaErrors(schema.items, item, `${at}[${i}]`)));
  }
  return errors;
}
const schema = JSON.parse(read('docs/parse-result-v1.schema.json'));

// Rules without children: the atomic rules of the grammar and the selma'o words.
const ATOMIC = new Set(['any_word', 'CMEVLA', 'gismu', 'lujvo', 'fuhivla', 'zoi_open', 'zoi_word', 'zoi_close']);
const isLeaf = (rule) => ATOMIC.has(rule) || (/^[A-Z]/.test(rule) && !rule.endsWith('_clause'));

// Rules of the format that the schema does not express.
function documentErrors(doc) {
  const errors = schemaErrors(schema, doc);
  if (errors.length) return errors;
  const check = (ok, message) => { if (!ok) errors.push(message); };
  const accepted = doc.result === 'accepted' || doc.result === 'partial';
  check((doc.end !== null) === accepted, 'end only with an accepted prefix');
  check(doc.result !== 'accepted' || doc.end === doc.input_bytes, 'accepted to the end');
  check(doc.result !== 'partial' || doc.end < doc.input_bytes, 'partial before the end');
  check((doc.limit !== null) === (doc.result === 'limit'), 'limit only with result limit');
  check(!doc.ast_truncated || accepted, 'truncated only when accepted');
  check((doc.nodes !== null) === (accepted && !doc.ast_truncated), 'nodes only with a complete tree');
  const lastChildEnd = new Map();
  const open = [];
  (doc.nodes ?? []).forEach((n, i) => {
    check(names.includes(n.rule), `node ${i}: rule`);
    check(n.start <= n.end && n.end <= doc.end, `node ${i}: range`);
    // Pre-order: the parent is on the path to the previous node.
    while (open.length && open.at(-1) !== n.parent) open.pop();
    check(n.parent === null || open.length > 0, `node ${i}: parent`);
    open.push(i);
    check(n.parent === null || !isLeaf(doc.nodes[n.parent]?.rule), `node ${i}: child of a leaf`);
    const parent = n.parent === null ? { start: 0, end: doc.end } : doc.nodes[n.parent];
    check(parent !== undefined && parent.start <= n.start && n.end <= parent.end, `node ${i}: outside its parent`);
    check((lastChildEnd.get(n.parent) ?? 0) <= n.start, `node ${i}: overlaps its sibling`);
    lastChildEnd.set(n.parent, n.end);
  });
  const d = doc.diagnosis ?? null;
  check(d === null || doc.result === 'rejected', 'diagnosis only with a rejected text');
  check(d === null || (d.read_to <= d.start && d.start < d.end && d.end <= doc.input_bytes), 'diagnosis range');
  return errors;
}

// --- The JSON document of one input, from the Wasm ABI -------------------------------------
const LIMITS = { 1: 'input_too_long', 2: 'recursion_limit', 4: 'work_budget' };
function fromWasm(bytes, id, mode) {
  assert.equal(e.set_mode(mode === 'camxes' ? 1 : 0), 1);
  new Uint8Array(e.memory.buffer, e.input_ptr(), bytes.length).set(bytes);
  const end = e.parse_ast(bytes.length, id);
  const limit = LIMITS[e.parse_error()] ?? null;
  const truncated = e.ast_truncated() === 1;
  let nodes = null;
  if (end >= 0 && !truncated) {
    nodes = [];
    const stack = [];
    const events = new Uint32Array(e.memory.buffer, e.ast_ptr(), e.ast_len());
    for (let i = 0; i < events.length; i += 2) {
      const rule = names[events[i] >>> 1];
      if (events[i] & 1) {
        const node = nodes[stack.pop()];
        assert.equal(node.rule, rule, 'the exit event names the open rule');
        node.end = events[i + 1];
      } else {
        const parent = stack.at(-1) ?? null;
        stack.push(nodes.length);
        nodes.push({ rule, start: events[i + 1], end: -1, parent });
      }
    }
    assert.equal(stack.length, 0, 'every enter event has its exit event');
  }
  return { format: 'lojban-peg-parse', version: 1, mode, start_rule: RULES[id], input_bytes: bytes.length,
    result: limit !== null ? 'limit' : end < 0 ? 'rejected' : end === bytes.length ? 'accepted' : 'partial',
    end: end < 0 ? null : end, limit, ast_truncated: truncated, nodes };
}

// --- Diagnosis (docs/DIAGNOSTICS.md): the CLI member from the Wasm ABI -------------------------
const CAUSES = { 1: 'not_a_word', 2: 'open_quote', 3: 'unexpected' };
function diagnosisFromWasm(bytes, mode) {
  assert.equal(e.set_mode(mode === 'camxes' ? 1 : 0), 1);
  new Uint8Array(e.memory.buffer, e.input_ptr(), bytes.length).set(bytes);
  const cause = CAUSES[e.diagnose(bytes.length)];
  const [start, end, read_to] = new Int32Array(e.memory.buffer, e.diagnosis_ptr(), 3);
  return cause ? { cause, start, end, read_to } : null;
}
// Failures report their reason and clear the positions of the previous call.
const diagnoseText = (text) => {
  const bytes = new TextEncoder().encode(text);
  new Uint8Array(e.memory.buffer, e.input_ptr(), bytes.length).set(bytes);
  return e.diagnose(bytes.length);
};
const positions = () => [...new Int32Array(e.memory.buffer, e.diagnosis_ptr(), 3)];
e.set_mode(0);
for (const [fail, error] of [[() => e.diagnose(-1), 1], [() => e.diagnose(e.input_cap() + 1), 1],
  [() => diagnoseText('lu '.repeat(400)), 2],
  [() => { e.set_work_budget(5n); const r = diagnoseText('mi klama le'); e.set_work_budget(0n); return r; }, 4]]) {
  assert.deepEqual([diagnoseText('mi klama le'), e.parse_error(), positions()], [3, 0, [9, 11, 9]]);
  assert.deepEqual([fail(), e.parse_error(), positions()], [-1, error, [0, 0, 0]]);
}
assert.deepEqual([diagnoseText('mi klama'), e.parse_error()], [0, 0]);

// --- Recorded documents ------------------------------------------------------------------
const cliCases = JSON.parse(read('tests/contract/json_cases.json'));
const EXIT = { accepted: 0, partial: 1, rejected: 1, limit: 2 };
const outputs = cliCases.map(({ args, repeat }) => {
  const at = args.findLastIndex((a) => !RULES.some((r) => r.toLowerCase() === a.toLowerCase()));
  const full = args.map((a, i) => i === at && repeat ? a + repeat[0].repeat(repeat[1]) : a);
  const options = full.slice(0, at);
  const run = spawnSync(CLI, [...options, '--json', ...full.slice(at)], { encoding: 'utf8' });
  assert.equal(run.stderr, '', args.join(' '));
  const doc = JSON.parse(run.stdout);
  assert.equal(run.status, doc.ast_truncated ? 2 : EXIT[doc.result], args.join(' '));
  assert.deepEqual(documentErrors(doc), [], args.join(' '));
  return run.stdout;
});
const recordedPath = 'tests/contract/json_expected.jsonl';
if (process.env.CONTRACT_BLESS) writeFileSync(ROOT + recordedPath, outputs.join(''));
assert.equal(outputs.join(''), read(recordedPath), `${recordedPath} differs from the CLI output`);
const results = new Set(outputs.map((o) => JSON.parse(o).result));
assert.deepEqual([...results].sort(), Object.keys(EXIT).sort(), 'the recorded documents cover every result');

// --- Shared corpus: CLI and Wasm give the same documents -----------------------------------
let compared = 0;
let nodeCount = 0;
let diagnosed = 0;
const corpus = cases().filter(({ bytes }) =>
  bytes.length <= e.input_cap() && !bytes.includes(10) && bytes.at(-1) !== 13);
for (const mode of ['peg', 'camxes']) {
  RULES.forEach((rule, id) => {
    const selected = corpus.filter((c) => c.id === id);
    const explain = rule === 'lojban_text' ? ['--diagnose'] : [];
    const run = spawnSync(CLI, ['--mode', mode, ...explain, '--json', '--stdin', rule], {
      input: Buffer.concat(selected.flatMap(({ bytes }) => [bytes, Buffer.from('\n')])),
      encoding: 'utf8', maxBuffer: 1 << 30 });
    assert.equal(run.status, 0, run.stderr);
    const lines = run.stdout.split('\n');
    assert.equal(lines.pop(), '');
    assert.equal(lines.length, selected.length);
    selected.forEach(({ bytes, line }, i) => {
      const label = `cases.txt:${line} ${rule} ${mode}`;
      const want = fromWasm(bytes, id, mode);
      if (explain.length) want.diagnosis = want.result === 'rejected' ? diagnosisFromWasm(bytes, mode) : null;
      assert.equal(lines[i], JSON.stringify(want), label);
      if (want.diagnosis) diagnosed++;
      const doc = JSON.parse(lines[i]);
      assert.deepEqual(documentErrors(doc), [], label);
      compared++;
      nodeCount += doc.nodes?.length ?? 0;
    });
  });
}

// --- Negative controls: the checks above notice a broken document --------------------------
const good = JSON.parse(outputs[0]);
const BREAK = [
  (d) => { delete d.limit; }, (d) => { d.version = 2; }, (d) => { d.end = -1; }, (d) => { d.end = 3; },
  (d) => { d.result = 'rejected'; }, (d) => { d.limit = 'work_budget'; }, (d) => { d.ast_truncated = true; },
  (d) => { d.nodes = null; }, (d) => { d.nodes[1].rule = 'no_such_rule'; }, (d) => { d.nodes[1].parent = 5; },
  (d) => { d.nodes[d.nodes.at(-1).parent].rule = 'gismu'; }, (d) => { d.nodes.at(-1).end = 99; }, (d) => { d.nodes.at(-1).start = 0; }, (d) => { d.nodes[0].parent = '0'; },
  (d) => { d.diagnosis = { cause: 'unexpected', start: 0, end: 1, read_to: 0 }; },
];
BREAK.forEach((change, i) => {
  const bad = structuredClone(good);
  change(bad);
  assert.notDeepEqual(documentErrors(bad), [], `negative control ${i}`);
});
console.log(`public contract: ${names.length} rule ids, ${functions.length} exports, ${outputs.length} recorded documents, `
  + `${compared} corpus documents (${nodeCount} nodes, ${diagnosed} diagnoses) equal in CLI and Wasm, ${BREAK.length} negative controls (${wasmPath})`);
