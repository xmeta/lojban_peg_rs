// Reader of the shared conformance corpus (docs/CONFORMANCE.md) for the Node tests.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';

// Corpus paths are relative to the repository root, wherever this runs from.
export const ROOT = fileURLToPath(new URL('..', import.meta.url));
/** Start rules in the order of their ABI ids. */
export const RULES = ['lojban_text', 'lujvo', 'fuhivla', 'gismu', 'BRIVLA', 'CMEVLA', 'CMAVO'];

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

/** All cases in file order: { line, id, bytes }. */
export function cases() {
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
