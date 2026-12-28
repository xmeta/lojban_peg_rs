#!/usr/bin/env python3
"""Recursive PEG->Rust AOT with AST events: `lojban_text` against the
independent AST oracle and the production parser (#41 unit 2).

`render_recursive(..., ast=(ids, atomic))` adds `parse_ast_N`, which records
the AST of a match in the production event layout. The AST is built in a
second pass along the match the memoized recognizer found, so failed
alternatives never record anything. These tests compare the events (Native
and Wasm) with the oracle's AstParser and with production
`StartRule::LojbanText`, check the event capacity at its exact boundary,
the depth and work limits of the AST parse, a hand-checked small grammar,
and detect mutations of the event recording. Development-only: production is
not switched.
"""

import json
import os
import pathlib
import subprocess
import sys
import tempfile
import threading
import unittest

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))

from audit_text_peg import AstSpec, run_rust  # noqa: E402
from generate_peg_aot import ROOT, render_recursive  # noqa: E402
from peg_oracle import AstParser, Grammar, ast_events  # noqa: E402
from test_peg_aot_recursive import COMMON, U64_MAX, Runner  # noqa: E402
import test_peg_aot_zoi as zoi  # noqa: E402

UNLIMITED_DEPTH = 1_000_000
PRODUCTION_AST_CAP = 32_768  # src/lib.rs AST_CAP, in u32 slots

HARNESS = r'''
mod generated;
use std::io::{self, BufRead};
COMMON
fn main() {
    std::thread::Builder::new().stack_size(256 << 20).spawn(run).unwrap().join().unwrap();
}

fn run() {
    for line in io::stdin().lock().lines() {
        let line = line.unwrap();
        let f: Vec<_> = line.split('\t').collect();
        assert_eq!(f.len(), 5);
        let input: Vec<u8> = f[4].as_bytes().chunks_exact(2).map(|pair|
            u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap()
        ).collect();
        let mut memo = vec![0u32; generated::memo_len(input.len()).unwrap()];
        let mut c = generated::Ctx::new(f[0].parse().unwrap(), f[1].parse().unwrap(), &mut memo);
        // Fill with a marker: events must come from this parse only.
        let mut buf = vec![u32::MAX; f[2].parse().unwrap()];
        let mut a = generated::Ast::new(&mut buf);
        let r = generated::parse_ast_0(&mut c, &input, f[3].parse().unwrap(), &mut a);
        let events: Vec<String> = a.events().iter().map(|e| e.to_string()).collect();
        println!("{} {} {} {} [{}]", code(r), c.work(), c.peak_depth(), a.truncated() as u8,
                 events.join(","));
    }
}
'''

WASM_HARNESS = r'''
#![no_std]
mod generated;
COMMON
const CAPACITY: usize = 4096;
const EVENTS: usize = 65_536;
static mut INPUT: [u8; CAPACITY] = [0; CAPACITY];
static mut STATS: [u64; 4] = [0; 4];
static mut BUF: [u32; EVENTS] = [0; EVENTS];
const MEMO_LEN: usize = match generated::memo_len(CAPACITY) {
    Some(n) => n,
    None => panic!("memo size"),
};
static mut MEMO: [u32; MEMO_LEN] = [0; MEMO_LEN];

#[panic_handler]
fn panic(_: &core::panic::PanicInfo<'_>) -> ! {
    core::arch::wasm32::unreachable()
}

#[no_mangle]
pub extern "C" fn input_ptr() -> *mut u8 {
    core::ptr::addr_of_mut!(INPUT).cast::<u8>()
}

#[no_mangle]
pub extern "C" fn stats_ptr() -> *mut u64 {
    core::ptr::addr_of_mut!(STATS).cast::<u64>()
}

#[no_mangle]
pub extern "C" fn events_ptr() -> *const u32 {
    core::ptr::addr_of!(BUF).cast::<u32>()
}

#[no_mangle]
pub extern "C" fn parse(pos: usize, len: usize, depth: u32, budget: u64, cap: usize) -> i64 {
    if len > CAPACITY || cap > EVENTS {
        return -9;
    }
    // Single-threaded test driver: no other reference to these statics exists.
    let input = unsafe { core::slice::from_raw_parts(input_ptr(), len) };
    let memo = unsafe {
        core::slice::from_raw_parts_mut(core::ptr::addr_of_mut!(MEMO).cast::<u32>(),
                                        generated::memo_len(len).unwrap())
    };
    let buf = unsafe { core::slice::from_raw_parts_mut(core::ptr::addr_of_mut!(BUF).cast::<u32>(), cap) };
    buf.fill(u32::MAX);
    let mut c = generated::Ctx::new(depth, budget, memo);
    let mut a = generated::Ast::new(buf);
    let r = generated::parse_ast_0(&mut c, input, pos, &mut a);
    let n = a.events().len();
    let truncated = a.truncated();
    unsafe {
        *stats_ptr() = c.work();
        *stats_ptr().add(1) = c.peak_depth() as u64;
        *stats_ptr().add(2) = truncated as u64;
        *stats_ptr().add(3) = n as u64;
    }
    code(r)
}
'''

# One memo table, one Ctx and one event buffer for every line (fixed memo size
# and capacity from the command line), to check that nothing leaks between
# parses: after a match, a non-match, a truncation or a stop.
REUSE_HARNESS = r'''
mod generated;
use std::io::{self, BufRead};
COMMON
fn main() {
    std::thread::Builder::new().stack_size(256 << 20).spawn(run).unwrap().join().unwrap();
}

fn run() {
    let args: Vec<usize> = std::env::args().skip(1).map(|a| a.parse().unwrap()).collect();
    let mut memo = vec![0u32; generated::memo_len(args[0]).unwrap()];
    let mut buf = vec![u32::MAX; args[1]];
    let mut c = generated::Ctx::new(1_000_000, u64::MAX, &mut memo);
    let mut a = generated::Ast::new(&mut buf);
    for line in io::stdin().lock().lines() {
        let line = line.unwrap();
        let (pos, hex) = line.split_once('\t').unwrap();
        let input: Vec<u8> = hex.as_bytes().chunks_exact(2).map(|pair|
            u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap()
        ).collect();
        let r = generated::parse_ast_0(&mut c, &input, pos.parse().unwrap(), &mut a);
        let events: Vec<String> = a.events().iter().map(|e| e.to_string()).collect();
        println!("{} {} {} {} [{}]", code(r), c.work(), c.peak_depth(), a.truncated() as u8,
                 events.join(","));
    }
}
'''

# Events are at the start of BUF (Ast writes from 0), so the driver reads them there.
WASM_AST_DRIVER = r'''
import { readFileSync } from "node:fs";
const { instance } = await WebAssembly.instantiate(readFileSync(process.argv[2]));
const e = instance.exports;
const lines = readFileSync(0, "utf8").split("\n");
lines.pop();
const out = [];
for (const line of lines) {
    const [depth, budget, cap, pos, hex] = line.split("\t");
    const input = Buffer.from(hex, "hex");
    new Uint8Array(e.memory.buffer, e.input_ptr(), input.length).set(input);
    const r = e.parse(Number(pos), input.length, Number(depth), BigInt(budget), Number(cap));
    const stats = new BigUint64Array(e.memory.buffer, e.stats_ptr(), 4);
    const events = Array.from(new Uint32Array(e.memory.buffer, e.events_ptr(), Number(stats[3])));
    out.push(`${r} ${stats[0]} ${stats[1]} ${stats[2]} [${events.join(",")}]`);
}
process.stdout.write(out.join("\n") + "\n");
'''


class AstRunner:
    """Builds `parse_ast_0` for Native (and Wasm) and runs batches."""

    def __init__(self, source, tmp, wasm=True):
        (tmp / "generated.rs").write_text(source, encoding="utf-8")
        for name, text in (("runner.rs", HARNESS), ("wasm_runner.rs", WASM_HARNESS)):
            (tmp / name).write_text(text.replace("COMMON", COMMON), encoding="utf-8")
        self.exe = tmp / ("runner.exe" if os.name == "nt" else "runner")
        subprocess.run(["rustc", "--edition=2021", "-D", "warnings", "-O",
                        str(tmp / "runner.rs"), "-o", str(self.exe)], check=True, timeout=600)
        self.wasm = tmp / "ast.wasm" if wasm else None
        if wasm:
            subprocess.run(["rustc", "--edition=2021", "-D", "warnings", "-O",
                            "--target", "wasm32-unknown-unknown", "--crate-type", "cdylib",
                            "-C", "panic=abort", str(tmp / "wasm_runner.rs"),
                            "-o", str(self.wasm)], check=True, timeout=600)
        self.driver = tmp / "wasm_ast_driver.mjs"
        self.driver.write_text(WASM_AST_DRIVER, encoding="utf-8")

    def run(self, cases, wasm=True):
        """cases: (input, depth, budget, capacity[, pos]) -> [(code, work, peak, truncated, events)]."""
        payload = "".join(f"{d}\t{b}\t{cap}\t{pos[0] if pos else 0}\t{v.hex()}\n"
                          for v, d, b, cap, *pos in cases)
        native = subprocess.run([str(self.exe)], input=payload, text=True, capture_output=True,
                                check=True, timeout=1200).stdout.splitlines()
        assert len(native) == len(cases)
        if wasm and self.wasm is not None:
            small = [i for i, (v, _, _, cap, *_) in enumerate(cases)
                     if len(v) <= 4096 and cap <= 65_536]
            wasm_out = subprocess.run(
                ["node", str(self.driver), str(self.wasm)],
                input="".join(payload.splitlines(keepends=True)[i] for i in small),
                text=True, capture_output=True, check=True, timeout=1200).stdout.splitlines()
            assert len(wasm_out) == len(small)
            for i, w in zip(small, wasm_out):
                assert native[i] == w, ("Native/Wasm", cases[i][0], native[i], w)
        out = []
        for line in native:
            code, work, peak, truncated, events = line.split(" ", 4)
            out.append((int(code), int(work), int(peak), truncated == "1", json.loads(events)))
        return out


def oracle_events(grammar, spec, values, positions=None):
    """(end, events) from the oracle's AstParser, on a big stack."""
    results = []

    def run():
        for value, pos in zip(values, positions or [0] * len(values)):
            end, _stack, nodes = AstParser(grammar, value, spec.rules, spec.atomic).rule_state(
                "lojban_text", pos, ())
            results.append((end if end >= 0 else -1, ast_events(nodes, spec.ids) if end >= 0 else []))

    old = sys.getrecursionlimit()
    sys.setrecursionlimit(1_000_000)
    threading.stack_size(255 << 20)
    try:
        thread = threading.Thread(target=run)
        thread.start()
        thread.join()
    finally:
        threading.stack_size(0)
        sys.setrecursionlimit(old)
    assert len(results) == len(values)
    return results


class AstAotTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        source = (ROOT / "grammar/lojban.peg").read_text(encoding="utf-8")
        cls.grammar = Grammar(source)
        cls.spec = AstSpec(cls.grammar, source)
        cls.ast = (cls.spec.ids, cls.spec.atomic)
        cls.temp = tempfile.TemporaryDirectory()
        cls.source = render_recursive(cls.grammar, ("lojban_text",), ast=cls.ast)
        assert cls.source == render_recursive(cls.grammar, ("lojban_text",), ast=cls.ast)
        cls.runner = AstRunner(cls.source, pathlib.Path(cls.temp.name))
        cls.inputs = sorted(set(zoi.corpus(cls.grammar, zoi.CASES, zoi.SEED)) | set(zoi.ZOI_CASES))
        cls.unlimited = cls.runner.run([(v, UNLIMITED_DEPTH, U64_MAX, PRODUCTION_AST_CAP)
                                        for v in cls.inputs])

    @classmethod
    def tearDownClass(cls):
        cls.temp.cleanup()

    def test_events_match_oracle_and_production(self):
        oracle = oracle_events(self.grammar, self.spec, self.inputs)
        production = run_rust(self.inputs)
        bad_oracle, bad_production, events = [], [], 0
        for value, got, want, prod in zip(self.inputs, self.unlimited, oracle, production):
            code, _, _, truncated, got_events = got
            self.assertFalse(truncated, value)
            if (code, got_events) != want:
                bad_oracle.append((value, code, want[0]))
            # Production: plain, plain limit, AST verdict, AST limit, truncated, events.
            if (str(code), prod[3], prod[4], got_events) != (prod[2], "None", "false",
                                                             json.loads(prod[5])):
                bad_production.append((value, code, prod[:5]))
            events += len(got_events) // 2
        self.assertEqual(bad_oracle[:5], [], f"{len(bad_oracle)} oracle differences")
        self.assertEqual(bad_production[:5], [], f"{len(bad_production)} production differences")
        accepted = sum(code >= 0 for code, *_ in self.unlimited)
        print(f"AST AOT lojban_text: {len(self.inputs)} cases ({accepted} accepted), "
              f"{events} events, oracle and production agree; "
              f"{len(self.source.splitlines())} lines")

    def test_capacity_boundary(self):
        # Exactly the events of the match fit: same events. One slot pair
        # less: same verdict, truncated, no events (as production reports).
        cases, expect = [], []
        for value, (code, _, _, _, events) in zip(self.inputs, self.unlimited):
            if code < 0 or not events:
                continue
            n = len(events)
            # Odd capacities: events come in pairs, so n - 1 truncates and n + 1 fits.
            cases += [(value, UNLIMITED_DEPTH, U64_MAX, cap) for cap in (n + 1, n, n - 1, n - 2, 0)]
            expect += [(code, False, events), (code, False, events),
                       (code, True, []), (code, True, []), (code, True, [])]
        got = [(c, t, e) for c, _, _, t, e in self.runner.run(cases)]
        bad = [(case[0], case[3], g[:2], w[:2]) for case, g, w in zip(cases, got, expect) if g != w]
        self.assertEqual(bad[:5], [], f"{len(bad)} capacity differences")
        # Beyond production's AST_CAP both truncate and keep the verdict.
        long = [b"mi klama .i " * n for n in (300, 1500)]  # 16,812 and 84,012 slots
        production = run_rust(long)
        got = self.runner.run([(v, UNLIMITED_DEPTH, U64_MAX, PRODUCTION_AST_CAP) for v in long],
                              wasm=False)
        roomy = self.runner.run([(v, UNLIMITED_DEPTH, U64_MAX, 1 << 22) for v in long], wasm=False)
        for value, g, r, prod in zip(long, got, roomy, production):
            self.assertEqual(g[0], r[0])
            self.assertEqual((str(g[0]), g[3], g[4]), (prod[2], prod[4] == "true", json.loads(prod[5])))
            self.assertEqual(len(r[4]) > PRODUCTION_AST_CAP, g[3])
        self.assertTrue(any(g[3] for g in got), "no long input exceeded AST_CAP")
        print(f"  capacity: {len(cases)} boundary cases; long inputs need "
              f"{[len(r[4]) for r in roomy]} slots (production cap {PRODUCTION_AST_CAP})")

    def test_limits_are_exact(self):
        # The AST parse (recognizer plus walk) with its own depth and work
        # gives the same result; one less stops, with no events.
        cases, expect = [], []
        for value, (code, work, peak, _, events) in zip(self.inputs, self.unlimited):
            cases += [(value, peak, work, PRODUCTION_AST_CAP), (value, peak - 1, U64_MAX, PRODUCTION_AST_CAP),
                      (value, UNLIMITED_DEPTH, work - 1, PRODUCTION_AST_CAP),
                      # A stop after an overflow: not reported as truncated.
                      (value, UNLIMITED_DEPTH, work - 1, 0)]
            expect += [(code, False, events), (-2, False, []), (-3, False, []), (-3, False, [])]
        got = [(g[0], g[3], g[4]) for g in self.runner.run(cases)]
        bad = [(case[0], case[1:3], g[0], w[0]) for case, g, w in zip(cases, got, expect) if g != w]
        self.assertEqual(bad[:5], [], f"{len(bad)} limit differences")

    def test_start_positions(self):
        # A parse may start after the first word (as parse_ast_N allows):
        # events and verdict match the oracle there. Past the end: no match.
        values, positions = [], []
        for value in self.inputs:
            if b" " in value.strip():
                values.append(value)
                positions.append(value.index(b" ") + 1)
        values, positions = values[:400], positions[:400]
        got = self.runner.run([(v, UNLIMITED_DEPTH, U64_MAX, PRODUCTION_AST_CAP, p)
                               for v, p in zip(values, positions)])
        want = oracle_events(self.grammar, self.spec, values, positions)
        bad = [(v, p, g[0], w[0]) for v, p, g, w in zip(values, positions, got, want)
               if (g[0], g[3], g[4]) != (w[0], False, w[1])]
        self.assertEqual(bad[:5], [], f"{len(bad)} differences at non-zero positions")
        self.assertGreater(sum(g[0] >= 0 for g in got), 50)
        ends = self.runner.run([(v, UNLIMITED_DEPTH, U64_MAX, 64, p) for v in values[:50]
                                for p in (len(v) + 1, len(v) + 7)])
        self.assertEqual({(g[0], g[3], tuple(g[4])) for g in ends}, {(-1, False, ())})

    def test_reuse_of_ctx_and_buffer(self):
        # One Ctx, memo and event buffer across matches, non-matches,
        # truncations, MemoCapacity stops and non-zero positions: each result
        # equals a fresh parse, so nothing leaks between parses.
        cap, memo_bytes = 4096, 2048
        normal = [v for v in self.inputs if len(v) <= memo_bytes][:300]
        long_text = b"mi klama .i " * 100  # 1,200 bytes, about 5,600 slots: truncated
        too_long = b"mi " * 1000  # 3,000 bytes: beyond the memo table
        sequence = []
        for k, value in enumerate(normal):
            sequence.append((value, 0))
            if k % 50 == 10:
                sequence += [(too_long, 0), (long_text, 0)]
            if k % 50 == 30 and b" " in value.strip():
                sequence.append((value, value.index(b" ") + 1))
        source = self.source
        with tempfile.TemporaryDirectory() as tmp:
            tmp = pathlib.Path(tmp)
            (tmp / "generated.rs").write_text(source, encoding="utf-8")
            (tmp / "reuse.rs").write_text(REUSE_HARNESS.replace("COMMON", COMMON), encoding="utf-8")
            exe = tmp / ("reuse.exe" if os.name == "nt" else "reuse")
            subprocess.run(["rustc", "--edition=2021", "-D", "warnings", "-O",
                            str(tmp / "reuse.rs"), "-o", str(exe)], check=True, timeout=600)
            out = subprocess.run([str(exe), str(memo_bytes), str(cap)], text=True,
                                 input="".join(f"{p}\t{v.hex()}\n" for v, p in sequence),
                                 capture_output=True, check=True, timeout=1200).stdout.splitlines()
        reused = []
        for line in out:
            code, work, peak, truncated, events = line.split(" ", 4)
            reused.append((int(code), int(work), int(peak), truncated == "1", json.loads(events)))
        fresh = self.runner.run([(v, UNLIMITED_DEPTH, U64_MAX, cap, p) for v, p in sequence],
                                wasm=False)
        # Every parse must be compared: a harness that stops early must fail.
        self.assertEqual((len(reused), len(fresh)), (len(sequence), len(sequence)))
        kinds = set()
        for k, ((value, pos), r, f) in enumerate(zip(sequence, reused, fresh)):
            if value is too_long:
                self.assertEqual(r, (-4, 0, 0, False, []))  # MemoCapacity, nothing left over
                kind = "stop"
            else:
                self.assertEqual(r, f, (value[:40], pos))
                kind = ("truncated" if r[3] else "match" if r[0] >= 0 else "no match")
            # Count each kind only when another parse follows it on the same Ctx.
            if k + 1 < len(sequence):
                kinds.add(kind)
            if pos:
                kinds.add("position")
        self.assertEqual(kinds, {"stop", "truncated", "match", "no match", "position"})
        print(f"  reuse: {len(sequence)} parses with one Ctx and buffer equal fresh parses")

    def test_walk_depth_measured(self):
        # The second pass is not proven to nest no deeper than the recognizer
        # (a memo hit can sit deeper than the rule's first evaluation), so the
        # depth check of ast_rule is a real limit. Measure the difference.
        with tempfile.TemporaryDirectory() as tmp:
            plain = Runner(self.grammar, ("lojban_text",), pathlib.Path(tmp), wasm=False)
            recognizer = plain.run([(0, v, 0, UNLIMITED_DEPTH, U64_MAX) for v in self.inputs],
                                   wasm=False)
        deeper = 0
        for value, (code, work, peak), ast in zip(self.inputs, recognizer, self.unlimited):
            self.assertEqual(code, ast[0], value)
            self.assertGreaterEqual(ast[2], peak, value)  # both passes vs the recognizer
            self.assertGreaterEqual(ast[1], work, value)
            deeper += ast[2] > peak
        print(f"  walk depth: deeper than the recognizer on {deeper} of {len(self.inputs)} inputs")

    def test_small_grammar_by_hand(self):
        # From test_peg_oracle: `b` fails after `w` matched, so its leaf must
        # not appear; `&d` records nothing; `w` is atomic.
        rules = ("s <- a (b / c) &d e? !.\na <- w [ ]\nw <- [x]+\n"
                 "b <- w [!]\nc <- w [?]\nd <- w\ne <- w\n")
        grammar = Grammar(rules)
        ids = {"a": 0, "b": 1, "c": 2, "d": 3, "e": 4, "s": 5, "w": 6}
        source = render_recursive(Grammar(rules), ("s",), ast=(ids, {"w"}))
        with tempfile.TemporaryDirectory() as tmp:
            runner = AstRunner(source, pathlib.Path(tmp))
            got = runner.run([(b"xx x?xxx", UNLIMITED_DEPTH, U64_MAX, 64),
                              (b"xx x", UNLIMITED_DEPTH, U64_MAX, 64)])
        # s(0..8)[ a(0..3)[ w(0..2) ] c(3..5)[ w(3..4) ] e(5..8)[ w(5..8) ] ]
        want = [10, 0, 0, 0, 12, 0, 13, 2, 1, 3, 4, 3, 12, 3, 13, 4, 5, 5,
                8, 5, 12, 5, 13, 8, 9, 8, 11, 8]
        self.assertEqual((got[0][0], got[0][3], got[0][4]), (8, False, want))
        self.assertEqual((got[1][0], got[1][3], got[1][4]), (-1, False, []))
        tree = AstParser(grammar, b"xx x?xxx", set(ids), {"w"}).ast("s")
        self.assertEqual(ast_events(tree[1], ids), want)

    def test_peek_diff_rules_keep_their_children(self):
        # Review of #117: only PUSH and POP-EQ bodies record nothing; a
        # PEEK-DIFF rule is ordinary, recorded or passing children up.
        rules = ("root <- open mid* close\nopen <- w [ ] #: PUSH\n"
                 "mid <- !close x [ ] #: PEEK-DIFF\nclose <- w [ ] #: POP-EQ\n"
                 "w <- [abc]+\nx <- [abc]+\n")
        grammar = Grammar(rules)
        value = b"a b c a "
        for ids in ({"root": 0, "mid": 1, "x": 2}, {"root": 0, "x": 2},
                    {"root": 0, "open": 1, "close": 3, "w": 4, "x": 2}, {"root": 0}):
            with self.subTest(ids=ids), tempfile.TemporaryDirectory() as tmp:
                source = render_recursive(grammar, ("root",), ast=(ids, set()))
                got = AstRunner(source, pathlib.Path(tmp)).run([(value, UNLIMITED_DEPTH, U64_MAX, 256)])
                end, _stack, nodes = AstParser(grammar, value, set(ids), set()).rule_state("root", 0, ())
                self.assertEqual((got[0][0], got[0][4]), (end, ast_events(nodes, ids)))
        # By hand for the first id table: root[ mid[ x ] mid[ x ] ].
        self.assertEqual(ast_events(AstParser(grammar, value, {"root", "mid", "x"}, set())
                                    .rule_state("root", 0, ())[2], {"root": 0, "mid": 1, "x": 2}),
                         [0, 0, 2, 2, 4, 2, 5, 3, 3, 4, 2, 4, 4, 4, 5, 5, 3, 6, 1, 8])

    def test_negative_controls(self):
        # Each mutation of the event recording must change some result.
        sample = [v for v, (c, *_) in zip(self.inputs, self.unlimited) if c >= 0][:300]
        want = self.runner.run([(v, UNLIMITED_DEPTH, U64_MAX, PRODUCTION_AST_CAP) for v in sample],
                               wasm=False)
        whole = {
            "leaves not recorded": ("        self.put([id << 1, pos as u32, (id << 1) | 1, end as u32]);",
                                    "        let _ = (id, pos, end);"),
            "exit tag without the exit bit": ("        self.put([(id << 1) | 1, end as u32]);",
                                              "        self.put([id << 1, end as u32]);"),
            "overflow dropped silently": ("            None => self.truncated = true,",
                                          "            None => {}"),
            "events kept after a non-match or stop": (
                "        a.len = 0;\n        a.truncated = false;\n    }\n", "    }\n"),
        }

        def in_walkers(edit):
            """Apply `edit` to the walk_N functions only, not to the recognizers."""
            def mutate(source):
                return "\n\n".join(edit(block) if block.startswith("fn walk_") else block
                                    for block in source.split("\n\n"))
            return mutate

        def edit_optional(block):  # `e?`: always walk `e`, even when it did not match
            if block.endswith("    Ok(pos)\n}") and "while " not in block and block.count("if ") == 1:
                return block.replace(".is_some() {", ".is_some() || true {")
            return block

        def edit_choice(block):  # skip unrecorded alternatives that matched
            if block.endswith("    Err(Stop::NoProgress)\n}"):
                return "\n".join(line.replace("? {", "?.filter(|_| false) {")
                                  if line.startswith("    if let Some(end) = ") else line
                                  for line in block.split("\n"))
            return block

        def edit_recorded_choice(block):  # take the first recorded alternative unchecked
            if block.endswith("    Err(Stop::NoProgress)\n}"):
                return block.replace(".is_some() {\n        return Ok(",
                                     ".is_some() || true {\n        return Ok(", 1)
            return block

        walkers = {
            "repetition walked once": in_walkers(lambda b: b.replace("    while ", "    if ")),
            "optional always walked": in_walkers(edit_optional),
            "matching unrecorded alternative skipped": in_walkers(edit_choice),
            "first recorded alternative taken unchecked": in_walkers(edit_recorded_choice),
            "walker delimiter spans the whole PUSH match": in_walkers(
                lambda b: b.replace("let d: &[u8] = &s[open..word];", "let d: &[u8] = &s[open..pos.max(word)];")),
        }
        cases = [(v, UNLIMITED_DEPTH, U64_MAX, PRODUCTION_AST_CAP) for v in sample]
        cases += [(v, UNLIMITED_DEPTH, U64_MAX, len(w[4]) - 2) for v, w in zip(sample, want) if w[4]][:50]
        cases += [(v, UNLIMITED_DEPTH, w[1] - 1, PRODUCTION_AST_CAP) for v, w in zip(sample, want)][:50]
        zoi_cases = [v for v in self.inputs if b"zoi" in v.lower() or b"la'o" in v.lower()][:200]
        cases += [(v, UNLIMITED_DEPTH, U64_MAX, PRODUCTION_AST_CAP) for v in zoi_cases]
        want = self.runner.run(cases, wasm=False)
        mutants = {}
        for label, (old, new) in whole.items():
            self.assertEqual(self.source.count(old), 1, label)
            mutants[label] = self.source.replace(old, new)
        for label, mutate in walkers.items():
            mutants[label] = mutate(self.source)
        for label, mutant in mutants.items():
            with self.subTest(label), tempfile.TemporaryDirectory() as tmp:
                self.assertNotEqual(mutant, self.source, label)
                runner = AstRunner(mutant, pathlib.Path(tmp), wasm=False)
                try:
                    got = runner.run(cases, wasm=False)
                except subprocess.CalledProcessError:
                    print(f"  mutation {label!r}: detected (runner stopped)")
                    continue  # a crash is a detection too
                self.assertNotEqual(got, want, f"{label} not detected")
                differ = sum(g != w for g, w in zip(got, want))
                print(f"  mutation {label!r}: detected ({differ} of {len(cases)} results differ)")

    def test_refuses_bad_ast_specs(self):
        grammar = Grammar("root <- x\nx <- [x]\n")
        for ids, atomic, message in [({"nope": 0}, set(), "not in the grammar"),
                                     ({"root": 0}, {"x"}, "atomic AST rules without an id"),
                                     ({"root": -1}, set(), "out of range"),
                                     ({"root": 0, "x": 0}, set(), "duplicate")]:
            with self.subTest(ids=ids, atomic=atomic), self.assertRaisesRegex(ValueError, message):
                render_recursive(grammar, ("root",), ast=(ids, atomic))


if __name__ == "__main__":
    unittest.main()
