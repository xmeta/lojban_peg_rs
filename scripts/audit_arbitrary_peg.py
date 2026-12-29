#!/usr/bin/env python3
"""Compare all seven start rules with the independent PEG interpreter on arbitrary bytes.

`audit_text_peg.py` checks `lojban_text` on well-formed word sequences. This
audit widens the input space to what the robustness tests generate: raw bytes
(invalid UTF-8, control characters), Lojban-alphabet noise, vowel and `y`
runs, nesting, and byte-level mutations of valid text. For every case and
every public start rule, the Rust parser (one long-lived parser for the whole
run, plain and AST modes) and `peg_oracle.py` must agree on the consumed
prefix (`-1` for failure). Where both succeed, the complete AST event
sequences are compared too. A case is skipped only if Rust reports a resource
limit (the interpreter has none) or the interpreter raises `Unsupported`;
both are counted, and `Unsupported` fails the run unless `--allow-unsupported`
is given. This is a sampled check, not a proof of equivalence.

  python3 scripts/audit_arbitrary_peg.py
  python3 scripts/audit_arbitrary_peg.py --self-test   # negative control
  python3 scripts/audit_arbitrary_peg.py --grammar camxes   # the camxes mode (#96)
"""
import argparse
import json
import pathlib
import random
import sys
import threading

from audit_text_peg import AstSpec, add_pieces, decode, grammar_mode, run_rust_rules
from peg_oracle import AstParser, Grammar, Unsupported, ast_events

ROOT = pathlib.Path(__file__).resolve().parents[1]
# Public start rules: (StartRule id, grammar rule).
RULES = ((0, "lojban_text"), (1, "lujvo"), (2, "fuhivla"), (3, "gismu"),
         (4, "BRIVLA"), (5, "CMEVLA"), (6, "CMAVO"))
SEEDS = (
    "mi klama le zarci", "la .lojban. cu bangu", "lo nu mi klama kei cu xamgu",
    "li vei pa su'i re ve'o du li ci", "zoi gy. Alice .gy. cu cmene",
    "la'o gy. New York .gy.", "lu mi klama li'u se cusku",
    "zo si cu cmavo .i mi klama si cadzu", "mi klama le zarci sa le zdani",
    "mi viska lo blanu zei gerku", "lo'u mi le le'u",
    "ro da poi prenu ku'o zo'u ganai da prami de gi de prami da",
    "mi citka lo cidjrspageti ca lo bavlamdei", "abu bi'i cy. cu lerfu",
    "coi ro do ui .i ni'o do pu klama", "blanygerku", "klama", "tosmabru",
    "mi su do", "ba'e mi", "mi klama ku'o", "cmalu'i", "spageti", "djan.",
)
WORDS = ("klama", "gerku", "blanu", "zarci", "prenu", "blanygerku", "nuntavla", "xagzmadu",
         "cidjrspageti", "tosmabru", "spageti", "cmalu'i", "djan.", "meris", "bangrlojbo",
         "sorcu", "kla'u", "brodrnunmo", "tanru", "ckafi", "pavyseljirna", "mlatu")
FRAGMENTS = (b" ", b".", b",", b"'", b"y", b"h", b"zoi ", b"zo ", b"la'o ", b"lu ",
             b" li'u", b"lo'u ", b" le'u", b" si", b" sa", b" su", b" zei ", b" bu",
             b"nu ", b" kei", b" ku", b" vau", b"fa'o", b"\xff", b"\xc3",
             b"\xe6\x97\xa5", b"\0", b"\n", b"aiau", b"yyyy", b"A", b"Y", b"I")


def generate(rng):
    kind = rng.randrange(7)
    if kind == 6:
        # Single words with small edits, for the word-level start rules.
        word = bytearray(rng.choice(WORDS).encode())
        for _ in range(rng.randrange(3)):
            at = rng.randrange(len(word) + 1)
            letter = rng.choice(b"abcdefgijklmnoprstuvxyz'.,y ")
            if rng.random() < 0.5 and at < len(word):
                word[at] = letter
            else:
                word[at:at] = bytes([letter])
        return bytes(word) + rng.choice((b"", b"", b" ", b" mi", b".", b"\xff"))
    if kind == 0:
        return bytes(rng.randrange(256) for _ in range(rng.randrange(24)))
    if kind == 1:
        alphabet = b"abcdefgijklmnoprstuvxyz.' ,AEIOUY"
        return bytes(rng.choice(alphabet) for _ in range(rng.randrange(40)))
    if kind == 2:
        unit = rng.choice((b"y", b"a", b"ai", b"y'y", b"iu", b"y.", b"u'u"))
        return rng.choice((b"", b"mi ", b"lo ")) + unit * (1 + rng.randrange(40))
    if kind == 3:
        opening, closing = rng.choice(((b"lu ", b" li'u"), (b"lo nu ", b" kei ku"),
                                       (b"li vei ", b" ve'o"), (b"to ", b" toi")))
        depth = rng.randrange(8)
        return opening * depth + rng.choice(SEEDS[:3]).encode() + closing * depth
    data = bytearray(rng.choice(SEEDS).encode())
    for _ in range(1 + rng.randrange(4)):
        at = rng.randrange(len(data) + 1)
        op = rng.randrange(4)
        if op == 0 and data:
            del data[at:at + 1 + rng.randrange(4)]
        elif op == 1:
            data[at:at] = rng.choice(FRAGMENTS)
        elif op == 2 and at < len(data):
            data[at] = rng.randrange(256)
        else:
            data[at:at] = rng.choice(SEEDS).encode()[:12]
    return bytes(data)


def corpus(count, seed):
    rng = random.Random(seed)
    cases = set()
    while len(cases) < count:
        cases.add(generate(rng))
    return sorted(cases)


def oracle(grammar, spec, case, rule):
    parser = AstParser(grammar, case, spec.rules, spec.atomic, names=spec.names)
    end, _stack, nodes = parser.rule_state(rule, 0, ())
    return end, nodes


def compare(grammar, spec, cases, outputs):
    """outputs[(rule_id, case)] = runner fields. Returns (differences, stats)."""
    names = sorted(spec.ids, key=spec.ids.get)
    differences = []
    stats = {"compared": 0, "accepted": 0, "ast": 0, "limit": 0, "unsupported": [],
             "per_rule": {rule: 0 for _, rule in RULES}}
    for case in cases:
        for rule_id, rule in RULES:
            plain, plain_limit, ast, ast_limit, truncated, events = outputs[(rule_id, case)]
            if plain_limit != "None" or ast_limit != "None":
                stats["limit"] += 1
                continue
            try:
                end, nodes = oracle(grammar, spec, case, rule)
            except Unsupported as error:
                stats["unsupported"].append((case, rule, str(error)))
                continue
            stats["compared"] += 1
            expected = str(end if end >= 0 else -1)
            if (plain, ast) != (expected, expected) or (truncated == "true" and end >= 0):
                differences.append((case, rule, f"plain {plain} ast {ast} truncated {truncated}",
                                    expected))
                continue
            if end < 0:
                continue
            stats["accepted"] += 1
            stats["per_rule"][rule] += 1
            stats["ast"] += 1
            rust_events, peg_events = json.loads(events), ast_events(nodes, spec.ids)
            if rust_events != peg_events:
                rust_seq, peg_seq = decode(rust_events, names), decode(peg_events, names)
                at = next((i for i, (r, q) in enumerate(zip(rust_seq, peg_seq)) if r != q),
                          min(len(rust_seq), len(peg_seq)))
                differences.append((case, rule, f"AST event {at}: {rust_seq[max(0, at-2):at+3]}",
                                    f"{peg_seq[max(0, at-2):at+3]}"))
    return differences, stats


def main():
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--cases", type=int, default=3000)
    ap.add_argument("--seed", type=int, default=20261209)
    ap.add_argument("--allow-unsupported", action="store_true")
    ap.add_argument("--self-test", action="store_true",
                    help="mutate the PEG; require differences")
    ap.add_argument("--grammar", choices=("peg", "camxes"), default="peg",
                    help="the parser mode and its grammar")
    args = ap.parse_args()
    source, mode = grammar_mode(args.grammar)
    grammar = Grammar(source)
    spec = AstSpec(grammar, source)
    cases = corpus(args.cases, args.seed)
    if args.grammar == "camxes":
        cases = add_pieces(cases, args.seed)
    lines = run_rust_rules([(rule_id, case) for case in cases for rule_id, _ in RULES], mode)
    outputs = {(rule_id, case): line
               for (rule_id, case), line in zip(
                   [(rule_id, case) for case in cases for rule_id, _ in RULES], lines)}
    if args.self_test:
        failed = False
        for label, mutate in (
                ("vowel class loses 'a'",
                 lambda g: g.rules.__setitem__("a", ("class", frozenset(b"A")))),
                ("pause ignores commas",
                 lambda g: g.rules.__setitem__("comma", ("class", frozenset()))),
                ("y-hyphen never matches",
                 lambda g: g.rules.__setitem__("y", ("class", frozenset())))):
            mutated = Grammar(source)
            if not any(name in mutated.rules for name in ("a", "comma", "y")):
                raise RuntimeError("self-test rules missing")
            mutate(mutated)
            differences, _ = compare(mutated, AstSpec(mutated, source), cases, outputs)
            print(f"{label}: {len(differences)} differences")
            if not differences:
                print(f"negative control failed: {label} produced no differences")
                failed = True
        if failed:
            return 1
        print("negative controls detected every mutated PEG")
        return 0
    differences, stats = compare(grammar, spec, cases, outputs)
    for case, rule, actual, expected in differences[:30]:
        print(f"{rule} {case!r} (hex {case.hex()})\n  rust: {actual}\n  peg: {expected}")
    for case, rule, error in stats["unsupported"][:10]:
        print(f"unsupported: {rule} {case!r}: {error}")
    print(f"arbitrary input ({args.grammar}): {len(cases)} cases x {len(RULES)} rules; "
          f"{stats['compared']} compared, {stats['accepted']} accepted by PEG, "
          f"AST events compared for {stats['ast']}; {stats['limit']} skipped for Rust "
          f"resource limits; {len(stats['unsupported'])} unsupported; "
          f"{len(differences)} differences")
    print("  accepted per start rule: " + ", ".join(
        f"{rule} {count}" for rule, count in stats["per_rule"].items()))
    if differences or (stats["unsupported"] and not args.allow_unsupported):
        return 1
    return 0


if __name__ == "__main__":
    sys.setrecursionlimit(200000)
    threading.stack_size(512 * 1024 * 1024)
    result = []
    worker = threading.Thread(target=lambda: result.append(main()))
    worker.start()
    worker.join()
    sys.exit(result[0] if result else 1)
