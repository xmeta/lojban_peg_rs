#!/usr/bin/env python3
"""Compare the recursive PEG->Rust AOT closure with every production start rule (#40, #41).

Development-only: production is not switched. Without options, checks that the
generated `lojban_text` (with ZOI scopes), `lujvo`, `fuhivla`, `gismu`, `BRIVLA`,
`CMEVLA` and `CMAVO`, generated together as one closure, give the same verdict
and end position as the seven production `StartRule`s on the repository word
inputs and the seeded text corpus, except where one side stops at its resource
limit. AST events are compared in test_peg_aot_ast.py. The options add the
measurements recorded in VALIDATION.md:

  --bench  ns per input: production, generated, and generated with every rule
           memoized (the #40 unit 1 layout, as a baseline), and lojban_text with
           AST events on both sides; Native, release build
  --stack  smallest stack that runs the deepest inputs (Native and Wasm), and
           for the deepest accepted texts with and without AST events
  --size   wasm32 sizes of the generated closure (with the AST walk) and the
           production library
"""

import argparse
import os
import pathlib
import re
import subprocess
import sys
import tempfile
from collections import Counter

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))

from audit_text_peg import AstSpec, corpus, run_rust_rules  # noqa: E402
from generate_peg_aot import ROOT, render_recursive  # noqa: E402
from peg_oracle import Grammar  # noqa: E402
from test_peg_aot_recursive import (  # noqa: E402
    COMMON, DEFAULT_MAX_DEPTH, STOP, U64_MAX, Runner, repository_inputs)

# Index i is StartRule id i: LojbanText, Lujvo, Fuhivla, Gismu, Brivla, Cmevla, Cmavo.
ROOTS = ("lojban_text", "lujvo", "fuhivla", "gismu", "BRIVLA", "CMEVLA", "CMAVO")
START_RULES = tuple(range(len(ROOTS)))
TEXTS, SEED = 3000, 20261218  # the seeded corpus of test_peg_aot_zoi.py
LONG = ([b"a" * n for n in (100, 1000, 4000)] + [b"y" * n for n in (100, 1000, 4000)]
        + [b"ai" * n for n in (50, 500, 2000)])
# Deep text: nested sumti, ke groups and parentheses (each below 4,000 bytes).
TEXT_LONG = ([b"lo " * n + b"broda" for n in (100, 1000, 1300)]
             + [b"ke " * n + b"broda" for n in (100, 1000)]
             + [b"to " * n + b"mi" for n in (100, 1000)])


# The only resource stops the comparison accepts (all RecursionLimit), by
# (root, input). With an unlimited budget and a full memo, any other stop, a
# stop on another input, or a missing expected stop counts as "differ".
# The generated depth limit counts rule calls; production counts its own
# nesting and stops earlier on deep text (lo 1000, ke 100). On all of the
# production-only stops the generated verdict equals the stateful PEG oracle.
_SHORT = ("lojban_text", "lujvo", "fuhivla", "BRIVLA", "CMEVLA", "CMAVO")  # gismu fails early
_AI = ("lojban_text", "lujvo", "BRIVLA", "CMAVO")
EXPECTED_STOPS = {
    # fuhivla has no cluster in the first five letters of `a` or `ai` runs and fails at once.
    "generated": ({(root, b"a" * 4000) for root in _SHORT if root != "fuhivla"}
                  | {(root, b"y" * 4000) for root in _SHORT}
                  | {("CMEVLA", b"ai" * 2000)}),
    "production": ({(root, b"ai" * 500) for root in _AI}
                   | {("lojban_text", TEXT_LONG[1]), ("lojban_text", TEXT_LONG[3])}),
    "both": ({(root, b"ai" * 2000) for root in _AI}
             | {("lojban_text", TEXT_LONG[i]) for i in (2, 4, 6)}),
}


def ast_spec(grammar):
    spec = AstSpec(grammar, (ROOT / "grammar/lojban.peg").read_text(encoding="utf-8"))
    return spec.ids, spec.atomic


def texts(grammar):
    return sorted(set(corpus(grammar, TEXTS, SEED)))


def verdicts(grammar, tmp):
    """Return (case count, Counter of outcomes, examples); 'differ' must be 0."""
    inputs = sorted(set(repository_inputs(grammar)) | set(texts(grammar))) + LONG + TEXT_LONG
    cases = [(i, value, 0, DEFAULT_MAX_DEPTH, U64_MAX)
             for value in inputs for i in range(len(ROOTS))]
    generated = Runner(grammar, ROOTS, tmp).run(cases)  # Native and Wasm agree
    production = run_rust_rules([(START_RULES[i], value) for i, value, *_ in cases])
    outcomes, examples, seen = Counter(), {}, {side: set() for side in EXPECTED_STOPS}
    for (i, value, *_), (code, _, _), fields in zip(cases, generated, production):
        end, limit = int(fields[0]), fields[1]
        key = (ROOTS[i], value)
        generated_stop = code in STOP
        production_stop = limit != "None"
        if generated_stop or production_stop:
            side = ("both" if generated_stop and production_stop
                    else "generated" if generated_stop else "production")
            seen[side].add(key)
            recursion = ((not generated_stop or STOP[code] == "RecursionLimit")
                         and (not production_stop or limit == "Some(RecursionLimit)"))
            kind = (f"{side} RecursionLimit" if recursion and key in EXPECTED_STOPS[side]
                    else "differ")
        else:
            kind = "agree" if code == end else "differ"
        outcomes[kind] += 1
        if kind != "agree":
            examples.setdefault((ROOTS[i], kind), (value[:24], len(value), code, end, limit))
    # Every expected stop must still occur, so a change on either side shows up.
    for side, expected in EXPECTED_STOPS.items():
        outcomes["differ"] += len(expected - seen[side])
    return len(cases), outcomes, examples


BENCH_MAIN = r'''
#[allow(dead_code)]
mod generated;
#[allow(dead_code)] // every rule memoized (the #40 unit 1 layout), as a baseline
mod baseline;
use lojban_peg_rs::{LojbanParser, StartRule};
use std::hint::black_box;
use std::io::{self, BufRead};
use std::time::Instant;

const RULES: [StartRule; 7] = [StartRule::LojbanText, StartRule::Lujvo, StartRule::Fuhivla,
                               StartRule::Gismu, StartRule::Brivla, StartRule::Cmevla,
                               StartRule::Cmavo];
const AST_CAP: usize = 32_768; // production's event capacity

macro_rules! entry {
    ($name:ident, $m:ident) => {
        fn $name(i: usize, c: &mut $m::Ctx<'_>, s: &[u8]) -> i64 {
            let r = match i {
                0 => $m::parse_0(c, s, 0), 1 => $m::parse_1(c, s, 0),
                2 => $m::parse_2(c, s, 0), 3 => $m::parse_3(c, s, 0),
                4 => $m::parse_4(c, s, 0), 5 => $m::parse_5(c, s, 0),
                _ => $m::parse_6(c, s, 0),
            };
            match r { Ok(Some(p)) => p as i64, Ok(None) => -1, Err(_) => -2 }
        }
    };
}
entry!(generated, generated);
entry!(baseline, baseline);

/// Best of 5 runs of `reps` passes over `inputs`, in ns per input.
fn best(reps: usize, inputs: &[Vec<u8>], mut f: impl FnMut(&[u8]) -> i64) -> f64 {
    let mut best = u128::MAX;
    for _ in 0..5 {
        let t = Instant::now();
        let mut sum = 0i64;
        for _ in 0..reps {
            for w in inputs { sum += f(black_box(w)); }
        }
        black_box(sum);
        best = best.min(t.elapsed().as_nanos());
    }
    best as f64 / (reps * inputs.len()) as f64
}

fn main() {
    // Lines are "w <hex>" (word rules) or "t <hex>" (lojban_text).
    let (mut words, mut texts) = (Vec::new(), Vec::new());
    for line in io::stdin().lock().lines() {
        let line = line.unwrap().into_bytes();
        let value: Vec<u8> = line[2..].chunks_exact(2).map(|pair|
            u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap()).collect();
        if line[0] == b't' { texts.push(value) } else { words.push(value) }
    }
    let reps: usize = std::env::args().nth(1).unwrap().parse().unwrap();
    let longest = words.iter().chain(&texts).map(|w| w.len()).max().unwrap();
    let mut memo = vec![0u32; baseline::memo_len(longest).unwrap()];  // the larger table
    let mut events = vec![0u32; AST_CAP];
    let mut parser = LojbanParser::new();
    for (i, rule) in RULES.iter().enumerate() {
        let inputs = if i == 0 { &texts } else { &words };
        let p = best(reps, inputs, |w| parser.parse_bytes(w, *rule) as i64);
        let g = best(reps, inputs, |w| {
            let mut c = generated::Ctx::new(generated::DEFAULT_MAX_DEPTH, u64::MAX, &mut memo);
            generated(i, &mut c, w)
        });
        let b = best(reps, inputs, |w| {
            let mut c = baseline::Ctx::new(baseline::DEFAULT_MAX_DEPTH, u64::MAX, &mut memo);
            baseline(i, &mut c, w)
        });
        println!("{:?}\t{:.1}\t{:.1}\t{:.2}\t{:.1}\t{:.2}", rule, p, g, g / p, b, b / p);
    }
    // AST events: production's AST mode against the generated two-pass walk.
    let p = best(reps, &texts, |w| {
        let end = parser.parse_bytes_ast(w, StartRule::LojbanText) as i64;
        end + parser.ast_slice().len() as i64
    });
    let g = best(reps, &texts, |w| {
        let mut c = generated::Ctx::new(generated::DEFAULT_MAX_DEPTH, u64::MAX, &mut memo);
        let mut a = generated::Ast::new(&mut events);
        let end = match generated::parse_ast_0(&mut c, w, 0, &mut a) {
            Ok(Some(p)) => p as i64,
            Ok(None) => -1,
            Err(_) => -2,
        };
        end + a.events().len() as i64
    });
    println!("LojbanText AST\t{:.1}\t{:.1}\t{:.2}\t-\t-", p, g, g / p);
}
'''


def bench(grammar, tmp, source):
    words = [v for v in repository_inputs(grammar) if re.fullmatch(rb"[a-z',.]{2,}", v)]
    lines = texts(grammar)
    project = tmp / "bench"
    (project / "src").mkdir(parents=True)
    dep = str(ROOT).replace("\\", "/")
    (project / "Cargo.toml").write_text(
        f'[package]\nname = "aot_bench"\nversion = "0.0.0"\nedition = "2021"\n'
        f'[dependencies]\nlojban_peg_rs = {{ path = "{dep}" }}\n[workspace]\n', encoding="utf-8")
    (project / "src/generated.rs").write_text(source, encoding="utf-8")
    (project / "src/baseline.rs").write_text(render_recursive(grammar, ROOTS, memoize_all=True),
                                             encoding="utf-8")
    (project / "src/main.rs").write_text(BENCH_MAIN, encoding="utf-8")
    subprocess.run(["cargo", "build", "--release", "-q"], cwd=project, check=True, timeout=900)
    exe = project / "target/release" / ("aot_bench.exe" if os.name == "nt" else "aot_bench")
    payload = ("".join(f"w {w.hex()}\n" for w in words)
               + "".join(f"t {t.hex()}\n" for t in lines))
    out = subprocess.run([str(exe), "20"], input=payload, text=True,
                         capture_output=True, check=True, timeout=1800).stdout
    print(f"bench: {len(words)} word inputs, {len(lines)} texts for lojban_text, "
          f"best of 5 x 20 reps (ns/input)")
    print("rule\tproduction\tgenerated\tratio\tall-memoized\tratio")
    print(out, end="")


STACK_NATIVE = r'''
#[allow(dead_code)] // the harness uses only part of the generated API
mod generated;
COMMON
fn main() {
    let stack: usize = std::env::args().nth(1).unwrap().parse().unwrap();
    std::thread::Builder::new().stack_size(stack).spawn(|| {
        let mut memo = vec![0u32; generated::memo_len(4000).unwrap()];
        for value in [[b'a'; 4000].to_vec(), [b'y'; 4000].to_vec(), b"ai".repeat(2000),
                      b"lo ".repeat(1333)] {
            for i in 0..ROOTS {
                let mut c = generated::Ctx::new(generated::DEFAULT_MAX_DEPTH, u64::MAX, &mut memo);
                let r = match i { ARMS _ => unreachable!() };
                std::hint::black_box(code(r));
            }
        }
    }).unwrap().join().unwrap();
}
'''

STACK_WASM = r'''
#![no_std]
#[allow(dead_code)] // the harness uses only part of the generated API
mod generated;
COMMON
const LEN: usize = 4000;
const MEMO_LEN: usize = match generated::memo_len(LEN) {
    Some(n) => n,
    None => panic!("memo size"),
};
static mut MEMO: [u32; MEMO_LEN] = [0; MEMO_LEN];
static mut INPUT: [u8; LEN] = [0; LEN];
#[panic_handler]
fn panic(_: &core::panic::PanicInfo<'_>) -> ! { core::arch::wasm32::unreachable() }
/// Runs a*4000, y*4000, ai*2000 and (lo )*1333 on every root with depth limit `depth`;
/// returns the peak depth reached. Overflowing the shadow stack in linear
/// memory traps (it is placed first); the engine's own call stack is separate.
#[no_mangle]
pub extern "C" fn deepest(depth: u32) -> u32 {
    let mut peak = 0;
    for pattern in [&b"a"[..], b"y", b"ai", b"lo "] {
        // Single-threaded: no other reference to INPUT or MEMO exists here.
        let input = unsafe { &mut *core::ptr::addr_of_mut!(INPUT) };
        for (k, b) in input.iter_mut().enumerate() { *b = pattern[k % pattern.len()]; }
        let s: &[u8] = &input[..LEN / pattern.len() * pattern.len()];
        for i in 0..ROOTS {
            let memo = unsafe { &mut *core::ptr::addr_of_mut!(MEMO) };
            let mut c = generated::Ctx::new(depth, u64::MAX, memo);
            let r = match i { ARMS _ => unreachable!() };
            core::hint::black_box(code(r));
            peak = peak.max(c.peak_depth());
        }
    }
    peak
}
'''


def smallest(works, low, high):
    """Smallest value in (low, high] for which works() holds, to 4 KiB."""
    assert works(high), "upper bound too small"
    while high - low > 4096:
        mid = (low + high) // 2 // 4096 * 4096
        if mid <= low:
            break
        low, high = (low, mid) if works(mid) else (mid, high)
    return high


def stack(grammar, tmp, source):
    arms = " ".join(f"{i} => generated::parse_{i}(&mut c, &value, 0)," for i in range(len(ROOTS)))
    (tmp / "generated.rs").write_text(source, encoding="utf-8")
    native = STACK_NATIVE.replace("COMMON", COMMON).replace("ARMS", arms).replace(
        "0..ROOTS", f"0..{len(ROOTS)}")
    (tmp / "stack.rs").write_text(native, encoding="utf-8")
    exe = tmp / ("stack.exe" if os.name == "nt" else "stack")
    subprocess.run(["rustc", "--edition=2021", "-O", str(tmp / "stack.rs"), "-o", str(exe)],
                   check=True, timeout=300)

    def native_ok(size):
        return subprocess.run([str(exe), str(size)], capture_output=True, timeout=120).returncode == 0

    native_need = smallest(native_ok, 0, 64 << 20)
    wasm_arms = " ".join(f"{i} => generated::parse_{i}(&mut c, s, 0)," for i in range(len(ROOTS)))
    wasm_src = STACK_WASM.replace("COMMON", COMMON).replace("ARMS", wasm_arms).replace(
        "0..ROOTS", f"0..{len(ROOTS)}")
    (tmp / "stack_wasm.rs").write_text(wasm_src, encoding="utf-8")
    script = ("const {readFileSync}=require('fs');"
              "WebAssembly.instantiate(readFileSync(process.argv[1])).then(({instance})=>"
              "console.log(instance.exports.deepest(Number(process.argv[2]))))")

    def wasm_ok(size):
        out = tmp / f"stack_{size}.wasm"
        subprocess.run(["rustc", "--edition=2021", "-O", "--target", "wasm32-unknown-unknown",
                        "--crate-type", "cdylib", "-C", "panic=abort",
                        "-C", f"link-arg=-zstack-size={size}", str(tmp / "stack_wasm.rs"),
                        "-o", str(out)], check=True, timeout=300)
        run = subprocess.run(["node", "-e", script, str(out), str(DEFAULT_MAX_DEPTH)],
                             capture_output=True, text=True, timeout=120)
        return run.returncode == 0 and int(run.stdout) == DEFAULT_MAX_DEPTH

    wasm_need = smallest(wasm_ok, 0, 1 << 20)
    # Engine call stack (node defaults): deepest limit that still runs with the
    # default 1 MiB shadow stack. Inputs of 4000 bytes reach at most ~8000 levels.
    default = tmp / "stack_default.wasm"
    subprocess.run(["rustc", "--edition=2021", "-O", "--target", "wasm32-unknown-unknown",
                    "--crate-type", "cdylib", "-C", "panic=abort", str(tmp / "stack_wasm.rs"),
                    "-o", str(default)], check=True, timeout=300)

    def engine_ok(depth):
        run = subprocess.run(["node", "-e", script, str(default), str(depth)],
                             capture_output=True, text=True, timeout=120)
        return run.returncode == 0

    low, high = DEFAULT_MAX_DEPTH, 8192
    assert engine_ok(low)
    if engine_ok(high):
        engine = f">= {high}"
    else:
        while high - low > 1:
            mid = (low + high) // 2
            low, high = (mid, high) if engine_ok(mid) else (low, mid)
        engine = str(low)
    print(f"stack at depth {DEFAULT_MAX_DEPTH} (a*4000, y*4000, ai*2000, (lo )*1333; "
          f"{len(ROOTS)} roots):")
    print(f"  Native: {native_need} bytes ({native_need / DEFAULT_MAX_DEPTH:.0f} B/level)")
    print(f"  Wasm:   {wasm_need} bytes of the 1 MiB default "
          f"({wasm_need / DEFAULT_MAX_DEPTH:.0f} B/level, shadow stack in linear memory)")
    print(f"  Wasm engine (node defaults): depth limits up to {engine} run without overflow")
    ast_stack(tmp, source)


# Deepest accepted texts found at the default depth limit (peaks 2043 and
# 2034 of 2048): the AST walk runs only after a match, so the deep inputs of
# the recognizer stack measurement (all stopped or rejected) never reach it.
AST_DEEP = (b"ke " * 286 + b"broda" + b" ke'e" * 286, b"lu " * 95 + b"mi" + b" li'u" * 95)

STACK_AST_NATIVE = r'''
#[allow(dead_code)] // the harness uses only part of the generated API
mod generated;
COMMON
const INPUTS: [&[u8]; 2] = [INPUT_A, INPUT_B];
fn main() {
    let mut args = std::env::args().skip(1);
    let stack: usize = args.next().unwrap().parse().unwrap();
    let ast = args.next().unwrap() == "ast";
    std::thread::Builder::new().stack_size(stack).spawn(move || {
        let mut memo = vec![0u32; generated::memo_len(4000).unwrap()];
        let mut buf = vec![0u32; 1 << 16];
        for s in INPUTS {
            let mut c = generated::Ctx::new(generated::DEFAULT_MAX_DEPTH, u64::MAX, &mut memo);
            let mut a = generated::Ast::new(&mut buf);
            let r = if ast { generated::parse_ast_0(&mut c, s, 0, &mut a) }
                    else { generated::parse_0(&mut c, s, 0) };
            assert_eq!(code(r), s.len() as i64);
            assert!(!ast || !a.events().is_empty());
            println!("{}", c.peak_depth());
        }
    }).unwrap().join().unwrap();
}
'''

STACK_AST_WASM = r'''
#![no_std]
#[allow(dead_code)] // the harness uses only part of the generated API
mod generated;
COMMON
const INPUTS: [&[u8]; 2] = [INPUT_A, INPUT_B];
const MEMO_LEN: usize = match generated::memo_len(4000) {
    Some(n) => n,
    None => panic!("memo size"),
};
static mut MEMO: [u32; MEMO_LEN] = [0; MEMO_LEN];
static mut BUF: [u32; 1 << 16] = [0; 1 << 16];
#[panic_handler]
fn panic(_: &core::panic::PanicInfo<'_>) -> ! { core::arch::wasm32::unreachable() }
/// Parses both deep accepted texts (with AST events when `ast` is 1); returns
/// 1 when both match to the end. Overflowing the shadow stack traps.
#[no_mangle]
pub extern "C" fn deepest(ast: u32) -> u32 {
    for s in INPUTS {
        // Single-threaded: no other reference to MEMO or BUF exists here.
        let memo = unsafe { &mut *core::ptr::addr_of_mut!(MEMO) };
        let buf = unsafe { &mut *core::ptr::addr_of_mut!(BUF) };
        let mut c = generated::Ctx::new(generated::DEFAULT_MAX_DEPTH, u64::MAX, memo);
        let mut a = generated::Ast::new(buf);
        let r = if ast == 1 { generated::parse_ast_0(&mut c, s, 0, &mut a) }
                else { generated::parse_0(&mut c, s, 0) };
        if code(r) != s.len() as i64 || (ast == 1 && a.events().is_empty()) {
            return 0;
        }
    }
    1
}
'''


def ast_stack(tmp, source):
    """Smallest stacks for the deepest accepted texts: recognizer only and with AST."""
    def fill(template):
        return (template.replace("COMMON", COMMON)
                .replace("INPUT_A", "b\"" + AST_DEEP[0].decode().replace('"', '\\"') + "\"")
                .replace("INPUT_B", "b\"" + AST_DEEP[1].decode().replace('"', '\\"') + "\""))

    (tmp / "generated.rs").write_text(source, encoding="utf-8")
    (tmp / "ast_stack.rs").write_text(fill(STACK_AST_NATIVE), encoding="utf-8")
    exe = tmp / ("ast_stack.exe" if os.name == "nt" else "ast_stack")
    subprocess.run(["rustc", "--edition=2021", "-O", str(tmp / "ast_stack.rs"), "-o", str(exe)],
                   check=True, timeout=300)
    peaks = subprocess.run([str(exe), str(64 << 20), "ast"], capture_output=True, text=True,
                           check=True, timeout=120).stdout.split()
    (tmp / "ast_stack_wasm.rs").write_text(fill(STACK_AST_WASM), encoding="utf-8")
    script = ("const {readFileSync}=require('fs');"
              "WebAssembly.instantiate(readFileSync(process.argv[1])).then(({instance})=>"
              "console.log(instance.exports.deepest(Number(process.argv[2]))))")
    result = {}
    for mode in ("plain", "ast"):
        def native_ok(size):
            return subprocess.run([str(exe), str(size), mode], capture_output=True,
                                  timeout=120).returncode == 0

        def wasm_ok(size):
            out = tmp / f"ast_stack_{mode}_{size}.wasm"
            subprocess.run(["rustc", "--edition=2021", "-O", "--target", "wasm32-unknown-unknown",
                            "--crate-type", "cdylib", "-C", "panic=abort",
                            "-C", f"link-arg=-zstack-size={size}", str(tmp / "ast_stack_wasm.rs"),
                            "-o", str(out)], check=True, timeout=300)
            run = subprocess.run(["node", "-e", script, str(out), str(int(mode == "ast"))],
                                 capture_output=True, text=True, timeout=120)
            return run.returncode == 0 and run.stdout.strip() == "1"

        result[mode] = (smallest(native_ok, 0, 64 << 20), smallest(wasm_ok, 0, 1 << 20))
    print(f"stack of the deepest accepted texts (ke x286, lu x95; peak depths {', '.join(peaks)}):")
    for mode, label in (("plain", "recognizer"), ("ast", "with AST events")):
        native, wasm = result[mode]
        print(f"  {label}: Native {native} bytes, Wasm {wasm} bytes of shadow stack")


SIZE_LIB = r'''
#![no_std]
#[allow(dead_code)] // the harness uses only part of the generated API
mod generated;
#[panic_handler]
fn panic(_: &core::panic::PanicInfo<'_>) -> ! { core::arch::wasm32::unreachable() }
/// Generated closure only: one export per root, memo supplied by the caller.
#[no_mangle]
pub extern "C" fn parse(rule: usize, input: *const u8, len: usize, memo: *mut u32,
                        memo_len: usize) -> i64 {
    let s = unsafe { core::slice::from_raw_parts(input, len) };
    let memo = unsafe { core::slice::from_raw_parts_mut(memo, memo_len) };
    let mut c = generated::Ctx::new(generated::DEFAULT_MAX_DEPTH, u64::MAX, memo);
    let r = match rule { ARMS _ => return -9 };
    match r { Ok(Some(p)) => p as i64, Ok(None) => -1, Err(_) => -2 }
}
/// lojban_text with AST events into a caller buffer; returns the event count.
#[no_mangle]
pub extern "C" fn parse_ast(input: *const u8, len: usize, memo: *mut u32, memo_len: usize,
                            events: *mut u32, cap: usize) -> i64 {
    let s = unsafe { core::slice::from_raw_parts(input, len) };
    let memo = unsafe { core::slice::from_raw_parts_mut(memo, memo_len) };
    let buf = unsafe { core::slice::from_raw_parts_mut(events, cap) };
    let mut c = generated::Ctx::new(generated::DEFAULT_MAX_DEPTH, u64::MAX, memo);
    let mut a = generated::Ast::new(buf);
    match generated::parse_ast_0(&mut c, s, 0, &mut a) {
        Ok(Some(_)) => a.events().len() as i64,
        Ok(None) => -1,
        Err(_) => -2,
    }
}
'''


def size(tmp, source):
    (tmp / "generated.rs").write_text(source, encoding="utf-8")
    arms = " ".join(f"{i} => generated::parse_{i}(&mut c, s, 0)," for i in range(len(ROOTS)))
    (tmp / "size.rs").write_text(SIZE_LIB.replace("ARMS", arms), encoding="utf-8")
    sizes = {}
    for opt in ("3", "z"):
        out = tmp / f"size_{opt}.wasm"
        subprocess.run(["rustc", "--edition=2021", "--target", "wasm32-unknown-unknown",
                        "--crate-type", "cdylib", "-C", "panic=abort", "-C", f"opt-level={opt}",
                        "-C", "lto", "-C", "codegen-units=1", "-C", "strip=symbols",
                        str(tmp / "size.rs"), "-o", str(out)], check=True, timeout=300)
        sizes[opt] = out.stat().st_size
    target = tmp / "target"
    for profile in ("release", "wasm-size"):
        subprocess.run(["cargo", "build", "--profile", profile, "--lib", "-q", "--locked",
                        "--target", "wasm32-unknown-unknown", "--target-dir", str(target)],
                       cwd=ROOT, check=True, timeout=900)
    production = {p: (target / "wasm32-unknown-unknown" / p / "lojban_peg_rs.wasm").stat().st_size
                  for p in ("release", "wasm-size")}
    print("wasm32 size (bytes):")
    print(f"  generated closure, {len(ROOTS)} roots and the lojban_text AST walk: "
          f"opt-level=3 {sizes['3']}, opt-level=z {sizes['z']}")
    print(f"  production library (whole parser): release {production['release']}, "
          f"wasm-size {production['wasm-size']}")


def main():
    parser = argparse.ArgumentParser(description=__doc__,
                                     formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--bench", action="store_true")
    parser.add_argument("--stack", action="store_true")
    parser.add_argument("--size", action="store_true")
    args = parser.parse_args()
    grammar = Grammar((ROOT / "grammar/lojban.peg").read_text(encoding="utf-8"))
    source = render_recursive(grammar, ROOTS, ast=ast_spec(grammar))
    with tempfile.TemporaryDirectory() as tmp:
        tmp = pathlib.Path(tmp)
        (tmp / "verdicts").mkdir()
        count, outcomes, examples = verdicts(grammar, tmp / "verdicts")
        print(f"verdicts: {count} cases ({len(ROOTS)} roots x inputs, position 0)")
        for kind, n in sorted(outcomes.items()):
            print(f"  {kind}: {n}")
        for (root, kind), example in sorted(examples.items()):
            print(f"  e.g. {root} {kind}: {example}")
        if args.bench:
            bench(grammar, tmp, source)
        if args.stack:
            stack(grammar, tmp, source)
        if args.size:
            size(tmp, source)
    return 1 if outcomes["differ"] else 0


if __name__ == "__main__":
    sys.exit(main())
