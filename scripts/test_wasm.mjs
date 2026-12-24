// Requires a built wasm32-unknown-unknown library and Node.js (test only).
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
const path = process.argv[2] ?? 'target/wasm32-unknown-unknown/release/lojban_peg_rs.wasm';
const { module, instance } = await WebAssembly.instantiate(await readFile(path));
const e = instance.exports;
// INV-20: static mut の安全性の前提。import が無いのでエクスポート関数の実行中にホストへ戻れず
// （再入できず）、共有メモリでもないので他スレッドからも同時に触れない。
assert.equal(WebAssembly.Module.imports(module).length, 0, 'the module must not import host functions');
assert.ok(!(e.memory.buffer instanceof SharedArrayBuffer), 'memory must not be shared');
const enc = new TextEncoder();
function parse(text, rule = 0, ast = false) {
  const bytes = enc.encode(text);
  assert.ok(bytes.length <= e.input_cap());
  new Uint8Array(e.memory.buffer, e.input_ptr(), bytes.length).set(bytes);
  return [ast ? e.parse_ast(bytes.length, rule) : e.parse(bytes.length, rule), bytes.length];
}
function valid(text, rule = 0, ast = false) {
  const [result, length] = parse(text, rule, ast);
  assert.equal(result, length);
  assert.equal(e.parse_error(), 0);
}
assert.equal(e.memo_bytes(), 32768);
valid('mi klama', 0, true);
assert.ok(e.ast_len() > 0);
const events = new Uint32Array(e.memory.buffer, e.ast_ptr(), e.ast_len());
const stack = [];
for (let i = 0; i < events.length; i += 2) {
  if (events[i] & 1) assert.equal(stack.pop(), events[i] >> 1);
  else stack.push(events[i] >> 1);
}
assert.equal(stack.length, 0);
for (const [len, rule, error] of [[-1, 0, 1], [e.input_cap()+1, 0, 1], [0, 99, 3]]) {
  valid('mi klama', 0, true);
  assert.equal(e.parse_ast(len, rule), -1);
  assert.equal(e.parse_error(), error);
  assert.equal(e.ast_len(), 0);
  assert.equal(e.ast_truncated(), 0);
  assert.equal(e.max_pos(), 0);
}
valid('zoi gy 日本語 gy');
valid('mi siklama');
valid('mi klama' + " ni'o mi klama".repeat(399));
valid('mi klama' + ' .i mi klama'.repeat(600), 0, true);
assert.equal(e.ast_truncated(), 1);
assert.equal(e.ast_len(), 0);
valid('klama', 3);
assert.equal(e.ast_truncated(), 0);
// Inspect actual Wasm AST events, not merely balanced parentheses.
const atomicIds = new Set([16, 126, 132, 137, 147, 184, 185, 186]);
function astEvents() {
  const a = Array.from(new Uint32Array(e.memory.buffer, e.ast_ptr(), e.ast_len()));
  assert.equal(e.ast_truncated(), 0);
  for (let i = 0; i < a.length; i += 2) {
    if (!(a[i] & 1) && atomicIds.has(a[i] >>> 1))
      assert.equal(a[i+2], a[i] | 1, `non-atomic node ${a[i] >>> 1}`);
  }
  return a;
}
function hasLeaf(a, id, start, end) {
  for (let i = 0; i+3 < a.length; i += 2) {
    if (a[i] === id*2 && a[i+1] === start && a[i+2] === id*2+1 && a[i+3] === end)
      return true;
  }
  return false;
}
for (const word of ['blanygerku', 'rinsybakni', 'nuntavla', 'xagzmadu']) {
  valid(word, 1, true);
  assert.deepEqual(astEvents(), [294, 0, 295, word.length]);
  const text = `mi ${word}`;
  valid(text, 0, true);
  assert.ok(hasLeaf(astEvents(), 147, 3, text.length), text);
}
for (const [text, start, end] of [['zo y cu cmavo',3,5], ['zo yy cu cmavo',3,6],
                                 ['zo .Y. cu cmavo',4,7], ['zo y',3,4]]) {
  valid(text, 0, true);
  assert.ok(hasLeaf(astEvents(), 126, start, end), text);
}
valid('zo y si mi klama');
valid('zo yy su mi klama');
const zoi = 'zoi blanygerku 日本語 blanygerku';
valid(zoi, 0, true);
const ze = astEvents();
const body = enc.encode('zoi blanygerku ').length;
const close = enc.encode('zoi blanygerku 日本語 ').length;
assert.ok(hasLeaf(ze, 185, 4, body));
assert.ok(hasLeaf(ze, 186, body, close));
assert.ok(hasLeaf(ze, 184, close, enc.encode(zoi).length));
// Rule-name exports used to label AST nodes.
const dec = new TextDecoder();
function ruleName(id) {
  const len = e.ast_rule_name_len(id);
  if (len < 0) { assert.equal(e.ast_rule_name_ptr(id), 0); return null; }
  return dec.decode(new Uint8Array(e.memory.buffer, e.ast_rule_name_ptr(id), len));
}
assert.equal(e.ast_rule_count(), 187);
const names = Array.from({ length: e.ast_rule_count() }, (_, id) => ruleName(id));
assert.deepEqual([names[0], names[16], names[147], names[180], names[186]],
                 ['A', 'CMEVLA', 'lujvo', 'text', 'zoi_word']);
assert.equal(new Set(names).size, names.length);
for (const id of [-1, 187, 0x7fffffff]) assert.equal(ruleName(id), null);
// Grammar modes (#96): peg by default, kept across parses, unknown values refused.
const rejects = text => { const [end, length] = parse(text); assert.notEqual(end, length, text); assert.equal(e.parse_error(), 0); };
rejects('li 2');
assert.equal(e.set_mode(1), 1);
valid('li 2'); valid('li 2', 0, true); valid('mi klama');
for (const mode of [-1, 2]) { assert.equal(e.set_mode(mode), 0); valid('li 2'); }
assert.equal(e.set_mode(0), 1);
rejects('li 2');
console.log('Wasm ABI and atomic AST regression tests passed');
