// Feasibility prototype of #55: the existing Wasm ABI behind editor features.
// Not a product; no dependencies.
import { readFileSync } from 'node:fs';

export const WASM = new URL('../../target/wasm32-unknown-unknown/release/lojban_peg_rs.wasm', import.meta.url);
const LIMITS = { 1: 'input_too_long', 2: 'recursion_limit', 4: 'work_budget' };
const CAUSES = { 1: 'not_a_word', 2: 'open_quote', 3: 'unexpected' };

export async function loadParser(path = WASM, budget = 0n) {
  const { instance } = await WebAssembly.instantiate(readFileSync(path));
  const e = instance.exports;
  e.set_work_budget(budget);
  const encoder = new TextEncoder();
  const write = (text) => {
    const bytes = encoder.encode(text);
    if (bytes.length > e.input_cap()) return null;
    new Uint8Array(e.memory.buffer, e.input_ptr(), bytes.length).set(bytes);
    return bytes.length;
  };
  return {
    exports: e,
    // { bytes, state: 'ok' | 'rejected' | 'limit', limit?, cause?, start?, end?, truncated, events }
    analyze(text) {
      const len = write(text);
      if (len === null) return { state: 'limit', limit: 'input_too_long', events: [] };
      const stop = e.parse_ast(len, 0);
      const code = e.parse_error();
      if (code !== 0) return { bytes: len, state: 'limit', limit: LIMITS[code] ?? `limit_${code}`, events: [] };
      if (stop === len) {
        const truncated = e.ast_truncated() === 1;
        const tape = new Uint32Array(e.memory.buffer, e.ast_ptr(), e.ast_len()).slice();
        return { bytes: len, state: 'ok', truncated, events: tape };
      }
      // The input buffer may have been used by the parse only; diagnose reads it again.
      const cause = e.diagnose(len);
      if (cause <= 0) return { bytes: len, state: 'limit', limit: 'undiagnosed', events: [] };
      const [start, end] = new Int32Array(e.memory.buffer, e.diagnosis_ptr(), 3);
      return { bytes: len, state: 'rejected', cause: CAUSES[cause] ?? `cause_${cause}`, start, end, events: [] };
    },
    ruleName(id) {
      return new TextDecoder().decode(new Uint8Array(e.memory.buffer, e.ast_rule_name_ptr(id), e.ast_rule_name_len(id)));
    },
  };
}

// Line starts as string (UTF-16) indices. LSP ends a line at \n, \r\n or \r.
function lineStarts(text) {
  const starts = [0];
  for (const match of text.matchAll(/\r\n|\r|\n/g)) starts.push(match.index + match[0].length);
  return starts;
}

const utf8Length = (codePoint) => (codePoint < 0x80 ? 1 : codePoint < 0x800 ? 2 : codePoint < 0x10000 ? 3 : 4);

// Parser positions are UTF-8 byte offsets; LSP positions are line and code units.
export function positions(text, encoding = 'utf-16') {
  const starts = lineStarts(text);
  const units = (from, to) => (encoding === 'utf-8' ? Buffer.byteLength(text.slice(from, to)) : to - from);
  const indexOfByte = (offset) => {
    let index = 0;
    for (let byte = 0; byte < offset && index < text.length;) {
      const c = text.codePointAt(index);
      byte += utf8Length(c);
      index += c > 0xffff ? 2 : 1;
    }
    return index;
  };
  return {
    fromByte(offset) {
      const index = indexOfByte(offset);
      let line = starts.length - 1;
      while (starts[line] > index) line -= 1;
      return { line, character: units(starts[line], index) };
    },
    toByte({ line, character }) {
      const start = starts[Math.min(line, starts.length - 1)];
      // A character past the line end means the end of the line, before its terminator.
      let stop = line + 1 < starts.length ? starts[line + 1] : text.length;
      while (stop > start && (text[stop - 1] === '\n' || text[stop - 1] === '\r') && line + 1 < starts.length) stop -= 1;
      let index = start;
      while (index < stop && units(start, index) < character) index += text.codePointAt(index) > 0xffff ? 2 : 1;
      return Buffer.byteLength(text.slice(0, index));
    },
  };
}

// Rule names that enclose the byte offset, outermost first.
export function rulesAt(events, offset) {
  const open = [];
  let best = [];
  for (let i = 0; i < events.length; i += 2) {
    const id = events[i] >>> 1;
    if ((events[i] & 1) === 0) {
      open.push({ id, start: events[i + 1] });
    } else {
      const node = open.pop();
      if (node.start <= offset && offset < events[i + 1] && best.length === 0) best = [...open.map((n) => n.id), id];
    }
  }
  return best;
}
