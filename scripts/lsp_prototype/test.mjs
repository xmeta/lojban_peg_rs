// node scripts/lsp_prototype/test.mjs  (needs the release Wasm library)
import assert from 'node:assert/strict';
import { spawn } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { positions } from './core.mjs';

// UTF-8 bytes to UTF-16 units: Japanese is 3 bytes / 1 unit, an emoji 4 bytes / 2 units.
const text = 'zoi gy. 日本😀 .gy\r\nmi klama';
const at = positions(text);
for (const index of [0, 8, 10, 12, text.indexOf('mi'), text.length]) {
  const byte = Buffer.byteLength(text.slice(0, index));
  assert.deepEqual(positions(text).toByte(at.fromByte(byte)), byte, `round trip at ${index}`);
}
assert.deepEqual(at.fromByte(Buffer.byteLength('zoi gy. 日本😀')), { line: 0, character: 12 });
assert.deepEqual(at.fromByte(Buffer.byteLength(text)), { line: 1, character: 8 });
assert.equal(at.toByte({ line: 0, character: 99 }), Buffer.byteLength(text.slice(0, text.indexOf('\r'))));
assert.deepEqual(positions(text, 'utf-8').fromByte(Buffer.byteLength('zoi gy. 日本😀')), { line: 0, character: 18 });

const server = spawn(process.execPath, [fileURLToPath(new URL('./server.mjs', import.meta.url))]);
let buffer = Buffer.alloc(0);
const inbox = [];
const waiting = [];
server.stdout.on('data', (chunk) => {
  buffer = Buffer.concat([buffer, chunk]);
  for (;;) {
    const header = buffer.indexOf('\r\n\r\n');
    if (header < 0) return;
    const length = Number(/Content-Length: (\d+)/.exec(buffer.subarray(0, header).toString())[1]);
    if (buffer.length < header + 4 + length) return;
    const message = JSON.parse(buffer.subarray(header + 4, header + 4 + length).toString());
    buffer = buffer.subarray(header + 4 + length);
    if (waiting.length) waiting.shift()(message); else inbox.push(message);
  }
});
const next = () => new Promise((resolve) => (inbox.length ? resolve(inbox.shift()) : waiting.push(resolve)));
function send(method, params, id) {
  const body = Buffer.from(JSON.stringify({ jsonrpc: '2.0', method, params, id }));
  server.stdin.write(`Content-Length: ${body.length}\r\n\r\n`);
  server.stdin.write(body);
}
const timeout = setTimeout(() => { server.kill(); throw new Error('timeout'); }, 30_000);
const uri = 'file:///a.jbo';

send('initialize', { capabilities: {} }, 1);
assert.equal((await next()).result.capabilities.positionEncoding, 'utf-16');
send('textDocument/didOpen', { textDocument: { uri, version: 1, text: 'mi klama le zarci' } });
assert.deepEqual((await next()).params.diagnostics, []);
send('textDocument/hover', { textDocument: { uri }, position: { line: 0, character: 4 } }, 2);
assert.match((await next()).result.contents.value, /^text > .*gismu$/);
// The error is on the second line, after a non-ASCII quotation on the first.
send('textDocument/didChange', { textDocument: { uri, version: 2 },
  contentChanges: [{ text: 'mi cusku zoi gy. 日本😀 .gy\n.i mi klama le bantcu' }] });
let message = await next();
assert.equal(message.params.version, 2);
assert.deepEqual(message.params.diagnostics.map((d) => [d.code, d.range]),
  [['not_a_word', { start: { line: 1, character: 15 }, end: { line: 1, character: 21 } }]]);
send('textDocument/didChange', { textDocument: { uri, version: 3 }, contentChanges: [{ text: 'a'.repeat(300_000) }] });
message = await next();
assert.deepEqual(message.params.diagnostics.map((d) => [d.severity, d.code]), [[3, 'input_too_long']]);
send('nope', {}, 3);
assert.equal((await next()).error.code, -32601);
send('shutdown', null, 4);
await next();
send('exit');
clearTimeout(timeout);
console.log('LSP prototype: positions, diagnostics, hover and limits OK');
