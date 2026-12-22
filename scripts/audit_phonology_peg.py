#!/usr/bin/env python3
"""Compare the phonology rule functions with the independent PEG interpreter (#104).

The Rust parser's hand-written fast paths for the phonology rules (nucleus,
glide, diphthongs, syllables, ...) are called directly, at every position of
every input, through the ignored test `phonology_rule_dump`
(src/phonology_oracle_tests.rs). `peg_oracle.py` evaluates the same rules of
grammar/lojban.peg on the same inputs, and every end position must agree.
The inputs are all strings up to a fixed length over small alphabets, so the
check is exhaustive on that bounded domain, not a proof on all inputs.

  python3 scripts/audit_phonology_peg.py
  python3 scripts/audit_phonology_peg.py --self-test   # negative controls

The self-test requires each mutation of the reference grammar (MUTATIONS) and
each mutation of the Rust fast paths (RUST_MUTATIONS, built in a copy of the
crate under target/phonology-mutants) to produce a difference.
"""
import argparse
import itertools
import os
import pathlib
import re
import shutil
import subprocess
import sys
import tempfile
from peg_oracle import Grammar

ROOT = pathlib.Path(__file__).resolve().parents[1]
# (alphabet, maximum length): every string of length 1..n over the alphabet.
DOMAINS = (
    ("aeiouy", 6),        # vowel and y runs: diphthongs, glides, hiatus
    ("aiuyAIUY',h", 4),   # case, apostrophe, h and comma inside vowel runs
    ("aiuyklsr',", 4),    # syllables, onsets, codas and clusters
    ("aeoiumnty ", 4),    # word boundaries
    ("ndjztcsa,", 4),     # voiced/unvoiced pairs and forbidden triples (ndj ndz ntc nts)
    ("aiuy,", 6),         # commas inside vowel runs (comma* before every letter, #81)
    ("nktrai,", 5),       # commas inside consonant pairs, onsets and codas (#81)
)
# Grammar mutations that the comparison must detect (negative controls).
MUTATIONS = (
    ("glide", r"(?m)^(glide\s*<-.*?)&nucleus", r"\1"),
    ("falling_diphthong", r"(?m)^(falling_diphthong\s*<-.*?)\s*!nucleus", r"\1"),
    ("y", r"(?m)^(y\s*<-.*?)!\(!y nucleus\)", r"\1"),
    ("comma before a vowel", r"(?m)^(i\s*<-\s*)comma\*\s*", r"\1"),
    ("comma before a consonant", r"(; t <-\s*)comma\*\s*", r"\1"),
    ("initial_pair", r"(?m)^(initial_pair\s*<-[^<]*?)/ k l ", r"\1"),
    ("forbidden_triple", r"(?m)^(forbidden_triple\s*<-.*?)/ n d z ", r"\1"),
)
# Mutations of the Rust fast paths that the comparison must detect: each drops
# a condition of the vowel-run DP or of the consonant check. They are applied
# to a copy of the crate, which is built separately.
RUST_MUTATIONS = (
    ("vowel !nucleus in the vowel-run DP", "src/tables.rs",
     "cur_v = c0 != b'y' && !n1;", "cur_v = c0 != b'y';"),
    ("forbidden triple ndz", "src/phonology.rs",
     "(c1 == b'd' && (c2 == b'j' || c2 == b'z'))", "(c1 == b'd' && c2 == b'j')"),
    ("comma keeps the vowel-run DP state", "src/tables.rs",
     "        if b0 == b',' {\n            continue;\n        }",
     "        if b0 == b',' {\n            n1 = false;\n            continue;\n        }"),
    ("consonant pair across a comma", "src/phonology.rs",
     "let p1 = skip_commas(s, p + 1);\n        let b1 = at(s, p1);\n        if (cf(b1) & F_CONS) != 0 {",
     "let p1 = p + 1;\n        let b1 = at(s, p1);\n        if (cf(b1) & F_CONS) != 0 {"),
)
CRATE_FILES = ("Cargo.toml", "Cargo.lock", "src", "grammar/lojban.peg",
               "scripts/vy_public_cases.txt")

def inputs():
    found = set()
    for alphabet, limit in DOMAINS:
        for length in range(1, limit + 1):
            found.update("".join(t) for t in itertools.product(alphabet, repeat=length))
    return sorted(found)

def dump(texts, directory, crate=ROOT, target_dir=None):
    source = directory / "in.txt"
    target = directory / "out.txt"
    source.write_text("".join(t + "\n" for t in texts), encoding="utf-8")
    env = dict(os.environ, PHONOLOGY_DUMP_IN=str(source), PHONOLOGY_DUMP_OUT=str(target))
    if target_dir is not None:
        env["CARGO_TARGET_DIR"] = str(target_dir)
    subprocess.run(["cargo", "+stable", "test", "--release", "--locked", "--lib",
                    "phonology_rule_dump", "--", "--ignored", "--exact",
                    "phonology_oracle_tests::phonology_rule_dump", "--quiet"],
                   cwd=crate, env=env, check=True, stdout=subprocess.DEVNULL)
    rows = target.read_text(encoding="utf-8").splitlines()
    rules = rows[0].split(",")
    if len(rows) - 1 != len(texts):
        raise RuntimeError(f"dump has {len(rows) - 1} rows for {len(texts)} inputs")
    values = [list(map(int, row.split(","))) for row in rows[1:]]
    for text, row in zip(texts, values):
        if len(row) != (len(text) + 1) * len(rules):
            raise RuntimeError(f"dump row for {text!r} has {len(row)} values")
    return rules, values

def mutated_crate(directory, path, old, new):
    for name in CRATE_FILES:
        src, dst = ROOT / name, directory / name
        dst.parent.mkdir(parents=True, exist_ok=True)
        (shutil.copytree if src.is_dir() else shutil.copy)(src, dst)
    file = directory / path
    text = file.read_text(encoding="utf-8")
    if text.count(old) != 1:
        raise RuntimeError(f"Rust mutation not found exactly once in {path}: {old!r}")
    file.write_text(text.replace(old, new), encoding="utf-8")
    return directory

def differences(source, rules, texts, rows, first=False):
    grammar = Grammar(source)
    missing = [r for r in rules if r not in grammar.rules]
    if missing:
        raise RuntimeError(f"rules not in the grammar: {missing}")
    found = {}
    for text, row in zip(texts, rows):
        parser = grammar.parser(text.encode())
        values = iter(row)
        for rule in rules:
            for pos in range(len(text) + 1):
                rust = next(values)
                end = parser.rule(rule, pos)
                peg = -1 if end is None else end
                if rust != peg:
                    found.setdefault(rule, []).append((text, pos, rust, peg))
                    if first:
                        return found
    return found

def report(found):
    for rule, cases in sorted(found.items()):
        print(f"  {rule}: {len(cases)} differences, e.g. "
              + "; ".join(f"{t!r}@{p} rust={r} peg={e}" for t, p, r, e in cases[:3]))

def main():
    sys.setrecursionlimit(100000)
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--self-test", action="store_true",
                    help="require each grammar mutation to be detected")
    args = ap.parse_args()
    source = (ROOT / "grammar/lojban.peg").read_text(encoding="utf-8")
    texts = inputs()
    with tempfile.TemporaryDirectory() as tmp:
        rules, rows = dump(texts, pathlib.Path(tmp))
    if args.self_test:
        failed = 0
        for name, pattern, replacement in MUTATIONS:
            mutated, count = re.subn(pattern, replacement, source, count=1)
            if count != 1:
                print(f"mutation {name}: pattern not found")
                failed += 1
                continue
            found = differences(mutated, rules, texts, rows, first=True)
            print(f"mutation {name}: " + ("detected" if found else "NOT detected"))
            report(found)
            failed += not found
        for name, path, old, new in RUST_MUTATIONS:
            with tempfile.TemporaryDirectory() as tmp:
                tmp = pathlib.Path(tmp)
                crate = mutated_crate(tmp / "crate", path, old, new)
                (tmp / "dump").mkdir()
                mutant_rules, mutant_rows = dump(texts, tmp / "dump", crate,
                                                 ROOT / "target/phonology-mutants")
            found = differences(source, mutant_rules, texts, mutant_rows, first=True)
            print(f"rust mutation {name}: " + ("detected" if found else "NOT detected"))
            report(found)
            failed += not found
        if failed:
            sys.exit(f"{failed} mutation(s) not detected")
        print("self-test passed")
        return
    found = differences(source, rules, texts, rows)
    print(f"{len(texts)} inputs, {len(rules)} rules: "
          f"{sum(map(len, found.values()))} differences")
    if found:
        report(found)
        sys.exit(1)

if __name__ == "__main__":
    main()
