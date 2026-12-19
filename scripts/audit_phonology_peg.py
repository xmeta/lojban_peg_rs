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
"""
import argparse
import itertools
import os
import pathlib
import re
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
)
# Grammar mutations that the comparison must detect (negative controls).
MUTATIONS = (
    ("glide", r"(?m)^(glide\s*<-.*?)&nucleus", r"\1"),
    ("falling_diphthong", r"(?m)^(falling_diphthong\s*<-.*?)\s*!nucleus", r"\1"),
    ("y", r"(?m)^(y\s*<-.*?)!\(!y nucleus\)", r"\1"),
    ("onset", r"(?m)^(onset\s*<-\s*)comma\?\s*", r"\1"),
    ("initial_pair", r"(?m)^(initial_pair\s*<-[^<]*?)/ k l ", r"\1"),
)

def inputs():
    found = set()
    for alphabet, limit in DOMAINS:
        for length in range(1, limit + 1):
            found.update("".join(t) for t in itertools.product(alphabet, repeat=length))
    return sorted(found)

def dump(texts, directory):
    source = directory / "in.txt"
    target = directory / "out.txt"
    source.write_text("".join(t + "\n" for t in texts), encoding="utf-8")
    env = dict(os.environ, PHONOLOGY_DUMP_IN=str(source), PHONOLOGY_DUMP_OUT=str(target))
    subprocess.run(["cargo", "+stable", "test", "--release", "--locked", "--lib",
                    "phonology_rule_dump", "--", "--ignored", "--exact",
                    "phonology_oracle_tests::phonology_rule_dump", "--quiet"],
                   cwd=ROOT, env=env, check=True, stdout=subprocess.DEVNULL)
    rows = target.read_text(encoding="utf-8").splitlines()
    rules = rows[0].split(",")
    if len(rows) - 1 != len(texts):
        raise RuntimeError(f"dump has {len(rows) - 1} rows for {len(texts)} inputs")
    return rules, [list(map(int, row.split(","))) for row in rows[1:]]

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
