"""Compare the actual Trie classifiers with an independent PEG interpreter.

The PEG defines separate class rules, not a total ordering over all classes.
Compare the full set of successful (rule, consumed end) pairs; report ambiguity
rather than silently choosing one. Legacy uses a Trie too, not a PEG oracle.
"""
import argparse
import collections
import json
import pathlib
import random
import re
import shutil
import subprocess
import tempfile
from peg_oracle import Grammar, Unsupported, lexical_rules, lexical_words

ROOT = pathlib.Path(__file__).resolve().parents[1]
LEGACY = "2abbbadd60011b901414913ca79b690a3c3b686d"
BASE = "fc063c88c2fda00fd54b7dba38da093c31ff3961"

HARNESS = r'''
use lojban_peg_rs::LojbanParser;
use std::io::{self, BufRead};
fn main() {
    let mut parser = Box::new(LojbanParser::new());
    for line in io::stdin().lock().lines() {
        let line = line.unwrap();
        let (pos, hex) = line.split_once('\t').unwrap();
        let input: Vec<u8> = hex.as_bytes().chunks_exact(2).map(|pair|
            u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap()
        ).collect();
        let (sid, end, limit) = parser.audit_classify(&input, pos.parse().unwrap());
        println!("{sid}\t{end}\t{limit:?}");
    }
}
'''
PROBE = r'''
impl LojbanParser {
    pub fn audit_classify(&mut self, input: &[u8], pos: i32) -> (u8, i32, Option<ParseLimit>) {
        self.begin_generation();
        self.ast_mode = false;
        self.max_pos = 0;
        self.limit_error = None;
        self.recursion_depth = 0;
        CLEAR_VY
        let (sid, end) = self.classify_selmao(input, pos);
        (sid, end, self.limit_error)
    }
}
'''

def run(args, **kw):
    return subprocess.run(args, cwd=ROOT, text=True, check=True, **kw)

def read_git(ref, name):
    return run(["git", "show", f"{ref}:{name}"], stdout=subprocess.PIPE).stdout

def compile_runner(directory, ref=None):
    source = directory / "src"
    if ref is None:
        shutil.copytree(ROOT / "src", source)
    else:
        source.mkdir(parents=True)
        paths = run(["git", "ls-tree", "-r", "--name-only", ref, "src"],
                    stdout=subprocess.PIPE).stdout.splitlines()
        for name in paths:
            path = source / pathlib.Path(name).relative_to("src")
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(read_git(ref, name), encoding="utf-8")
    lib = source / "lib.rs"
    content = lib.read_text(encoding="utf-8")
    if "fn classify_selmao(" not in content and not (source / "phonology.rs").exists():
        raise ValueError("classifier missing")
    # Resolve actual compiled ID definitions, not grammar order.
    tables = "\n".join(path.read_text(encoding="utf-8") for path in source.glob("*.rs"))
    ids = {int(n): name for name, n in re.findall(r"const SELMAO_(\w+):\s*u8\s*=\s*(\d+)", tables)}
    if len(ids) != 121:
        raise ValueError(f"expected 121 classifier IDs, got {len(ids)}")
    lib.write_text(content + PROBE.replace("CLEAR_VY", "self.vy_cache.clear();" if "mod vy_cache;" in content else ""), encoding="utf-8")
    archive = directory / "liblojban_peg_rs.rlib"
    harness = directory / "probe.rs"
    harness.write_text(HARNESS, encoding="utf-8")
    exe = directory / ("probe.exe" if __import__("os").name == "nt" else "probe")
    run(["rustc", "--edition=2021", "--crate-name", "lojban_peg_rs",
         "--crate-type", "rlib", "-O", str(lib), "-o", str(archive)])
    run(["rustc", "--edition=2021", "-O", str(harness),
         "--extern", f"lojban_peg_rs={archive}", "-o", str(exe)])
    return exe, ids

def variants(word):
    forms = {word, word.upper(), word.replace(b"'", b"h"), word.replace(b"'", b"H"),
             bytes(b - 32 if i % 2 == 0 and 97 <= b <= 122 else b for i, b in enumerate(word))}
    forms |= {word[:i] + b"," + word[i:] for i in range(1, len(word))}
    return sorted(forms)

def corpus(grammar, pairs):
    words = sorted({word for word, _ in lexical_words(grammar)})
    cases = {(0, b""), (0, b"\xff"), (0, b"\x00"), (0, b" ")}
    for word in words:
        for form in variants(word):
            cases.add((0, form))
            cases.add((0, form+b" "))
            cases.add((0, form+b"mi"))
        cases.add((2, b"xx"+word+b"\t"))
    # Every strict lexical prefix pair, including cross-class overlaps.
    for a in words:
        for b in words:
            if a != b and b.startswith(a):
                cases.add((0, a+b))
                cases.add((0, b+a))
                cases.add((0, b+b" "))
                for x in variants(a):
                    for y in variants(b):
                        cases.add((0, x+y))
    rng = random.Random(20261130)
    for _ in range(pairs):
        a, b = rng.choices(words, k=2)
        x, y = rng.choice(variants(a)), rng.choice(variants(b))
        sep = rng.choice((b"", b" ", b"\n", b"\t", b".", b","))
        cases.add((0, x+sep+y))
        cases.add((len(x)+len(sep), x+sep+y))
    # Malformed bytes, leading comma, non-cmavo endings, all basic letters.
    for word in words:
        for suffix in (b"\0", b"\xff", b"klama", b"y", b","):
            cases.add((0, word+suffix))
        cases.add((0, b","+word))
    # Target every same-class prefix overlap and the boundary that exposed
    # the historical backtracking bug. Also exercise valid positive cases.
    entries = lexical_words(grammar)
    for short, cls in entries:
        for long, other in entries:
            if cls == other and short != long and long.startswith(short):
                for form in variants(long):
                    for suffix in (b"y", b"Y", b"y ", b"y mi", b" ", b""):
                        cases.add((0, form+suffix))
    return sorted(cases)

def rust_results(runner, cases):
    exe, ids = runner
    payload = "".join(f"{pos}\t{value.hex()}\n" for pos, value in cases)
    output = run([str(exe)], input=payload, stdout=subprocess.PIPE, timeout=180).stdout.splitlines()
    if len(output) != len(cases):
        raise RuntimeError("classifier output count mismatch")
    result = []
    for line in output:
        sid, end, limit = line.split("\t")
        sid, end = int(sid), int(end)
        if limit != "None":
            result.append(("limit", limit))
        elif sid == 0:
            if end != -1:
                raise ValueError("invalid no-match end")
            result.append(())
        else:
            result.append(((ids[sid], end),))
    return result

def reference(grammar, classes, case):
    pos, value = case
    parser = grammar.parser(value)
    return tuple(sorted((name, end) for name in classes
                        if (end := parser.rule(name, pos)) != -1))

def category(peg, old, base, current):
    if current == peg:
        return "match" if old == peg else "corrected_legacy"
    if current != base:
        return "new_disagreement"
    if current == old:
        return "shared_disagreement"
    return "preexisting_divergence"

def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--pairs", type=int, default=1000)
    ap.add_argument("--report", type=pathlib.Path, help="write counts and all discrepancy records (not matching cases)")
    args = ap.parse_args()
    grammar = Grammar((ROOT / "grammar/lojban.peg").read_text(encoding="utf-8"))
    classes = lexical_rules(grammar)
    cases = corpus(grammar, args.pairs)
    counts = collections.Counter()
    findings = []
    with tempfile.TemporaryDirectory() as directory:
        tmp = pathlib.Path(directory)
        runners = [compile_runner(tmp / name, ref) for name, ref in
                   (("legacy", LEGACY), ("base", BASE), ("current", None))]
        outputs = [rust_results(runner, cases) for runner in runners]
        for case, old, base, current in zip(cases, *outputs):
            pos, value = case
            try:
                peg = reference(grammar, classes, case)
            except (Unsupported, RecursionError) as exc:
                counts["unsupported_reference"] += 1
                findings.append({"position": pos, "hex": value.hex(), "status": "unsupported_reference", "reason": str(exc)})
                continue
            status = category(peg, old, base, current)
            counts[status] += 1
            if len(peg) > 1:
                counts["ambiguous_reference"] += 1
            if status not in ("match", "corrected_legacy") or old != peg:
                findings.append({"position": pos, "hex": value.hex(), "status": status,
                                 "peg": peg, "legacy": old, "base": base, "current": current})
        # Deterministic smallest observed witness per discrepancy signature.
        # This is corpus-minimal, NOT a globally minimal counterexample.
        signatures = {}
        for item in findings:
            key = (item["status"], str(item.get("peg")), str(item.get("current")))
            rank = (len(item["hex"]), item["position"], item["hex"])
            if key not in signatures or rank < signatures[key][0]:
                signatures[key] = (rank, item)
        for _, item in sorted(signatures.values())[:20]:
            print(json.dumps(item, ensure_ascii=False))
    print(f"Independent PEG classifier audit: {len(cases)} cases; {dict(sorted(counts.items()))}")
    if args.report:
        args.report.write_text(json.dumps({"cases": len(cases), "counts": counts, "findings": findings},
                                          ensure_ascii=False, indent=2)+"\n", encoding="utf-8")
    # A behavior change is acceptable only when the current result equals
    # the independently interpreted PEG. Enforce strict equality for every
    # exercised case, including the formerly shared disagreements.
    changed = sum(a != b for a, b in zip(outputs[1], outputs[2]))
    print(f"Pre-PR classifier changes: {changed}")
    return int(bool(counts["unsupported_reference"] or counts["new_disagreement"]
                    or counts["shared_disagreement"] or counts["preexisting_divergence"]))

if __name__ == "__main__":
    raise SystemExit(main())
