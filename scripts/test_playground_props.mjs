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
if (!Number.isInteger(CASES) || CASES < 1) {
  console.error(`invalid case count ${JSON.stringify(process.argv[2])}: expected a positive integer`);
  process.exit(2);
}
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
  if (error !== 0) return { status: 'limit', error, length: bytes.length };
  return { status: end === bytes.length ? 'valid' : 'invalid', end, length: bytes.length, maxPos: w.max_pos() };
}

const TYPES = { '.html': 'text/html', '.js': 'text/javascript', '.css': 'text/css', '.wasm': 'application/wasm' };
const server = createServer(async (req, res) => {
  try {
    const path = normalize(join(ROOT, decodeURIComponent(new URL(req.url, 'http://x').pathname)));
    assert.ok(path.startsWith(ROOT));
    let body = await readFile(path);
    if (path.endsWith('/web/parser-worker.js')) {
      // Test-only barrier: a parse of an input starting with "~" announces itself on the
      // "lojban-test" channel and waits until the page releases that id. The test thus knows a
      // parse is in flight without relying on timing (delivery of its reply is observed on the page).
      const marker = '  const { id, bytes, rule } = data;';
      const source = body.toString();
      assert.equal(source.split(marker).length, 2);
      body = source.replace(marker, marker + `
  if (bytes && bytes[0] === 126 && !data.released) {
    const bc = new BroadcastChannel("lojban-test");
    bc.onmessage = async ({ data: m }) => {
      if (m.release !== id) return;
      await self.onmessage({ data: { ...data, released: true } });
      bc.close();
    };
    bc.postMessage({ started: id });
    return;
  }`);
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
const SLOW = '~ mi klama'; // parsed behind the test server's barrier (see above)
// The page's wording for parse_error() codes (web/index.html).
const LIMIT_REASON = { 1: '入力上限超過', 2: '再帰上限超過', 3: '不明な開始規則' };
const DEEP = 'lu '.repeat(200) + 'mi' + " li'u".repeat(200);

function words(r, max) {
  return Array.from({ length: 1 + r.below(max) }, () => r.pick(WORDS)).join(' ');
}

const browser = await chromium.launch();
let failures = 0;
// Uncaught exceptions in page code (event handlers, timers) never reach a property's catch, so
// every page reports them here; a case with any is an infrastructure error, never a kill.
const pageErrors = [];
async function newPage() {
  const page = await browser.newPage();
  page.on('pageerror', (err) => pageErrors.push(String(err.stack ?? err)));
  return page;
}
// LOJBAN_PLAYGROUND_ONLY=<name> runs a single property (used by the mutation controls).
const ONLY = process.env.LOJBAN_PLAYGROUND_ONLY;
const PROPERTIES = ['latest_input_wins', 'batch_matches_reference', 'elided_terminators_fill_owned_slots'];
if (ONLY !== undefined && !PROPERTIES.includes(ONLY)) {
  console.error(`unknown LOJBAN_PLAYGROUND_ONLY=${JSON.stringify(ONLY)}; expected one of ${PROPERTIES.join(', ')}`);
  process.exit(2);
}
// Whether a property (and its page setup) runs at all under LOJBAN_PLAYGROUND_ONLY.
const selected = (name) => ONLY === undefined || ONLY === name;
async function property(name, body) {
  for (let i = 0; i < CASES; i++) {
    const seed = (SEED ^ (i * 0x9e3779b1) ^ name.length) >>> 0;
    let err = null;
    try {
      await body(rng(seed));
    } catch (e) {
      err = e;
    }
    // Errors since the page was created (setup included) or since the previous case.
    const uncaught = pageErrors.splice(0);
    if (err === null && uncaught.length === 0) continue;
    failures++;
    // An assertion failure is a property violation; anything else (timeouts, uncaught page
    // errors, even alongside an assertion) is reported as an error so the mutation controls do
    // not count it as a kill.
    const kind = err instanceof assert.AssertionError && uncaught.length === 0 ? 'assertion' : 'error';
    const detail = [err?.stack ?? err, ...uncaught.map((e) => `uncaught page error: ${e}`)].filter((x) => x !== null);
    console.error(`property ${name} failed [${kind}]: case=${i} LOJBAN_PROP_SEED=${SEED} case_seed=${seed}\n${detail.join('\n')}`);
    return;
  }
  console.log(`ok ${name} (${CASES} cases)`);
}

// #8: the latest input wins.
if (selected('latest_input_wins')) {
  const page = await newPage();
  // Count Worker terminations (a held parse that can no longer answer), and record each reply id
  // once the page's own Worker message handler has finished processing it (delivery to the page,
  // not just a send by the Worker).
  await page.addInitScript(() => {
    window.__terminated = 0;
    window.__delivered = [];
    const terminate = Worker.prototype.terminate;
    Worker.prototype.terminate = function () { window.__terminated++; return terminate.call(this); };
    const desc = Object.getOwnPropertyDescriptor(Worker.prototype, 'onmessage');
    Object.defineProperty(Worker.prototype, 'onmessage', {
      configurable: true,
      get() { return desc.get.call(this); },
      set(handler) {
        desc.set.call(this, (event) => {
          try { return handler.call(this, event); } finally { window.__delivered.push(event.data?.id); }
        });
      },
    });
  });
  await page.goto(base + 'index.html');
  // The page tags #status with the revision of the latest edit (data-revision) and the revision
  // whose verdict is shown (data-shown). Waits compare those, never substrings of the text.
  const current = () => document.getElementById('status').dataset.shown === document.getElementById('status').dataset.revision;
  await page.waitForFunction(current, null, { timeout: 15000 });
  // Page side of the barrier: "~" parses are released at once unless one is being held.
  await page.evaluate(() => {
    const bc = new BroadcastChannel('lojban-test');
    window.__test = { bc, hold: null, held: null, heldAt: 0 };
    bc.onmessage = ({ data: m }) => {
      const t = window.__test;
      if (m.started !== undefined) {
        // Only the parse of the exact revision armed below is held; any other is released.
        if (m.started === t.hold) { t.hold = null; t.held = m.started; t.heldAt = window.__terminated; } else bc.postMessage({ release: m.started });
      }
    };
  });
  await property('latest_input_wins', async (r) => {
    await page.evaluate(() => Object.assign(window.__test, { hold: null, held: null, heldAt: 0 }));
    const n = 2 + r.below(6);
    // Half the cases leave a slow parse in flight right before the last edit (the #8 race).
    const race = r.chance(50);
    let last = '';
    for (let k = 0; k < n; k++) {
      last = race && k === n - 2 ? SLOW : r.chance(20) ? SLOW : r.chance(10) ? DEEP : words(r, 6);
      if (k === n - 1) {
        // In one browser task: start recording every status shown, then make the last edit.
        // No status recorded may belong to an older input.
        await page.evaluate((text) => {
          window.__seen = [];
          window.__obs?.disconnect();
          const status = document.getElementById('status');
          window.__obs = new MutationObserver(() => window.__seen.push([status.textContent, status.dataset.shown]));
          window.__obs.observe(status, { childList: true, characterData: true, subtree: true });
          const inp = document.getElementById('inp');
          inp.value = text;
          inp.dispatchEvent(new Event('input', { bubbles: true }));
        }, last);
      } else if (race && k === n - 2) {
        // The #8 race: hold the parse of THIS edit's revision in the Worker and wait until it is
        // really in flight. The edit and the arming run in one browser task, before the debounce
        // can dispatch it, so a late "started" of an earlier SLOW edit cannot take the hold.
        const id = await page.evaluate((text) => {
          const inp = document.getElementById('inp');
          inp.value = text;
          inp.dispatchEvent(new Event('input', { bubbles: true }));
          window.__test.hold = Number(document.getElementById('status').dataset.revision);
          return window.__test.hold;
        }, last);
        await page.waitForFunction((n) => window.__test.held === n, id, { timeout: 15000 });
      } else {
        await page.locator('#inp').fill(last);
        // Sometimes inside the 150 ms debounce, sometimes after dispatch.
        await page.waitForTimeout(r.chance(50) ? 160 + r.below(40) : r.below(60));
      }
    }
    const ref = reference(last);
    const expected = ref.status === 'valid'
      ? `VALID (${ref.length}/${ref.length} B)`
      : ref.status === 'invalid' ? `INVALID (max_pos=${ref.maxPos}/${ref.length} B)`
      : `${LIMIT_REASON[ref.error] ?? '不明な解析エラー'}（文法エラーとは区別）`;
    // Settled = the verdict shown belongs to the revision of the last edit.
    await page.waitForFunction(current, null, { timeout: 15000 });
    const [shown, revision] = await page.evaluate(() => {
      const s = document.getElementById('status');
      return [s.textContent, s.dataset.revision];
    });
    const ctx = `last=${JSON.stringify(last.slice(0, 40))} shown=${shown} expected=${expected}`;
    if (ref.status === 'limit') assert.equal(shown, expected, ctx);
    else assert.ok(shown.startsWith(expected), ctx);
    // Release the held parse. One of two observed outcomes must follow: its Worker was terminated
    // after the hold (the fixed page; it can never answer), or the page's Worker message handler
    // has processed the reply for THAT id (a late stale answer reached the page).
    if (race) {
      await page.evaluate(() => window.__test.bc.postMessage({ release: window.__test.held }));
      await page.waitForFunction(() => {
        const t = window.__test;
        return window.__terminated > t.heldAt || window.__delivered.includes(t.held);
      }, null, { timeout: 15000 });
    }
    // Only a buggy page can show anything after this point, so a short grace period cannot
    // make the fixed page fail; it gives a late stale answer the chance to be observed.
    await page.waitForTimeout(150);
    const after = await page.evaluate(() => [document.getElementById('status').textContent, document.getElementById('status').dataset.shown]);
    assert.deepEqual(after, [shown, revision], 'the verdict changed after it settled');
    const seen = await page.evaluate(() => window.__seen);
    for (const [text, rev] of seen) {
      assert.ok(text === '解析中...' || rev === revision,
        `status ${JSON.stringify(text)} of revision ${rev} shown after edit ${revision}`);
    }
  });
  await page.close();
}

// ab2f190: batch statuses equal the reference classification.
if (selected('batch_matches_reference')) {
  const page = await newPage();
  await page.goto(base + 'playground.html');
  await page.locator('#wasmStatus').filter({ hasText: 'Rust Wasm 稼働中' }).waitFor({ timeout: 15000 });
  await page.click('#tabBatch');
  await property('batch_matches_reference', async (r) => {
    const lines = Array.from({ length: 1 + r.below(6) }, () => (r.chance(20) ? DEEP : words(r, 5)));
    await page.locator('#batchInput').fill(lines.join('\n'));
    // #batchResults carries the number of the run whose rows it shows (data-run).
    const before = await page.evaluate(() => Number(document.getElementById('batchResults').dataset.run ?? 0));
    await page.click('#btnRunBatch');
    await page.waitForFunction((n) => Number(document.getElementById('batchResults').dataset.run) === n
      && !document.getElementById('btnRunBatch').dataset.running, before + 1, { timeout: 15000 });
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
if (selected('elided_terminators_fill_owned_slots')) {
  const page = await newPage();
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
    // The page tags <body> with the latest requested analysis (data-ui-requested) and the one
    // last rendered (data-ui-rendered); wait for a render of this edit, not a previous one.
    const before = await page.evaluate(() => Number(document.body.dataset.uiRendered ?? 0));
    await page.locator('#inputText').fill(text);
    await page.waitForFunction((n) => {
      const d = document.body.dataset;
      return Number(d.uiRendered) > n && d.uiRendered === d.uiRequested;
    }, before, { timeout: 15000 });
    assert.equal(await page.locator('#metricVerdict').textContent(), 'VALID (文法適合)', text);
    assert.equal(await marker('(vau)'), k - vau, `(vau) in ${text}`);
    assert.equal(await marker("(ve'o)"), vei - veho, `(ve'o) in ${text}`);
  });
  await page.close();
}

const late = pageErrors.splice(0);
if (late.length) {
  failures++;
  console.error(`property teardown failed [error]: uncaught page error after the last case\n${late.join('\n')}`);
}
await browser.close();
server.close();
// Completion marker: printed only when every selected property ran to its end without an
// uncaught error. The mutation controls require it before counting a failure as a kill.
console.log(`Playground properties finished: failures=${failures}`);
if (failures) process.exit(1);
console.log('Playground properties passed');
