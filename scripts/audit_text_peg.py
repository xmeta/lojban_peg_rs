#!/usr/bin/env python3
"""Compare whole-text parsing with the independent PEG interpreter.

The Rust parser (public `lojban_text` start rule, plain and AST modes) and
`peg_oracle.py` evaluate `lojban_text <- text EOF` on the same seeded corpus:
random word sequences plus construct templates. ZOI-family words are left out
because the interpreter rejects stateful annotations; any `Unsupported` result
is a failure. This is a sampled check, not a proof of equivalence on all inputs.

  python3 scripts/audit_text_peg.py
  python3 scripts/audit_text_peg.py --self-test   # negative control
"""
import argparse
import pathlib
import random
import subprocess
import sys
import tempfile
from differential_audit import compile_runner
from peg_oracle import Grammar, Unsupported, lexical_words

ROOT = pathlib.Path(__file__).resolve().parents[1]
STATEFUL_SELMAO = {"ZOI"}
BRIVLA = ("klama", "gerku", "blanu", "zarci", "prenu", "viska", "cadzu", "tavla",
          "valsi", "broda", "brode", "blanygerku", "nuntavla", "xagzmadu",
          "cidjrspageti")
CMEVLA = ("djan.", ".alis.", "meris", "la.")
# {cmavo}, {brivla}, {cmevla} and {any} are filled at random.
TEMPLATES = (
    "mi {brivla}", "{cmavo} {brivla}", "mi {cmavo} {brivla}",
    "lo {brivla} cu {brivla}", "lo {brivla} {cmavo} cu {brivla}",
    "le {brivla} ku {cmavo} cu {brivla} lo {brivla}",
    "mi {brivla} {cmavo} do", "mi {brivla} lo {brivla} {cmavo}",
    "la {cmevla} {brivla} .i {cmavo} {brivla}",
    "mi {brivla} {any} si {any} do", "mi {any} {any} sa {brivla} do",
    "mi {brivla} su {any} {brivla}", "mi {any} su do {brivla}",
    "zo {any} cu valsi", "zo {any} si mi {brivla}",
    "lu {any} {any} li'u cu {brivla}", "lo'u {any} {any} le'u cu {brivla}",
    "mi {brivla} lo {brivla} zei {brivla}", "mi {any} zei {any} do",
    "mi {any} bu {brivla}", "{any} bu {any} bu cu {brivla}",
    "mi ba'e {any} {brivla}", "mi za'e {brivla} do",
    "ro da zo'u {cmavo} da {brivla}", "mi {brivla} lo nu do {brivla} kei {cmavo}",
    "mi {brivla} vau {cmavo}", "li {cmavo} vei {cmavo} ve'o {cmavo}",
    "mi {brivla} lo {brivla} poi {brivla} ku'o {cmavo}",
    "{cmavo} {cmavo} {brivla} {cmavo} {cmavo}",
)
# Fixed examples with known PEG verdicts, independent of seed and templates.
# (text, accepted): a fixed set of accepted and rejected examples. It is not
# exhaustive per construct; SU, for instance, has no rejected form here.
FIXED_CASES = (
    ("", True), (".i", True), ("mi klama", True), ("mi klama .i do cadzu", True),
    ("lo gerku cu blanu", True), ("lo gerku cu", False), ("lo gerku klama cu", False),
    ("mi klama si", True), ("mi klama si do", True), ("mi klama sa do", True),
    ("mi klama su do cadzu", True), ("mi su", True),
    ("si", False), ("mi si si", False), ("sa", False), ("mi klama sa", False),
    ("zo si cu valsi", True), ("zo", False),
    ("lu mi klama li'u cu valsi", True), ("lu mi klama cu valsi", True),
    ("lo'u mi le'u cu valsi", True), ("lo'u mi cu valsi", False),
    ("mi viska lo blanu zei gerku", True), ("mi zei do", True),
    ("zei", False), ("mi zei", False), ("li'u", False),
    ("mi a bu klama", True), ("bu", False),
    ("mi ba'e klama", True), ("ba'e", False),
    ("ro da zo'u da klama", True), ("zo'u da klama", False),
    ("mi klama vau ui", True), ("mi klama lo nu do cadzu kei ui", True),
    ("li vei pa ve'o", True), ("ve'o", False), ("kei", False), ("ku", False),
    ("mi ku'o", False), ("mi klama vau vau", False),
)


def vocabulary(grammar):
    words = sorted({word.decode() for word, selmao in lexical_words(grammar)
                    if selmao not in STATEFUL_SELMAO})
    if len(words) < 500:
        raise RuntimeError(f"unexpected cmavo count {len(words)}")
    return words


def corpus(grammar, count, seed):
    cmavo = vocabulary(grammar)
    pools = {"cmavo": cmavo, "brivla": BRIVLA, "cmevla": CMEVLA,
             "any": cmavo + list(BRIVLA) * 8 + list(CMEVLA) * 2}
    rng = random.Random(seed)
    cases = set()
    while len(cases) < count:
        if rng.random() < 0.5:
            words = [rng.choice(pools["any"]) for _ in range(rng.randint(1, 9))]
            if rng.random() < 0.5:
                words.insert(0, "mi")
            sep = rng.choice((" ", " ", " ", "", ", ", "\n"))
            text = sep.join(words)
        else:
            text = rng.choice(TEMPLATES)
            while "{" in text:
                start = text.index("{")
                end = text.index("}", start)
                text = text[:start] + rng.choice(pools[text[start+1:end]]) + text[end+1:]
        if rng.random() < 0.05:
            text = text.upper()
        cases.add(text.encode())
    cases.update(text.encode() for text, _ in FIXED_CASES)
    return sorted(cases)


def run_rust(cases):
    payload = "".join(f"0\t{case.hex()}\n" for case in cases)
    with tempfile.TemporaryDirectory() as tmp:
        exe = compile_runner(ROOT / "src/lib.rs", pathlib.Path(tmp) / "current")
        lines = subprocess.run([str(exe)], input=payload, stdout=subprocess.PIPE,
                               text=True, check=True, timeout=180).stdout.splitlines()
    if len(lines) != len(cases):
        raise RuntimeError("unexpected runner output count")
    return [line.split("\t") for line in lines]


def compare(grammar, cases, outputs):
    differences, accepted, verdicts = [], 0, {}
    for case, (plain, plain_limit, ast, ast_limit, truncated, _events) in zip(cases, outputs):
        try:
            peg = grammar.parser(case).rule("lojban_text")
        except Unsupported as error:
            raise RuntimeError(f"PEG interpreter cannot evaluate {case!r}: {error}") from error
        expected = str(peg if peg >= 0 else -1)
        actual = (plain, plain_limit, ast, ast_limit, truncated)
        if actual != (expected, "None", expected, "None", "false"):
            differences.append((case, actual, expected))
        accepted += peg >= 0
        verdicts[case] = peg >= 0
    return differences, accepted, verdicts


def positive_int(value):
    number = int(value)
    if number <= 0:
        raise argparse.ArgumentTypeError("must be a positive integer")
    return number


def main():
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--cases", type=positive_int, default=6000)
    ap.add_argument("--seed", type=int, default=20261208)
    ap.add_argument("--self-test", action="store_true",
                    help="mutate the PEG (CU_clause never matches) and require differences")
    args = ap.parse_args()
    sys.setrecursionlimit(100000)
    grammar = Grammar((ROOT / "grammar/lojban.peg").read_text(encoding="utf-8"))
    cases = corpus(grammar, args.cases, args.seed)
    outputs = run_rust(cases)
    if args.self_test:
        grammar.rules["CU_clause"] = ("class", frozenset())
    differences, accepted, verdicts = compare(grammar, cases, outputs)
    for case, actual, expected in differences[:30]:
        print(f"{case!r}\n  rust (plain, limit, ast, limit, truncated): {actual}\n  peg: {expected}")
    print(f"lojban_text: {len(cases)} cases; {accepted} accepted by PEG; "
          f"{len(differences)} differences")
    if args.self_test:
        if not differences:
            print("negative control failed: mutated PEG produced no differences")
            return 1
        print("negative control detected the mutated PEG")
        return 0
    wrong = [(text, expected) for text, expected in FIXED_CASES
             if verdicts[text.encode()] != expected]
    for text, expected in wrong:
        print(f"fixed case {text!r}: expected PEG accepted={expected}")
    print(f"fixed cases: {len(FIXED_CASES)}; "
          f"{sum(expected for _, expected in FIXED_CASES)} expected accepted; "
          f"{len(wrong)} unexpected PEG verdicts")
    if wrong:
        return 1
    if accepted * 10 < len(cases):
        print("corpus too weak: under 10% accepted")
        return 1
    return 1 if differences else 0


if __name__ == "__main__":
    raise SystemExit(main())
