#!/usr/bin/env python3
"""Differential audit of the optimized parser (development only).

Run from the repository with full history:
  python3 scripts/differential_audit.py --mode legacy
  python3 scripts/differential_audit.py --mode unpruned
Results compare consumed byte positions, resource limits and complete AST events.
The legacy parser is a regression reference, not a grammar oracle.
"""
import argparse
import itertools
import pathlib
import random
import re
import shutil
import subprocess
import tempfile

ROOT = pathlib.Path(__file__).resolve().parents[1]
BASE = "2abbbadd60011b901414913ca79b690a3c3b686d"
HARNESS = r'''
use lojban_peg_rs::{LojbanParser, StartRule};
use std::io::{self, BufRead};
fn main() {
    let mut parser = Box::new(LojbanParser::new());
    for line in io::stdin().lock().lines() {
        let line = line.unwrap();
        let (rule, input) = line.split_once('\t').unwrap();
        let rule = StartRule::from_id(rule.parse().unwrap()).unwrap();
        let plain = parser.parse_bytes(input.as_bytes(), rule);
        let plain_limit = parser.limit_error();
        let ast = parser.parse_bytes_ast(input.as_bytes(), rule);
        println!("{}\t{:?}\t{}\t{:?}\t{}\t{:?}", plain, plain_limit,
            ast, parser.limit_error(), parser.ast_truncated(), parser.ast_slice());
    }
}
'''

def run(args, **kwargs):
    return subprocess.run(args, check=True, text=True, **kwargs)

def compile_runner(source, directory):
    directory.mkdir()
    lib = directory / "liblojban_peg_rs.rlib"
    exe = directory / ("runner.exe" if __import__("os").name == "nt" else "runner")
    harness = directory / "runner.rs"
    harness.write_text(HARNESS, encoding="utf-8")
    run(["rustc", "--edition=2021", "--crate-name", "lojban_peg_rs",
         "--crate-type", "rlib", "-O", str(source), "-o", str(lib)])
    run(["rustc", "--edition=2021", "-O", str(harness),
         "--extern", f"lojban_peg_rs={lib}", "-o", str(exe)])
    return exe

def corpus(mode, pairs):
    grammar = (ROOT / "grammar/lojban.peg").read_text(encoding="utf-8")
    words = sorted({re.sub(r"\s+", "", word).replace("h", "'")
                    for alts in re.findall(r"(?m)^[A-Z][A-Za-z]*\s*<-\s*&cmavo\s*\(([^)]*)\)\s*&post_word", grammar)
                    for word in alts.split("/")})
    if len(words) != 597:
        raise RuntimeError(f"Expected 597 distinct cmavo, got {len(words)}; update corpus extraction")
    cases = set()
    for w in words:
        for v in {w, w.upper(), w.replace("'", "h"), w.replace("'", ",'")}:
            cases.add((6, v))
            cases.add((0, f"zo {v} cu cmavo"))
            cases.add((0, v))
            cases.add((0, f"mi {v} klama"))
    for a, b in itertools.product(words, repeat=2):
        if a != b and b.startswith(a):
            cases.add((0, a + b))
            cases.add((0, a + " " + b))
            cases.add((6, b))
    rng = random.Random(20261130)
    for _ in range(pairs):
        a, b = rng.choices(words, k=2)
        cases.add((0, a + b))
        cases.add((0, f"{a} {b}"))
    if mode == "unpruned":
        for start in ("mi", "le gerku", "zo y", "zoi gy hello gy", "la .djan."):
            for gate in ("si", "sa", "su", "ba'e", "za'e", "zei", "bu", "zo'u",
                         "ba,'e", "zo,'u", "SI", "SU"):
                for sep in (" ", ""):
                    cases.add((0, sep.join((start, gate, "mi klama"))))
        for s in ("mi klama", "mi broda ra'o", "mi y klama", "mi zo'u do klama",
                  "le gerku cu klama", "mi viska lo djan zei prenu",
                  "zo yy si mi klama", "mi siklama", "mi suklama"):
            cases.add((0, s))
    return sorted(cases)

def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--mode", choices=["legacy", "unpruned"], required=True)
    ap.add_argument("--pairs", type=int, default=1000)
    ap.add_argument("--report-only", action="store_true", help="report differences without failing CI")
    args = ap.parse_args()
    cases = corpus(args.mode, args.pairs)
    payload = "".join(f"{rule}\t{value}\n" for rule, value in cases)
    with tempfile.TemporaryDirectory() as tmp:
        tmp = pathlib.Path(tmp)
        current = compile_runner(ROOT / "src/lib.rs", tmp / "current")
        ref_src = tmp / "reference"
        if args.mode == "legacy":
            ref_src.mkdir()
            old = run(["git", "show", f"{BASE}:src/lib.rs"], cwd=ROOT,
                      stdout=subprocess.PIPE).stdout
            (ref_src / "lib.rs").write_text(old, encoding="utf-8")
        else:
            shutil.copytree(ROOT / "src", ref_src)
            # Force gates open after the scan, in the temporary copy only.
            # This bypasses FIRST-set and magic-word gate pruning, but retains
            # Trie and phonology optimizations. It is not an independent PEG.
            path = ref_src / "lib.rs"
            source = path.read_text(encoding="utf-8")
            marker = "        self.ast_mode = record_ast;"
            if source.count(marker) != 1:
                raise RuntimeError("Cannot locate parse initialization")
            fields = ("last_sa", "last_si", "last_su", "last_bahe", "last_pre",
                      "last_zei", "last_bu", "last_guard", "last_zohu")
            override = "".join(f"        self.{field} = i32::MAX;\n" for field in fields)
            path.write_text(source.replace(marker, override + marker), encoding="utf-8")
        reference = compile_runner(ref_src / "lib.rs", tmp / "ref-bin")
        outputs = [run([str(exe)], input=payload, stdout=subprocess.PIPE,
                       timeout=180).stdout.splitlines() for exe in (current, reference)]
    if any(len(out) != len(cases) for out in outputs):
        raise RuntimeError("Unexpected runner output count")
    differences = [(case, a, b) for case, a, b in zip(cases, *outputs) if a != b]
    for case, a, b in differences[:30]:
        print(f"{case!r}\n  current: {a[:500]}\n  reference: {b[:500]}")
    print(f"{args.mode}: {len(cases)} cases; {len(differences)} differences")
    return 0 if args.report_only or not differences else 1

if __name__ == "__main__":
    raise SystemExit(main())
