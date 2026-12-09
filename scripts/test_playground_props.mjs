// Property tests for the fixed Playground bugs, in real Chromium with the real Worker and Wasm.
//
//   #8 (aad9d8e)   after any sequence of rapid edits, the only verdict ever shown after the last
//                  edit is the LAST input's (no stale verdict, even briefly), and it stays.
//   ab2f190        batch validation classifies every line exactly as the Wasm parser does
//                  (VALID / INVALID / LIMIT), and the summary counts agree.
//   fcd5ec4        elided terminators: in generated texts, each bridi tail owns one VAU slot and
//                  each `vei` one VEhO slot; shown "(vau)"/"(ve'o)" markers = slots − explicit ones.
//
// Requires the release Wasm build. Run: node scripts/test_playground_props.mjs [cases]
import assert from 'node:assert/strict';
import { createServer } from 'node:http';
import { readFile } from 'node:fs/promises';
import { extname, join, normalize } from 'node:path';
import { fileURLToPath } from 'node:url';
import { createRequire } from 'node:module';

const require = createRequire(import.meta.url);
const { chromium } = require('playwright');
const ROOT = fileURLToPath(new URL('..', import.meta.url));
const CASES = Number(process.argv[2] ?? 12);
const SEED = Number(process.env.LOJBAN_PROP_SEED ?? 0x5eed);

// SplitMix32-style deterministic generator; the seed is printed on failure.
function rng(seed) {
  let s = seed >>> 0;
  const next = () => {
    s = (s + 0x9e3779b9) >>> 0;
    let z = s;
    z = Math.imul(z ^ (z >>> 16), 0x85ebca6b) >>> 0;
    z = Math.imul(z ^ (z >>> 13), 0xc2b2ae35) >>> 0;
    return (z ^ (z >>> 16)) >>> 0;
  };
  return {
    below: (n) => next() % n,
    pick: (xs) => xs[next() % xs.length],
    chance: (p) => next() % 100 < p,
  };
}

// Reference: the same Wasm module, called directly.
const wasmPath = join(ROOT, 'target/wasm32-unknown-unknown/release/lojban_peg_rs.wasm');
const { instance } = await WebAssembly.instantiate(await readFile(wasmPath));
const w = instance.exports;
const enc = new TextEncoder();
function reference(text) {
  const bytes = enc.encode(text);
  new Uint8Array(w.memory.buffer, w.input_ptr(), bytes.length).set(bytes);
  const end = w.parse(bytes.length, 0);
  const error = w.parse_error();
  if (error !== 0) return { status: 'limit', length: bytes.length };
  return { status: end === bytes.length ? 'valid' : 'invalid', end, length: bytes.length, maxPos: w.max_pos() };
}

const TYPES = { '.html': 'text/html', '.js': 'text/javascript', '.css': 'text/css', '.wasm': 'application/wasm' };
const server = createServer(async (req, res) => {
  try {
    const path = normalize(join(ROOT, decodeURIComponent(new URL(req.url, 'http://x').pathname)));
    assert.ok(path.startsWith(ROOT));
    let body = await readFile(path);
    if (path.endsWith('/web/parser-worker.js')) {
      // Test-only delay, as in test_browser.py: inputs starting with "~" keep the real Worker
      // busy for 400 ms before parsing, so a parse is reliably in flight at the next edit.
      const marker = '  const { id, bytes, rule } = data;';
      const source = body.toString();
      assert.equal(source.split(marker).length, 2);
      body = source.replace(marker, marker + '\n  if (bytes && bytes[0] === 126) { const t0 = Date.now(); while (Date.now() - t0 < 400) {} }');
    }
    res.writeHead(200, { 'Content-Type': TYPES[extname(path)] ?? 'application/octet-stream', 'Cache-Control': 'no-store' });
    res.end(body);
  } catch {
    res.writeHead(404);
    res.end();
  }
});
await new Promise((r) => server.listen(0, '127.0.0.1', r));
const base = `http://127.0.0.1:${server.address().port}/web/`;

const WORDS = ['mi', 'do', 'klama', 'cadzu', 'le', 'zarci', 'ku', 'cu', 'barda', 'dlama', '.i', 'lo', 'nu', 'kei', 'ui', 'li', 'pa', 're', 'xy', "'"];
const SLOW = '~ mi klama'; // delayed by the test server (see above)
const DEEP = 'lu '.repeat(200) + 'mi' + " li'u".repeat(200);

function words(r, max) {
  return Array.from({ length: 1 + r.below(max) }, () => r.pick(WORDS)).join(' ');
}

const browser = await chromium.launch();
let failures = 0;
async function property(name, body) {
  for (let i = 0; i < CASES; i++) {
    const seed = (SEED ^ (i * 0x9e3779b1) ^ name.length) >>> 0;
    try {
      await body(rng(seed));
    } catch (err) {
      failures++;
      console.error(`property ${name} failed: case=${i} LOJBAN_PROP_SEED=${SEED} case_seed=${seed}\n${err.stack ?? err}`);
      return;
    }
  }
  console.log(`ok ${name} (${CASES} cases)`);
}

// #8: the latest input wins.
{
  const page = await browser.newPage();
  await page.goto(base + 'index.html');
  const status = page.locator('#status');
  await status.filter({ hasText: 'VALID' }).waitFor({ timeout: 15000 });
  await property('latest_input_wins', async (r) => {
    const n = 2 + r.below(6);
    // Half the cases leave a slow parse in flight right before the last edit (the #8 race).
    const race = r.chance(50);
    let last = '';
    for (let k = 0; k < n; k++) {
      last = race && k === n - 2 ? SLOW : r.chance(20) ? SLOW : r.chance(10) ? DEEP : words(r, 6);
      if (k === n - 1) {
        // Record every status shown after the last edit: none may belong to an older input.
        await page.evaluate(() => {
          window.__seen = [];
          window.__obs?.disconnect();
          window.__obs = new MutationObserver(() => window.__seen.push(document.getElementById('status').textContent));
          window.__obs.observe(document.getElementById('status'), { childList: true, characterData: true, subtree: true });
        });
      }
      await page.locator('#inp').fill(last);
      // Sometimes inside the 150 ms debounce, sometimes after dispatch (a parse is in flight).
      await page.waitForTimeout((race && k === n - 2) || r.chance(50) ? 160 + r.below(40) : r.below(60));
    }
    const ref = reference(last);
    const expected = ref.status === 'valid'
      ? `VALID (${ref.length}/${ref.length} B)`
      : ref.status === 'invalid' ? `INVALID (max_pos=${ref.maxPos}/${ref.length} B)` : null;
    const settled = async () => {
      await page.waitForFunction(() => document.getElementById('status').textContent !== '解析中...', null, { timeout: 15000 });
      return page.locator('#status').textContent();
    };
    let shown = await settled();
    if (expected) assert.ok(shown.startsWith(expected), `last=${JSON.stringify(last.slice(0, 40))} shown=${shown} expected=${expected}`);
    else assert.ok(!shown.startsWith('VALID') && !shown.startsWith('INVALID'), `limit input shown as ${shown}`);
    await page.waitForTimeout(150); // a stale answer must not arrive later
    assert.equal(await page.locator('#status').textContent(), shown);
    const seen = await page.evaluate(() => window.__seen);
    for (const s of seen) {
      assert.ok(s === '解析中...' || s === shown, `stale status ${JSON.stringify(s)} before ${JSON.stringify(shown)}`);
    }
  });
  await page.close();
}

// ab2f190: batch statuses equal the reference classification.
{
  const page = await browser.newPage();
  await page.goto(base + 'playground.html');
  await page.locator('#wasmStatus').filter({ hasText: 'Rust Wasm 稼働中' }).waitFor({ timeout: 15000 });
  await page.click('#tabBatch');
  await property('batch_matches_reference', async (r) => {
    const lines = Array.from({ length: 1 + r.below(6) }, () => (r.chance(20) ? DEEP : words(r, 5)));
    await page.locator('#batchInput').fill(lines.join('\n'));
    await page.click('#btnRunBatch');
    // The summary reads "検証中..." while the Worker runs and is replaced by the counts when done.
    await page.waitForFunction(() => {
      const s = document.getElementById('batchSummary').textContent;
      return s.startsWith('VALID ') && !document.getElementById('btnRunBatch').dataset.running;
    }, null, { timeout: 15000 });
    const got = await page.locator('.batch-row').evaluateAll((rows) => rows.map((x) => x.dataset.status));
    const want = lines.map((l) => reference(l).status);
    assert.deepEqual(got, want, JSON.stringify(lines));
    const count = (s) => want.filter((x) => x === s).length;
    const summary = await page.locator('#batchSummary').textContent();
    assert.ok(summary.includes(`VALID ${count('valid')} ・ INVALID ${count('invalid')} ・ LIMIT ${count('limit')} / ${lines.length}`), summary);
  });
  await page.close();
}

// fcd5ec4: elided terminator markers = owning constructs − explicit terminators.
{
  const page = await browser.newPage();
  await page.goto(base + 'playground.html');
  await page.locator('#wasmStatus').filter({ hasText: 'Rust Wasm 稼働中' }).waitFor({ timeout: 15000 });
  await page.click('#tabBrackets');
  await page.locator('#chkElided').check();
  const marker = (m) => page.locator('#bracketsView .brk-elided').filter({ hasText: m }).count();
  await property('elided_terminators_fill_owned_slots', async (r) => {
    // k sentences; each owns one VAU slot. Some use `vei … ve'o` arithmetic (one VEhO slot).
    const k = 1 + r.below(4);
    let vau = 0;
    let veho = 0;
    let vei = 0;
    const sentences = [];
    for (let i = 0; i < k; i++) {
      let s;
      if (r.chance(40)) {
        vei++;
        const explicitVeho = r.chance(50);
        veho += explicitVeho;
        s = `li vei pa su'i re${explicitVeho ? " ve'o" : ''} du li ci`;
      } else {
        s = r.pick(['mi klama', 'le zarci ku ui cu barda', 'do cadzu le zarci']);
      }
      if (r.chance(50)) {
        s += ' vau';
        vau++;
      }
      sentences.push(s);
    }
    const text = sentences.join(' .i ');
    await page.locator('#inputText').fill(text);
    await page.locator('#metricVerdict').filter({ hasText: 'VALID (文法適合)' }).waitFor({ timeout: 15000 });
    assert.equal(await marker('(vau)'), k - vau, `(vau) in ${text}`);
    assert.equal(await marker("(ve'o)"), vei - veho, `(ve'o) in ${text}`);
  });
  await page.close();
}

await browser.close();
server.close();
if (failures) process.exit(1);
console.log('Playground properties passed');
