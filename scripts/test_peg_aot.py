"""Compile the experimental AOT output and compare it with the Python PEG oracle."""
import itertools
import pathlib
import subprocess
import tempfile
import unittest

from generate_peg_aot import PILOT_ROOTS, ROOT, dependency_order, render
from peg_oracle import Grammar

HARNESS = r'''
mod generated;
use std::io::{self, BufRead};
fn main() {
    for line in io::stdin().lock().lines() {
        let line = line.unwrap();
        let fields: Vec<_> = line.split('\t').collect();
        assert_eq!(fields.len(), 3);
        let rule: usize = fields[0].parse().unwrap();
        let pos: usize = fields[1].parse().unwrap();
        let input: Vec<u8> = fields[2].as_bytes().chunks_exact(2).map(|pair|
            u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap()
        ).collect();
        let result = match rule {
            ARMS
            _ => panic!("unknown root"),
        };
        println!("{}", result.map_or(-1, |p| p as i64));
    }
}
'''


WASM_HARNESS = r'''
#![no_std]
mod generated;
const CAPACITY: usize = 4096;
static mut INPUT: [u8; CAPACITY] = [0; CAPACITY];

#[panic_handler]
fn panic(_: &core::panic::PanicInfo<'_>) -> ! {
    core::arch::wasm32::unreachable()
}

#[no_mangle]
pub extern "C" fn input_ptr() -> *mut u8 {
    core::ptr::addr_of_mut!(INPUT).cast::<u8>()
}

#[no_mangle]
pub extern "C" fn parse(rule: usize, pos: usize, len: usize) -> i32 {
    if len > CAPACITY || pos > len {
        return -1;
    }
    // The single-threaded test driver writes the bounded input before calling parse.
    let input = unsafe { core::slice::from_raw_parts(input_ptr(), len) };
    let result = match rule {
        ARMS
        _ => return -1,
    };
    result.map_or(-1, |p| p as i32)
}
'''

WASM_DRIVER = r'''
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
const { instance } = await WebAssembly.instantiate(readFileSync(process.argv[2]));
const e = instance.exports;
assert.equal(e.parse(0, 0, 4097), -1);
assert.equal(e.parse(0, 1, 0), -1);
assert.equal(e.parse(0xffffffff, 0, 0), -1);
const lines = readFileSync(0, "utf8").split("\n");
assert.equal(lines.pop(), "");
for (const line of lines) {
    const [rule, pos, hex] = line.split("\t");
    const input = Buffer.from(hex, "hex");
    assert.ok(input.length <= 4096);
    new Uint8Array(e.memory.buffer, e.input_ptr(), input.length).set(input);
    console.log(e.parse(Number(rule), Number(pos), input.length));
}
'''


def compare(test, grammar, roots, inputs):
    source = render(grammar, roots)
    test.assertEqual(source, render(grammar, roots))
    with tempfile.TemporaryDirectory() as tmp:
        tmp = pathlib.Path(tmp)
        (tmp / "generated.rs").write_text(source, encoding="utf-8")
        arms = "\n".join(f"{i} => generated::parse_{i}(&input, pos)," for i in range(len(roots)))
        (tmp / "runner.rs").write_text(HARNESS.replace("ARMS", arms), encoding="utf-8")
        exe = tmp / ("runner.exe" if __import__("os").name == "nt" else "runner")
        subprocess.run(["rustc", "--edition=2021", "-D", "warnings", "-O",
                        str(tmp / "runner.rs"), "-o", str(exe)], check=True, timeout=90)
        cases = [(i, value, pos) for value, pos in inputs for i in range(len(roots))]
        payload = "".join(f"{i}\t{pos}\t{value.hex()}\n" for i, value, pos in cases)
        result = subprocess.run([str(exe)], input=payload, text=True, capture_output=True,
                                check=True, timeout=60).stdout.splitlines()
        test.assertEqual(len(result), len(cases))
        (tmp / "wasm_runner.rs").write_text(
            WASM_HARNESS.replace("ARMS", arms), encoding="utf-8")
        (tmp / "wasm_driver.mjs").write_text(WASM_DRIVER, encoding="utf-8")
        wasm = tmp / "pilot.wasm"
        subprocess.run(["rustc", "--edition=2021", "-D", "warnings", "-O",
                        "--target", "wasm32-unknown-unknown", "--crate-type", "cdylib",
                        "-C", "panic=abort", str(tmp / "wasm_runner.rs"), "-o", str(wasm)],
                       check=True, timeout=90)
        wasm_result = subprocess.run(["node", str(tmp / "wasm_driver.mjs"), str(wasm)],
                                     input=payload, text=True, capture_output=True,
                                     check=True, timeout=60).stdout.splitlines()
        test.assertEqual(len(wasm_result), len(cases))
        for (i, value, pos), actual, wasm_actual in zip(cases, result, wasm_result):
            test.assertEqual(wasm_actual, actual, ("Native/Wasm", roots[i], value, pos))
            expected = grammar.parser(value).rule(roots[i], pos)
            test.assertEqual(int(actual), expected, (roots[i], value, pos))
        print(f"AOT Native/Wasm/PEG differential: {len(cases)} cases, {len(dependency_order(grammar, roots))} rules")


class AotTests(unittest.TestCase):
    def test_repository_pilot(self):
        grammar = Grammar((ROOT / "grammar/lojban.peg").read_text(encoding="utf-8"))
        alphabet = b"bcdfgjklmnprstvxzBCDFGJKLMNPRSTVXZ,. \t\n\r?!ay\x00\xff"
        inputs = [(b"", 0)]
        inputs.extend((bytes([b]), 0) for b in range(256))
        inputs.extend((bytes(pair), 0) for pair in itertools.product(alphabet, repeat=2))
        for value in (b"ndj", b"NDZ", b"ntc", b"nts", b",bl", b"blb", b"bl.",
                      b", ,.\t", b",,", b" \r\n", b"kk", b"bl\xff", b"," * 64 + b" "):
            inputs.append((value, 0))
            inputs.append((b"\xff" + value, 1))
            inputs.append((value, len(value)))
        compare(self, grammar, PILOT_ROOTS, inputs)

    def test_operator_semantics(self):
        grammar = Grammar("""
            start <- &[a] ([a] [b] / [a]) [c]? !.
            ordered <- ([a] / [a] [b]) [c]
            greedy <- [a]* [a]
            plus <- [a]+ ![b]
            optional <- [a]? [b]
            any <- .
        """)
        inputs = [(bytes(value), 0) for n in range(5)
                  for value in itertools.product(b"abc\x00\xff", repeat=n)]
        compare(self, grammar, tuple(grammar.rules), inputs)

    def test_refuses_unsupported_closure(self):
        for source, message in [
            ("root <- next\nnext <- root / [a]", "recursive"),
            ("root <- next\nnext <- [a] #: PUSH", "stateful"),
            ("root <- ([a]?)*", "nullable"),
            ("root <- next+\nnext <- ![a]", "nullable"),
        ]:
            with self.subTest(source=source), self.assertRaisesRegex(ValueError, message):
                render(Grammar(source), ("root",))

    def test_unknown_and_duplicate_roots(self):
        grammar = Grammar("a <- [a]")
        for roots in ((), ("a", "a"), ("missing",)):
            with self.subTest(roots=roots), self.assertRaises(ValueError):
                render(grammar, roots)


if __name__ == "__main__":
    unittest.main()
