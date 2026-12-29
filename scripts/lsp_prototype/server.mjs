// Minimal LSP server over stdio (#55 prototype): diagnostics and hover.
//   cargo build --release --lib --target wasm32-unknown-unknown
//   node scripts/lsp_prototype/server.mjs
import { loadParser, positions, rulesAt } from './core.mjs';

// Bounds one analysis, since a synchronous Wasm call cannot be cancelled.
const WORK_BUDGET = 5_000_000n;
const parser = await loadParser(undefined, WORK_BUDGET);
const documents = new Map();
let encoding = 'utf-16';

function send(message) {
  const body = Buffer.from(JSON.stringify({ jsonrpc: '2.0', ...message }));
  process.stdout.write(`Content-Length: ${body.length}\r\n\r\n`);
  process.stdout.write(body);
}

function publish(uri) {
  const document = documents.get(uri);
  const result = parser.analyze(document.text);
  document.result = result;
  const at = positions(document.text, encoding);
  const diagnostics = [];
  if (result.state === 'rejected') {
    diagnostics.push({ range: { start: at.fromByte(result.start), end: at.fromByte(result.end) },
      severity: 1, source: 'lojban', code: result.cause, message: `rejected: ${result.cause}` });
  } else if (result.state === 'limit') {
    // Not a grammar error: the document was not judged.
    diagnostics.push({ range: { start: { line: 0, character: 0 }, end: { line: 0, character: 0 } },
      severity: 3, source: 'lojban', code: result.limit, message: `not analyzed: ${result.limit}` });
  }
  send({ method: 'textDocument/publishDiagnostics', params: { uri, version: document.version, diagnostics } });
}

function hover({ textDocument, position }) {
  const document = documents.get(textDocument.uri);
  if (!document?.result || document.result.state !== 'ok') return null;
  const offset = positions(document.text, encoding).toByte(position);
  const rules = rulesAt(document.result.events, offset).map((id) => parser.ruleName(id));
  return rules.length ? { contents: { kind: 'plaintext', value: rules.join(' > ') } } : null;
}

const handlers = {
  initialize({ capabilities }) {
    if (capabilities?.general?.positionEncodings?.includes('utf-8')) encoding = 'utf-8';
    return { capabilities: { positionEncoding: encoding, textDocumentSync: 1, hoverProvider: true } };
  },
  'textDocument/didOpen'({ textDocument }) {
    documents.set(textDocument.uri, { text: textDocument.text, version: textDocument.version });
    publish(textDocument.uri);
  },
  'textDocument/didChange'({ textDocument, contentChanges }) {
    documents.set(textDocument.uri, { text: contentChanges.at(-1).text, version: textDocument.version });
    publish(textDocument.uri);
  },
  'textDocument/didClose'({ textDocument }) {
    documents.delete(textDocument.uri);
    send({ method: 'textDocument/publishDiagnostics', params: { uri: textDocument.uri, diagnostics: [] } });
  },
  'textDocument/hover': hover,
  shutdown: () => null,
  exit: () => process.exit(0),
};

let buffer = Buffer.alloc(0);
process.stdin.on('data', (chunk) => {
  buffer = Buffer.concat([buffer, chunk]);
  for (;;) {
    const header = buffer.indexOf('\r\n\r\n');
    if (header < 0) return;
    const length = Number(/Content-Length: (\d+)/i.exec(buffer.subarray(0, header).toString())?.[1]);
    if (!Number.isInteger(length)) process.exit(1);
    if (buffer.length < header + 4 + length) return;
    const message = JSON.parse(buffer.subarray(header + 4, header + 4 + length).toString());
    buffer = buffer.subarray(header + 4 + length);
    const handler = handlers[message.method];
    const result = handler?.(message.params ?? {});
    if (message.id !== undefined) {
      send(handler ? { id: message.id, result: result ?? null }
        : { id: message.id, error: { code: -32601, message: 'method not found' } });
    }
  }
});
