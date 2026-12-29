// Latency of one analysis (parse with AST, plus diagnosis on rejection) by document size.
//   node scripts/lsp_prototype/measure.mjs
import { loadParser, positions } from './core.mjs';

const parser = await loadParser();
const sentence = 'mi klama le zarci';
const document = (bytes) => {
  const parts = [sentence];
  while (parts.join('\n.i ').length < bytes) parts.push(sentence);
  return parts.join('\n.i ');
};
const median = (values) => values.sort((a, b) => a - b)[values.length >> 1];

console.log('| bytes | input | state | AST truncated | work | median ms | positions ms |');
console.log('|---:|---|---|---|---:|---:|---:|');
for (const size of [100, 1_000, 4_000, 8_000, 16_000, 32_000, 64_000, 128_000, 256_000]) {
  const valid = document(size);
  for (const [label, text] of [['valid', valid], ['error at end', `${valid} le bantcu`]]) {
    const times = [];
    let result;
    for (let i = 0; i < 25; i += 1) {
      const start = performance.now();
      result = parser.analyze(text);
      times.push(performance.now() - start);
    }
    const start = performance.now();
    const at = positions(text);
    at.fromByte(result.start ?? Buffer.byteLength(text));
    const converted = performance.now() - start;
    console.log(`| ${Buffer.byteLength(text)} | ${label} | ${result.state}${result.limit ? `: ${result.limit}` : ''} | ${result.truncated ?? ''} | ${parser.exports.work_used()} | ${median(times.slice(5)).toFixed(2)} | ${converted.toFixed(2)} |`);
  }
}
