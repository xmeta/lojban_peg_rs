"""#40: compile the recursive AOT output and compare it with the Python PEG oracle.

Checks, on Native and Wasm:
- every verdict and consumed position equals the oracle's, with no stop;
- resource limits are exact: with the depth and work the parse used it gives
  the same verdict, with one less it stops with that limit (fail closed);
- closures that need ZOI state, zero-progress recursion or nullable
  repetition are refused at generation time.
"""
import itertools
import os
import pathlib
import random
import subprocess
import sys
import tempfile
import threading
import unittest

from analyze_peg_recursion import analyze
from generate_peg_aot import RECURSIVE_ROOTS, ROOT, render_recursive
from peg_oracle import Grammar, lexical_words

UNLIMITED_DEPTH = 100_000
DEFAULT_MAX_DEPTH = 2048  # must equal the generated DEFAULT_MAX_DEPTH
U64_MAX = 2**64 - 1
STOP = {-2: "RecursionLimit", -3: "WorkBudget", -4: "MemoCapacity"}

COMMON = r'''
// The tests pass the same value explicitly; see DEFAULT_MAX_DEPTH below.
const _: u32 = generated::DEFAULT_MAX_DEPTH;
fn code(r: generated::Outcome) -> i64 {
    match r {
        Ok(Some(p)) => p as i64,
        Ok(None) => -1,
        Err(generated::Stop::RecursionLimit) => -2,
        Err(generated::Stop::WorkBudget) => -3,
        Err(generated::Stop::MemoCapacity) => -4,
    }
}
'''

HARNESS = r'''
mod generated;
use std::io::{self, BufRead};
COMMON
fn main() {
    // Unlimited-depth runs nest about 2 levels per byte; do not depend on the
    // platform's main-thread stack (8 MiB on Linux, 1 MiB on Windows).
    std::thread::Builder::new().stack_size(256 << 20).spawn(run).unwrap().join().unwrap();
}

fn run() {
    for line in io::stdin().lock().lines() {
        let line = line.unwrap();
        let f: Vec<_> = line.split('\t').collect();
        assert_eq!(f.len(), 5);
        let (rule, pos): (usize, usize) = (f[0].parse().unwrap(), f[1].parse().unwrap());
        let input: Vec<u8> = f[4].as_bytes().chunks_exact(2).map(|pair|
            u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap()
        ).collect();
        // A negative depth field asks for a memo one entry too short.
        let short = f[2].starts_with('-');
        let mut memo = vec![0u32; generated::memo_len(input.len()) - usize::from(short)];
        let depth = f[2].trim_start_matches('-').parse().unwrap();
        let mut c = generated::Ctx::new(depth, f[3].parse().unwrap(), &mut memo);
        let r = match rule {
            ARMS
            _ => panic!("unknown root"),
        };
        println!("{} {} {}", code(r), c.work(), c.peak_depth());
    }
}
'''

WASM_HARNESS = r'''
#![no_std]
mod generated;
COMMON
const CAPACITY: usize = 4096;
static mut INPUT: [u8; CAPACITY] = [0; CAPACITY];
static mut STATS: [u64; 2] = [0; 2];
static mut MEMO: [u32; generated::memo_len(CAPACITY)] = [0; generated::memo_len(CAPACITY)];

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
pub extern "C" fn parse(rule: usize, pos: usize, len: usize, depth: i64, budget: u64) -> i64 {
    if len > CAPACITY {
        return -9;
    }
    // The single-threaded test driver writes the bounded input before calling parse.
    let input = unsafe { core::slice::from_raw_parts(input_ptr(), len) };
    let need = generated::memo_len(len) - usize::from(depth < 0);
    // Single-threaded driver: no other reference to MEMO exists during this call.
    let memo = unsafe { core::slice::from_raw_parts_mut(core::ptr::addr_of_mut!(MEMO).cast::<u32>(), need) };
    let mut c = generated::Ctx::new(depth.unsigned_abs() as u32, budget, memo);
    let r = match rule {
        ARMS
        _ => return -9,
    };
    unsafe { *stats_ptr() = c.work(); *stats_ptr().add(1) = c.peak_depth() as u64; }
    code(r)
}
'''

WASM_DRIVER = r'''
import { readFileSync } from "node:fs";
const { instance } = await WebAssembly.instantiate(readFileSync(process.argv[2]));
const e = instance.exports;
const lines = readFileSync(0, "utf8").split("\n");
lines.pop();
const out = [];
for (const line of lines) {
    const [rule, pos, depth, budget, hex] = line.split("\t");
    const input = Buffer.from(hex, "hex");
    new Uint8Array(e.memory.buffer, e.input_ptr(), input.length).set(input);
    const r = e.parse(Number(rule), Number(pos), input.length, BigInt(depth), BigInt(budget));
    const stats = new BigUint64Array(e.memory.buffer, e.stats_ptr(), 2);
    out.push(`${r} ${stats[0]} ${stats[1]}`);
}
process.stdout.write(out.join("\n") + "\n");
'''


class Runner:
    """Builds the generated code once for Native and Wasm and runs batches."""

    def __init__(self, grammar, roots, tmp):
        self.roots = roots
        source = render_recursive(grammar, roots)
        assert source == render_recursive(grammar, roots)
        (tmp / "generated.rs").write_text(source, encoding="utf-8")
        arms = "\n".join(f"{i} => generated::parse_{i}(&mut c, &input, pos),"
                         for i in range(len(roots)))
        for name, text in (("runner.rs", HARNESS), ("wasm_runner.rs", WASM_HARNESS)):
            (tmp / name).write_text(text.replace("COMMON", COMMON).replace("ARMS", arms),
                                    encoding="utf-8")
        self.exe = tmp / ("runner.exe" if os.name == "nt" else "runner")
        subprocess.run(["rustc", "--edition=2021", "-D", "warnings", "-O",
                        str(tmp / "runner.rs"), "-o", str(self.exe)], check=True, timeout=300)
        self.wasm = tmp / "recursive.wasm"
        subprocess.run(["rustc", "--edition=2021", "-D", "warnings", "-O",
                        "--target", "wasm32-unknown-unknown", "--crate-type", "cdylib",
                        "-C", "panic=abort", str(tmp / "wasm_runner.rs"), "-o", str(self.wasm)],
                       check=True, timeout=300)
        (tmp / "wasm_driver.mjs").write_text(WASM_DRIVER, encoding="utf-8")
        self.driver = tmp / "wasm_driver.mjs"

    def run(self, cases, wasm=True):
        """cases: (root index, input, pos, depth, budget) -> [(code, work, peak)]."""
        payload = "".join(f"{i}\t{pos}\t{d}\t{b}\t{v.hex()}\n" for i, v, pos, d, b in cases)
        native = subprocess.run([str(self.exe)], input=payload, text=True, capture_output=True,
                                check=True, timeout=600).stdout.splitlines()
        if not wasm:
            return [tuple(int(x) for x in line.split()) for line in native]
        wasm = subprocess.run(["node", str(self.driver), str(self.wasm)], input=payload,
                              text=True, capture_output=True, check=True,
                              timeout=600).stdout.splitlines()
        assert len(native) == len(cases) and len(wasm) == len(cases)
        for case, n, w in zip(cases, native, wasm):
            assert n == w, ("Native/Wasm", self.roots[case[0]], case, n, w)
        return [tuple(int(x) for x in line.split()) for line in native]


def repository_inputs(grammar):
    """Deterministic inputs: exhaustive short strings, word shapes, cmavo, edges."""
    rng = random.Random(40)
    letters = b"bcdfgjklmnprstvxzaeiouy'"
    inputs = {b""} | {bytes([b]) for b in range(256)}
    inputs |= {bytes(p) for p in itertools.product(b"bklnrsaiouy',. ", repeat=2)}
    inputs |= {bytes(p) for p in itertools.product(b"blmsaiuy'", repeat=3)}
    inputs |= {word for word, _ in lexical_words(grammar)}
    consonants, vowels = b"bcdfgjklmnprstvxz", b"aeiou"
    pairs = [b"bl", b"br", b"dj", b"dz", b"fl", b"gl", b"kl", b"kr", b"ml", b"pl",
             b"sk", b"sm", b"sp", b"st", b"tc", b"ts", b"vr", b"zb", b"cp", b"xl"]
    def c():
        return bytes([rng.choice(consonants)])
    def v():
        return bytes([rng.choice(vowels)])
    shapes = [
        lambda: c() + v() + c() + c() + v(),                     # CVCCV
        lambda: rng.choice(pairs) + v() + c() + v(),             # CCVCV
        lambda: c() + v() + c() + rng.choice(pairs) + v(),       # rafsi + gismu-ish
        lambda: rng.choice(pairs) + v() + c() + b"y" + c() + v() + c() + c() + v(),
        lambda: c() + v() + b"'" + v() + c() + rng.choice(pairs) + v(),
        lambda: c() + v() + v() + c() + c() + v() + c() + c() + v(),
        lambda: c() + v() + c() + c() + v() + c() + c() + v() + c() + c() + v(),
        lambda: c() + v() + c() + c() + b"y" + rng.choice(pairs) + v() + c() + v(),
        lambda: c() + v() + c(),                                 # cmevla-ish
        lambda: b"." + c() + v() + c() + v() + c() + b".",
        lambda: c() + v() + b"'" + v(),
        lambda: bytes(rng.choice(letters) for _ in range(rng.randint(1, 12))),
    ]
    for shape in shapes:
        for _ in range(250):
            inputs.add(shape())
    for word in (b"gismu", b"lujvo", b"fu'ivla", b"cmevla", b"klama", b"brivla", b"selbri",
                 b"jbobau", b"lojban", b"djan", b"mi", b"ka'e", b"iy", b"y'y", b"ai,",
                 b"klamrbrivla", b"tcadu", b"spageti", b"xaceru", b"tsaniku",
                 b"zbasu", b"nunkla", b"skami", b"datka", b"bangu"):
        inputs.add(word)
        inputs.add(word + b" ")
        inputs.add(word.upper())
        inputs.add(b"," + word)
    return sorted(inputs)


def deep_oracle(grammar, root, value):
    """The oracle recurses about 4 Python frames per rule level; long vowel runs
    nest about 2 levels per byte, so run it on a thread with a large stack."""
    result = []
    old_limit = sys.getrecursionlimit()
    sys.setrecursionlimit(max(old_limit, 200_000))
    # Windows CPython accepts thread stacks below 256 MiB only.
    old_size = threading.stack_size(255 * 1024 * 1024)
    try:
        worker = threading.Thread(target=lambda: result.append(grammar.parser(value).rule(root, 0)))
        worker.start()
        worker.join()
    finally:
        threading.stack_size(old_size)
        sys.setrecursionlimit(old_limit)
    assert len(result) == 1, "oracle failed"
    return result[0]


class RecursiveAotTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        sys.setrecursionlimit(20000)
        cls.grammar = Grammar((ROOT / "grammar/lojban.peg").read_text(encoding="utf-8"))
        cls.tmp = tempfile.TemporaryDirectory()
        cls.runner = Runner(cls.grammar, RECURSIVE_ROOTS, pathlib.Path(cls.tmp.name))
        cls.rules = len(analyze(cls.grammar, RECURSIVE_ROOTS)["rules"])
        source = render_recursive(cls.grammar, RECURSIVE_ROOTS)
        assert f"pub const DEFAULT_MAX_DEPTH: u32 = {DEFAULT_MAX_DEPTH};" in source

    @classmethod
    def tearDownClass(cls):
        cls.tmp.cleanup()

    def test_differential_and_exact_limits(self):
        inputs = repository_inputs(self.grammar)
        cases = [(i, value, pos, UNLIMITED_DEPTH, U64_MAX)
                 for value in inputs for pos in ((0, 1) if len(value) > 1 else (0,))
                 for i in range(len(RECURSIVE_ROOTS))]
        results = self.runner.run(cases)
        oracle = {}
        for (i, value, pos, _, _), (code, work, peak) in zip(cases, results):
            if value not in oracle:
                oracle[value] = self.grammar.parser(value)
            expected = oracle[value].rule(RECURSIVE_ROOTS[i], pos)
            self.assertEqual(code, expected, (RECURSIVE_ROOTS[i], value, pos))
            self.assertGreaterEqual(work, peak)
            self.assertGreaterEqual(peak, 1)
            self.assertLessEqual(work, self.rules * (len(value) + 1), "memo bound")
        limited, expect = [], []
        for (i, value, pos, _, _), (code, work, peak) in zip(cases, results):
            limited += [(i, value, pos, peak, work), (i, value, pos, peak - 1, U64_MAX),
                        (i, value, pos, UNLIMITED_DEPTH, work - 1),
                        (i, value, pos, -UNLIMITED_DEPTH, U64_MAX)]
            expect += [(code, work, peak), -2, -3, -4]
        for case, got, want in zip(limited, self.runner.run(limited), expect):
            if isinstance(want, tuple):
                self.assertEqual(got, want, ("exact limits", case))
            else:
                self.assertEqual(got[0], want, (STOP[want], case))
        accepted = sum(code >= 0 for code, _, _ in results)
        print(f"Recursive AOT Native/Wasm/PEG differential: {len(cases)} cases "
              f"({accepted} matches), {len(limited)} limit cases, "
              f"{len(render_recursive(self.grammar, RECURSIVE_ROOTS).splitlines())} lines")

    def test_long_inputs_fail_closed_at_default_depth(self):
        # Nesting grows with vowel and y runs. At the Wasm capacity (4096 bytes)
        # the default depth must stop such runs cleanly, never overflow the stack.
        values = [b"y" * 4096, b"a" * 4096, b"ai" * 2048, b"bl" * 2048, b"aiy" * 1365,
                  (b"klama" * 820)[:4096], (b"kla'u" * 820)[:4096], b"'" * 4096,
                  (b"klamrbrivla" * 373)[:4096], (b"sel" * 1366)[:4096],
                  b"a" * 1000, b"ai" * 500]
        unlimited = [(i, v, 0, UNLIMITED_DEPTH, U64_MAX)
                     for v in values for i in range(len(RECURSIVE_ROOTS))]
        free = self.runner.run(unlimited, wasm=False)  # native runner: 256 MiB thread stack
        default = [(i, v, 0, DEFAULT_MAX_DEPTH, U64_MAX) for i, v, *_ in unlimited]
        stopped = 0
        for case, (code, work, peak), (free_code, _, free_peak) in zip(
                default, self.runner.run(default), free):
            root, value = RECURSIVE_ROOTS[case[0]], case[1]
            self.assertEqual(free_code, deep_oracle(self.grammar, root, value), (root, value[:8]))
            self.assertLessEqual(work, self.rules * (len(value) + 1), "memo bound")
            if free_peak <= DEFAULT_MAX_DEPTH:
                self.assertEqual((code, peak), (free_code, free_peak), (root, value[:8]))
            else:
                self.assertEqual(code, -2, (root, value[:8]))
                stopped += 1
        print(f"Recursive AOT long inputs: {len(default)} cases, "
              f"{stopped} stopped at depth {DEFAULT_MAX_DEPTH}")

    def test_refuses_unsupported_closure(self):
        for source, message in [
            ("root <- next #: PUSH\nnext <- [a]", "stateful"),
            ("root <- next\nnext <- root / [a]", "zero-progress"),
            ("root <- [a] root / next\nnext <- next2\nnext2 <- next [b] / [c]",
             "zero-progress"),
            ("root <- ([a]?)*", "nullable"),
            ("root <- next+\nnext <- ![a]", "nullable"),
        ]:
            with self.subTest(source=source), self.assertRaisesRegex(ValueError, message):
                render_recursive(Grammar(source), ("root",))
        with self.assertRaisesRegex(ValueError, "stateful"):
            render_recursive(self.grammar, ("lojban_text",))
        for roots in ((), ("root", "root"), ("missing",)):
            with self.subTest(roots=roots), self.assertRaises(ValueError):
                render_recursive(Grammar("root <- [a]"), roots)

    def test_cli_determinism_across_processes(self):
        grammar_path = ROOT / "grammar/lojban.peg"
        with tempfile.TemporaryDirectory() as temp:
            outputs = []
            for seed in ("1", "297", "42"):
                out = pathlib.Path(temp) / f"generated-{seed}.rs"
                subprocess.run([sys.executable, str(ROOT / "scripts/generate_peg_aot.py"),
                                "--recursive", "--grammar", str(grammar_path), "--out", str(out)],
                               env={**os.environ, "PYTHONHASHSEED": seed}, check=True, timeout=60)
                outputs.append(out.read_bytes())
            expected = render_recursive(self.grammar, RECURSIVE_ROOTS).encode("utf-8")
            self.assertEqual(outputs, [expected] * 3)

    def test_progressing_recursion(self):
        # Right recursion consumes before recursing, so it is accepted.
        grammar = Grammar("root <- [a] root / [b]\nnest <- [(] nest? [)]")
        with tempfile.TemporaryDirectory() as tmp:
            runner = Runner(grammar, ("root", "nest"), pathlib.Path(tmp))
            values = [b"b", b"ab", b"a" * 100 + b"b", b"a" * 100, b"()", b"(())",
                      b"(" * 50 + b")" * 50, b"(" * 50 + b")" * 49]
            cases = [(i, v, 0, UNLIMITED_DEPTH, U64_MAX) for v in values for i in range(2)]
            got = runner.run(cases)
            for case, (code, _, _) in zip(cases, got):
                want = grammar.parser(case[1]).rule(("root", "nest")[case[0]], 0)
                self.assertEqual(code, want, case)
            self.assertEqual(got[4][0], 101)           # a^100 b
            self.assertEqual(got[4][2], 101)           # one level per a
            deep = runner.run([(0, b"a" * 100 + b"b", 0, 100, U64_MAX)])
            self.assertEqual(deep[0][0], -2)           # fails closed, not a verdict


if __name__ == "__main__":
    unittest.main()
