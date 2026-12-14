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
import json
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
        let (rule, rest) = line.split_once('\t').unwrap();
        let hex = if let Some((hex, limit)) = rest.split_once('\t') {
            parser.set_recursion_limit(limit.parse().unwrap());
            hex
        } else {
            rest
        };
        let input: Vec<u8> = hex.as_bytes().chunks_exact(2).map(|pair|
            u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap()
        ).collect();
        let rule = StartRule::from_id(rule.parse().unwrap()).unwrap();
        let plain = parser.parse_bytes(&input, rule);
        let plain_limit = parser.limit_error();
        let ast = parser.parse_bytes_ast(&input, rule);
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
    original_words = words[:]
    words += ["broda", "brode", "brodi", "brodo", "brodu"]
    def variants(w):
        return sorted({w, w.upper(), w.replace("'", "h"), w.replace("'", ",'"),
                       "".join(c.upper() if i % 2 == 0 else c.lower() for i, c in enumerate(w)),
                       w[:1] + "," + w[1:] if len(w) > 1 else w})
    cases = set()
    for w in words:
        for v in variants(w):
            cases.add((6, v))
            cases.add((0, f"zo {v} cu cmavo"))
            cases.add((0, v))
            cases.add((0, f"mi {v} klama"))
    for a, b in itertools.product(words, repeat=2):
        if a != b and b.startswith(a):
            for av, bv in itertools.product(variants(a), variants(b)):
                cases.add((0, av + bv))
                cases.add((0, av + " " + bv))
            cases.add((6, b))
    # Preserve the pre-review randomized cases exactly.
    original_rng = random.Random(20261130)
    for _ in range(pairs):
        a, b = original_rng.choices(original_words, k=2)
        cases.add((0, a + b))
        cases.add((0, f"{a} {b}"))
    rng = random.Random(20261130)
    for i in range(pairs):
        a, b = rng.choices(words, k=2)
        cases.add((0, a + b))
        cases.add((0, f"{a} {b}"))
        av, bv = rng.choice(variants(a)), rng.choice(variants(b))
        for sep in ("", " ", "\n", "\t"):
            cases.add((0, av + sep + bv))
        if i < 100:
            for av, bv in itertools.product(variants(a), variants(b)):
                for sep in ("", " ", "\n", "\t"):
                    cases.add((0, av + sep + bv))
    # Every start rule receives valid, invalid, prefix and raw-byte inputs.
    samples = ("", "klama", "blanygerku", "rinsybakni", "nuntavla", "xagzmadu",
               "cidjrspageti", "djan", "mi", "broda", "brode", "brodi", "brodo",
               "brodu", "dlama", "klama!", "zo", "zo y", "zoi gy 日本語 gy",
               "zoi gy hello xy", "mi\tklama\n", "mi\r\nklama",
               "lu mi klama li'u cu valsi", "mi viska lo gerku poi blabi ku'o",
               "mi klama .i do cadzu", "mi\x00klama", "y" * 64, "aiy" * 32)
    for rule in range(7):
        for sample in samples:
            cases.add((rule, sample))
        for sample in (b"\xff", b"mi\x80klama", b"zoi gy \xff gy"):
            cases.add((rule, sample))
    if mode == "unpruned":
        # Boundary regressions: a vowel need not constitute a nucleus.
        for gate in ("saiy", "sauy", "siiy", "siuy", "suiy", "suuy", "buiy", "buuy"):
            for value in (gate, gate.upper()):
                for text in (value, "mi "+value+" klama", "zo "+value+" cu valsi", "mi"+value+"do"):
                    cases.add((0, text))
        for start in ("mi", "le gerku", "zo y", "zoi gy hello gy", "la .djan."):
            for gate in ("si", "sa", "su", "ba'e", "za'e", "zei", "bu", "zo'u",
                         "ba,'e", "zo,'u", "SI", "SU"):
                for sep in (" ", ""):
                    cases.add((0, sep.join((start, gate, "mi klama"))))
        for s in ("mi klama", "mi broda ra'o", "mi y klama", "mi zo'u do klama",
                  "le gerku cu klama", "mi viska lo djan zei prenu",
                  "zo yy si mi klama", "mi siklama", "mi suklama"):
            cases.add((0, s))
    return sorted({(rule, value.encode("utf-8") if isinstance(value, str) else value)
                   for rule, value in cases})

# Since #75 and #77, a text may start with SI that erases nothing and with
# hesitation y; the legacy parser rejected such texts. A legacy difference is
# exempt only when the current parser accepts the whole text (plain and AST),
# the legacy parser rejects it, and the legacy parser accepts the text with
# that leading SI or y run removed. The current verdicts and AST of these texts
# are checked against the independent PEG interpreter by audit_text_peg.py.
INTENDED_TEXT_START = re.compile(rb"(?i)(?:si|y+)[ ,.]*")

def intended_legacy_changes(cases, outputs, reference):
    candidates = {}
    for case, current, old in zip(cases, *outputs):
        rule, value = case
        start = INTENDED_TEXT_START.match(value)
        if rule != 0 or start is None or current == old:
            continue
        plain, _, ast, _, _, _ = current.split("\t")
        old_plain, _, old_ast, _, _, _ = old.split("\t")
        if int(plain) == int(ast) == len(value) and int(old_plain) == int(old_ast) == -1:
            candidates[case] = value[start.end():]
    rests = sorted(set(candidates.values()))
    payload = "".join(f"0\t{rest.hex()}\n" for rest in rests)
    lines = run([str(reference)], input=payload, stdout=subprocess.PIPE,
                timeout=180).stdout.splitlines()
    if len(lines) != len(rests):
        raise RuntimeError("Unexpected runner output count")
    accepted = {rest for rest, line in zip(rests, lines)
                if [int(x) for x in line.split("\t")[0:3:2]] == [len(rest)] * 2}
    return {case for case, rest in candidates.items() if rest in accepted}

def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--mode", choices=["legacy", "unpruned", "pr10-base", "gate-limits"], required=True)
    ap.add_argument("--pairs", type=int, default=1000)
    ap.add_argument("--report-only", action="store_true", help="report differences without failing CI")
    ap.add_argument("--snapshot", type=pathlib.Path, help="write pre-PR native reference results for Wasm validation")
    ap.add_argument("--lexical-report", type=pathlib.Path, help="contextualize corrected lexical cases in unpruned comparison")
    args = ap.parse_args()
    if args.lexical_report and args.mode != "unpruned":
        ap.error("--lexical-report requires unpruned mode")
    if args.snapshot and args.mode != "pr10-base":
        ap.error("--snapshot requires pr10-base")
    if args.mode == "gate-limits":
        cases = [(0, (prefix + gate + suffix).encode()) for prefix, gate, suffix in itertools.product(
            ("", "mi ", "lo nu ", "mi klama .i "),
            ("sa", "si", "su", "bu", "BU"),
            ("i", "i ", "i mi", "I?", "iy", "Iy", "iu", "u!su", "e.sa", "a\nklama"),
        )]
    elif args.mode == "pr10-base":
        cases = [(0, line) for line in (ROOT / "scripts/vy_public_cases.txt").read_bytes().splitlines()]
    else:
        cases = corpus(args.mode, args.pairs)
    contextual = set()
    if args.lexical_report:
        report = json.loads(args.lexical_report.read_text(encoding="utf-8"))
        corrected = [item for item in report["findings"] if item["status"] == "corrected_legacy"]
        if len(corrected) != report["counts"].get("corrected_legacy", 0) or not corrected:
            raise ValueError("missing corrected lexical cases")
        for item in corrected:
            raw = bytes.fromhex(item["hex"])
            suffix = raw[item["position"]:]
            for word in {raw, suffix}:
                for value in (word, b"mi "+word+b" klama", b"zo "+word+b" cu valsi",
                              b"lu "+word+b" li'u cu valsi", b"mi"+word+b"do"):
                    contextual.add((0, value))
                contextual.add((6, word))
        cases = sorted(set(cases) | contextual)
        print(f"Contextualized {len(corrected)} lexical corrections: {len(contextual)} public API cases")
    if args.mode == "gate-limits":
        cases = [(rule, value, limit) for rule, value in cases for limit in (1, 2, 4, 8, 16, 32, 64, 256)]
        payload = "".join(f"{rule}\t{value.hex()}\t{limit}\n" for rule, value, limit in cases)
    else:
        payload = "".join(f"{rule}\t{value.hex()}\n" for rule, value in cases)
    with tempfile.TemporaryDirectory() as tmp:
        tmp = pathlib.Path(tmp)
        current = compile_runner(ROOT / "src/lib.rs", tmp / "current")
        ref_src = tmp / "reference"
        if args.mode == "legacy":
            ref_src.mkdir()
            old = run(["git", "show", f"{BASE}:src/lib.rs"], cwd=ROOT,
                      stdout=subprocess.PIPE).stdout
            (ref_src / "lib.rs").write_text(old, encoding="utf-8")
        elif args.mode in ("pr10-base", "gate-limits"):
            base = {"pr10-base": "356b8cae58bb263846c3eee55918b40e3cee4205",
                    "gate-limits": "587d66576bbdb1d7d737feec39f74673e312984d"}[args.mode]
            ref_src.mkdir()
            paths = run(["git", "ls-tree", "-r", "--name-only", base, "src"],
                        cwd=ROOT, stdout=subprocess.PIPE).stdout.splitlines()
            for name in paths:
                path = ref_src / pathlib.Path(name).relative_to("src")
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_text(run(["git", "show", f"{base}:{name}"], cwd=ROOT,
                                    stdout=subprocess.PIPE).stdout, encoding="utf-8")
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
        intended = set()
        if args.mode == "legacy":
            intended = intended_legacy_changes(cases, outputs, reference)
    if any(len(out) != len(cases) for out in outputs):
        raise RuntimeError("Unexpected runner output count")
    differences = [(case, a, b) for case, a, b in zip(cases, *outputs) if a != b]
    if args.mode == "legacy":
        differences = [d for d in differences if d[0] not in intended]
        print(f"Intended changes since the legacy parser (#75, #77): {len(intended)}")
    if contextual:
        # Check plain/AST result and limit parity in the actual public parser.
        # This comparison uses the gate-disabled Rust implementation, not
        # an independent syntax oracle. It does not assert legacy equality.
        for case, output in zip(cases, outputs[0]):
            if case in contextual:
                plain, plain_limit, ast, ast_limit, truncated, events = output.split("\t")
                if (plain, plain_limit) != (ast, ast_limit):
                    raise AssertionError(f"plain/AST mismatch: {case!r}: {output}")
        print(f"Contextual public API differences: {sum(case in contextual for case, _, _ in differences)}")
    for case, a, b in differences[:30]:
        print(f"{case!r}\n  current: {a[:500]}\n  reference: {b[:500]}")
    if args.snapshot and not differences:
        errors = {"None": 0, "Some(InputTooLong)": 1, "Some(RecursionLimit)": 2}
        records = []
        for (rule, value), output in zip(cases, outputs[1]):
            plain, plain_limit, ast, ast_limit, truncated, events = output.split("\t")
            records.append({"rule": rule, "hex": value.hex(),
                            "plain": [int(plain), errors[plain_limit]],
                            "ast": [int(ast), errors[ast_limit]],
                            "truncated": int(truncated == "true"),
                            "events": json.loads(events)})
        args.snapshot.write_text(json.dumps(records), encoding="utf-8")
    print(f"{args.mode}: {len(cases)} cases; {len(differences)} differences")
    return 0 if args.report_only or not differences else 1

if __name__ == "__main__":
    raise SystemExit(main())
