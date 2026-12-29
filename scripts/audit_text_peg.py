#!/usr/bin/env python3
"""Compare whole-text parsing with the independent PEG interpreter.

The Rust parser (public `lojban_text` start rule, plain and AST modes) and
`peg_oracle.py` evaluate `lojban_text <- text EOF` on the same seeded corpus:
random word sequences, construct templates and ZOI/LA'O quotations. The
interpreter evaluates the ZOI delimiter annotations in its opt-in stateful
mode; any `Unsupported` result is a failure. For every input the PEG accepts,
the complete AST event sequence is compared as well: the interpreter builds
nodes for the rules of the public table in src/ast_names.rs, with the grammar's
atomic rules and selma'o words as leaves. This is a sampled check, not a proof
of equivalence on all inputs.

  python3 scripts/audit_text_peg.py
  python3 scripts/audit_text_peg.py --self-test   # negative control
  python3 scripts/audit_text_peg.py --grammar camxes   # the camxes mode (#96)
"""
import argparse
import json
import multiprocessing
import os
import pathlib
import re
import random
import subprocess
import sys
import tempfile
from concurrent.futures import ProcessPoolExecutor
from differential_audit import compile_runner
from grammar_variants import CAMXES_AST_NAMES, camxes_mode_source
from peg_oracle import (AstParser, Grammar, Unsupported, ast_atomic_rules, ast_events,
                        lexical_rules, lexical_words)

ROOT = pathlib.Path(__file__).resolve().parents[1]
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
ZOI_PREFIXES = ("", "mi cusku ", "lo'u ", "mi ", "lu ")
ZOI_CONTENT = ("hello", "world", "\u65e5\u672c\u8a9e", "x", "42", "a.b", "zoi")
ZOI_SUFFIXES = ("", " cu valsi", " .i mi klama", " si", " le'u cu valsi",
                " li'u cu valsi", " zoi gy x gy")
# Fixed examples with known PEG verdicts, independent of seed and templates.
# (text, accepted): a fixed set of accepted and rejected examples. It is not
# exhaustive per construct; SU, for instance, has no rejected form here.
FIXED_CASES = (
    ("", True), (".i", True), ("mi klama", True), ("mi klama .i do cadzu", True),
    ("lo gerku cu blanu", True), ("lo gerku cu", False), ("lo gerku klama cu", False),
    ("mi klama si", True), ("mi klama si do", True), ("mi klama sa do", True),
    ("mi klama su do cadzu", True), ("mi su", True),
    ("si", True), ("mi si si", False), ("sa", False), ("mi klama sa", False),
    ("zo si cu valsi", True), ("zo", False),
    # #82: quotes are tokens before ZEI/BU; ZEI joins before BU (CLL 21).
    ("zo da bu", True), ("lo'u le'u bu", True), ("zoi zoi zoi bu", True),
    ("da zei bu", True), ("da bu zei da", True), ("zo bu zei de", True),
    ("to mi nelci zo zei toi", True), ("zo da bu si", True), ("da zei zei", False),
    ("broda zei zo bu", True), ("broda zei lo'u da le'u", True), ("broda zei zoi gy da gy", True),
    # SI erases a whole ZEI/BU compound (`broda zei zo bu si`, `mi da zei de si`).
    # CLL 21.1 erases before ZEI/BU are joined; EXTERNAL_CORPUS.md records the difference.
    ("zo bu zei lo'u bu le'u", True), ("broda zei zo bu si", True), ("lo da zei zo zei cu broda", True),
    # A ZEI compound before BU is one BU compound, so SI erases all of it (#82).
    ("da zei da bu si", True), ("mi co zei co bu si do", True), ("de zei di bu si", True),
    ("da bu zei de bu si", True),
    ("broda zei zo", False), ("broda zei lo'u da", False), ("lo'u zei da", False),
    ("lu mi klama li'u cu valsi", True), ("lu mi klama cu valsi", True),
    ("lo'u mi le'u cu valsi", True), ("lo'u mi cu valsi", False),
    ("mi viska lo blanu zei gerku", True), ("mi zei do", True),
    ("zei", False), ("mi zei", False), ("li'u", False),
    ("mi a bu klama", True), ("bu", False),
    ("mi ba'e klama", True), ("ba'e", False),
    ("li re ku'a ci", True), ("li ku'a re ci", False), ("li pa su'i ku'a re ci", False),
    ("ro da zo'u da klama", True), ("zo'u da klama", False),
    ("mi klama vau ui", True), ("mi klama lo nu do cadzu kei ui", True),
    ("zoi gy hello gy", True), ("zoi gy hello GY", True),
    ("mi cusku zoi gy hello world gy", True), ("la'o djan. Jon. djan.", True),
    ("zoi gy gy", True), ("zoi gy hello gy si", True),
    ("zoi gy hello xy", False), ("zoi klama a b klama ku", False), ("zoi", False),
    # Delimiter normalization: comma, h for ', case; mismatches stay rejected.
    ("zoi ba'e x ba,'e", True), ("zoi ba,'e x ba'e", True), ("zoi ba'e x bahe", True),
    ("zoi bahe x ba'e", True), ("zoi ba'e x BA'E", True), ("zoi ba'e x ba'u", False),
    # A comma before any letter of a word (#81): b,a'e is the word ba'e.
    ("zoi ba'e x b,a'e", True), ("zoi ba'e x b,a'u", False), ("la'o djan. x DJAN.", True), ("la'o djan. x djin.", False),
    # The first word equal to the delimiter closes the quotation.
    ("zoi gy x gy gy", True), ("zoi mi x mi zoi do y do", True),
    ("zoi gy x gy si zoi by y by", True),
    ("li vei pa ve'o", True), ("ve'o", False), ("kei", False), ("ku", False),
    ("mi ku'o", False), ("mi klama vau vau", False),
    # Explicit terminators and rare selma'o that the random corpus never
    # completes; found by scripts/rule_coverage.py (#42).
    ("mi klama be do be'o", True), ("mi klama be do bei la djan. be'o", True),
    ("li pa bi'e su'i re du li ci", True), ("mi klama fi'o zarci fe'u do", True),
    ("li tei by cy foi du li pa", True), ("li fu'a pa boi re boi su'i", True),
    ("li fu'a pa re su'i du li ci", False),
    ("lo gerku goi ko'a ge'u cu klama", True), ("mi ke blanu gerku ke'e", True),
    ("mi klama ke lo zarci ke'e", False), ("li jo'i pa re te'u du li pa", True), ("li jo'i pa re du li pa", True),
    ("li pe'o su'i pa re ku'e du li ci", True), ("li pa lo'o du li pa", True),
    ("li pa ma'o fy te'u re du li ci", True), ("mi me la djan. me'u", True),
    ("li mo'e lo gerku te'u du li pa", True), ("mi klama nu'i do nu'u", True),
    ("mi klama pa roi", True), ("mi klama lo zarci poi xamgu zi'e noi barda", True),
    ("tu'e mi klama tu'u", True), ("mi klama sei do cadzu se'u", True),
    ("mi klama ve'a fe'e di'i", True), ("mi klama lo zaircalci", True),
    ("mi klama lo pairsoi", True), ("mi klama lo nunrmatma", True),
)


def load_cases(path):
    """(text, accepted) pairs from a tab-separated file: `1` or `0`, a tab, the text.

    Blank lines and lines starting with `#` are ignored; the text is taken
    verbatim (UTF-8, no escapes), so a case cannot contain a tab or newline.
    """
    cases = []
    for number, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
        if not line.strip() or line.startswith("#"):
            continue
        verdict, sep, text = line.partition("\t")
        if not sep or verdict not in ("0", "1"):
            raise ValueError(f"{path.name}:{number}: expected '0|1<TAB>text'")
        cases.append((text, verdict == "1"))
    return tuple(cases)


# Inputs that reach branch outcomes the seeded corpus does not; selected by
# scripts/rule_coverage.py --find-cases (#42).
FIXED_CASES += load_cases(ROOT / "tests/corpus/rule_coverage_cases.tsv")


def vocabulary(grammar):
    words = sorted({word.decode() for word, _ in lexical_words(grammar)})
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
        roll = rng.random()
        if roll < 0.2:
            delim = rng.choice(pools["any"] + ["gy", "by", "dy"])
            close = rng.choice((delim, delim, delim.upper(), delim.replace("'", "h"),
                                delim.replace("'", ",'"), delim[:1] + "," + delim[1:],
                                rng.choice(pools["any"])))
            if rng.random() < 0.2:
                delim, close = close, delim
            content = [rng.choice(ZOI_CONTENT + (rng.choice(pools["any"]), delim.upper(),
                                                 delim + "s"))
                       for _ in range(rng.randint(0, 3))]
            text = (rng.choice(ZOI_PREFIXES) + rng.choice(("zoi", "la'o", "ZOI", "la,'o"))
                    + " " + " ".join([delim] + content + [close]) + rng.choice(ZOI_SUFFIXES))
        elif roll < 0.6:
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


def run_rust_rules(requests, mode=None):
    """Run (StartRule id, bytes) requests through one long-lived Rust parser."""
    payload = "".join(f"{rule}\t{case.hex()}\n" for rule, case in requests)
    with tempfile.TemporaryDirectory() as tmp:
        exe = compile_runner(ROOT / "src/lib.rs", pathlib.Path(tmp) / "current", mode)
        lines = subprocess.run([str(exe)], input=payload, stdout=subprocess.PIPE,
                               text=True, check=True, timeout=600).stdout.splitlines()
    if len(lines) != len(requests):
        raise RuntimeError("unexpected runner output count")
    return [line.split("\t") for line in lines]


def run_rust(cases, mode=None):
    return run_rust_rules([(0, case) for case in cases], mode)


# Material for the constructions on which the two modes differ (#96), and
# fixed examples of them: (text, accepted by the peg mode, by the camxes mode).
CAMXES_PIECES = (b"2", b"10", b"0", b"3,4", b",7", b"pa2", b"2pa", b"re 3", b"b1", b"d3n", b"4j",
                 b"2a", b"2'a", b"5h", b"2ka", b"2klama", b"li 2", b" 8 ", b"9si", b"6bu", b"1zei",
                 b"pier", b"juel", b"n,ia", b"bliu", b"klua", b"iu", b"ua", b"tniar", b"r'ia", b"dji,a",
                 b"mi si ", b"broda si si ", b" si", b",", b",,", b" ,",
                 b" pu broda", b" ca klama", b" bai pu mi", b" ge mi do gi do mi", b" ge le broda gi",
                 b" ce'e pu brode ", b" be pu broda ", b" ne ca klama ", b" ganai mi ginai do ",
                 b" zo y ", b" zo .y. co", b" zo", b" y bu", b" zei zei", b" zei zo cu", b" zei zoi gy. x .gy.",
                 b" zei lo'u", b" yyy bu", b" yyyyybu", b" zoyy", b" miyy", b" su bu", b" fa'o zei da", b" fa'o bu", b" si bu", b" su zei da", b" sa bu")
CAMXES_CASES = (
    ("li 2", False, True), ("3", False, True), ("li 1,0", False, True), ("li pa2", False, True),
    ("li 2pa", False, True), ("mi klama 2 roi", False, True), ("la d3n. klama", False, True),
    ("2 bu", False, True), ("li 2 si re", False, True), ("mi 2klama", False, True),
    ("li 2a", False, False), ("li 2'a", False, False), ("li 2 lo", False, False),
    ("la pier. klama", True, False), ("mi tatpiu", False, False), ("la pi,er. klama", True, False),
    ("la uan. klama", True, True), ("mi ue klama", True, True),
    ("mi,", False, True), ("la djan,", False, True), ("mi klama ,,", False, True), (",", False, True),
    ("mi si si klama", False, True), ("mi si si", False, True), ("mi si nai", True, True),
    ("zo y", True, False), ("zo y co", False, True), ("zo y bu", True, True),
    ("broda zei lo'u da le'u", True, False), ("zo bu zei lo'u bu le'u", True, False),
    ("broda zei zo", False, True), ("broda zei lo'u da", False, True), ("broda zei zoi gy da", False, True),
    ("y bu", True, True), (".y. bu bu", False, True), ("klama .y. bu klama", True, False),
    ("yyy bu", True, True), ("yyy bu si", True, True), ("yyy bu bu", False, True),
    ("li yyybu", False, True), ("yyy bu zei da", False, True), ("me yyy bu bu", True, True),
    ("zoyy", True, True), ("mi cusku zo,yy", True, True), ("miyy", True, False),
    ("su bu", True, True), ("mi klama su bu", True, True), ("su zei da klama", True, True),
    ("da su su bu klama", True, True), ("su zei zo su", True, True), ("mi klama su", True, True),
    ("si bu si si bu", True, False), ("da zei zei", False, True), ("klama zei zo cu", True, False),
    ("mi fa'o zei da co", False, True), ("nu broda pu brode", True, False), ("mi pu broda", True, True),
    ("ge mi do gi do mi broda", False, True), ("ge mi do gi do broda", False, False),
    # SA, SI and SU.
    ("lo'u zei da", False, True), ("da ni'o to su toi", False, True),
    ("bu si", True, False), ("zei si", True, False), ("fa'o si bu", False, True), ("lo'u si", False, True),
    ("broda brode si bu", False, True), ("da ni'o", False, True), ("broda .i bo", False, True),
    ("tu'e", False, True), ("lo sa by", False, True), ("le brodi sa brodo", True, False),
    ("li pa su'i sa vu'u re", False, True), ("mi klama sa do sa ti", True, True),
    ("meris i te zau nai ki ja'a ve jo je'a ja'i ki xe je'i cu'e bo to'i jei pe'o sa "
     "to'i nai nai .alis. mi'i nai", True, False),
    ("nai nai la. .alis. to fe sa to'i nai meris ke'i xe mi'i ga'o", True, False),
    ("nainai na ja nai bei ja'a ku ke'o zarci sa ki'e meris", True, False),
    ("nai djan. i na je nai bo no'i na i i ja'a e to pe'o sa to nai bi'i", True, False),
)


def add_pieces(cases, seed):
    """`cases`, with CAMXES_PIECES put at random places of about half of them."""
    rng = random.Random(seed)
    out = {text.encode() for text, _, _ in CAMXES_CASES}
    for case in cases:
        if rng.random() < 0.5:
            data = bytearray(case)
            for _ in range(rng.randint(1, 3)):
                gaps = [i for i, b in enumerate(data) if b == 0x20] or [0, len(data)]
                at = rng.choice(gaps) if rng.random() < 0.7 else rng.randint(0, len(data))
                data[at:at] = rng.choice((b"", b" ")) + rng.choice(CAMXES_PIECES)
            case = bytes(data)
        out.add(case)
    return sorted(out)


def grammar_mode(name):
    """(grammar source, `Mode` variant for the runner) of a --grammar value."""
    if name == "camxes":
        return camxes_mode_source(), "Camxes"
    return (ROOT / "grammar/lojban.peg").read_text(encoding="utf-8"), None


def quote_kind(case):
    text = case.lower().replace(b",", b"").replace(b"h", b"'")
    words = set(text.split())
    return ("la'o" if b"la'o" in words else "zoi" if b"zoi" in words else "other")


class AstSpec:
    """Rules recorded in the AST (public ID table) and which of them are leaves."""
    def __init__(self, grammar, source):
        names = re.findall(r'^\s+"([^"]+)",',
                           (ROOT / "src/ast_names.rs").read_text(encoding="utf-8"), re.M)
        if len(names) != 187 or names != sorted(names):
            raise RuntimeError("unexpected AST rule table")
        self.ids = {name: i for i, name in enumerate(names)}
        self.rules = set(names)
        self.atomic = set(ast_atomic_rules(source)) | (set(lexical_rules(grammar)) & self.rules)
        # Rules recorded under another node name (`term_sa` as sa_clause, camxes mode).
        self.names = {rule: node for rule, node in CAMXES_AST_NAMES.items()
                      if rule in grammar.rules}
        known = set(grammar.rules) | set(self.names.values())
        if not self.atomic <= self.rules or self.rules - known:
            raise RuntimeError("AST rules missing from the grammar")


def decode(events, names):
    return [(names[events[i] >> 1], "exit" if events[i] & 1 else "enter", events[i + 1])
            for i in range(0, len(events), 2)]


def compare(grammar, cases, outputs, spec):
    differences, accepted, verdicts, ast_checked = [], 0, {}, 0
    names = sorted(spec.ids, key=spec.ids.get)
    for case, (plain, plain_limit, ast, ast_limit, truncated, events) in zip(cases, outputs):
        try:
            parser = AstParser(grammar, case, spec.rules, spec.atomic, names=spec.names)
            peg, _stack, nodes = parser.rule_state("lojban_text", 0, ())
        except Unsupported as error:
            raise RuntimeError(f"PEG interpreter cannot evaluate {case!r}: {error}") from error
        expected = str(peg if peg >= 0 else -1)
        actual = (plain, plain_limit, ast, ast_limit, truncated)
        if actual != (expected, "None", expected, "None", "false"):
            differences.append((case, actual, expected))
        elif peg >= 0:
            ast_checked += 1
            rust_events, peg_events = json.loads(events), ast_events(nodes, spec.ids)
            if rust_events != peg_events:
                rust_seq, peg_seq = decode(rust_events, names), decode(peg_events, names)
                at = next((i for i, (r, q) in enumerate(zip(rust_seq, peg_seq)) if r != q),
                          min(len(rust_seq), len(peg_seq)))
                differences.append((case, f"AST event {at}: {rust_seq[max(0, at-2):at+3]}",
                                    f"{peg_seq[max(0, at-2):at+3]}"))
        accepted += peg >= 0
        verdicts[case] = peg >= 0
    return differences, accepted, verdicts, ast_checked


_JOB = None  # arguments of compare(), inherited by the forked workers


def _compare_chunk(chunk):
    grammar, cases, outputs, spec, count = _JOB
    return compare(grammar, cases[chunk::count], outputs[chunk::count], spec)


def compare_parallel(grammar, cases, outputs, spec):
    """compare() split over the available CPUs, with the same result.

    The workers are forked, so they see the grammar as it is now (mutations
    included). An exception in a worker, or its death, is raised here.
    """
    global _JOB
    if len(cases) != len(outputs) or cases != sorted(set(cases)):
        raise ValueError("cases must be sorted, unique and paired with outputs")
    count = len(os.sched_getaffinity(0))
    _JOB = (grammar, cases, outputs, spec, count)
    try:
        # Unlike multiprocessing.Pool, this raises when a worker is killed.
        with ProcessPoolExecutor(count, multiprocessing.get_context("fork")) as pool:
            parts = list(pool.map(_compare_chunk, range(count)))
    finally:
        _JOB = None
    verdicts = {}
    for part in parts:
        verdicts.update(part[2])
    if len(verdicts) != len(cases):
        raise RuntimeError(f"compared {len(verdicts)} of {len(cases)} cases")
    # `cases` is sorted, so sorting by case restores the serial order.
    differences = sorted((d for part in parts for d in part[0]), key=lambda d: d[0])
    return (differences, sum(part[1] for part in parts), verdicts,
            sum(part[3] for part in parts))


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
                    help="mutate the PEG and the AST rule set; require differences")
    ap.add_argument("--grammar", choices=("peg", "camxes"), default="peg",
                    help="the parser mode and its grammar")
    args = ap.parse_args()
    sys.setrecursionlimit(100000)
    source, mode = grammar_mode(args.grammar)
    grammar = Grammar(source)
    spec = AstSpec(grammar, source)
    peg_source = grammar_mode("peg")[0]
    cases = corpus(Grammar(peg_source), args.cases, args.seed)
    fixed = list(FIXED_CASES)
    if args.grammar == "camxes":
        cases = sorted({*add_pieces(cases, args.seed), *(text.encode() for text, _ in FIXED_CASES)})
        changed = {text for text, _, _ in CAMXES_CASES}
        fixed = [(text, expected) for text, expected in fixed if text not in changed]
        fixed += [(text, expected) for text, _, expected in CAMXES_CASES]
    outputs = run_rust(cases, mode)
    if args.self_test:
        # Each mutation must be detected: a syntax rule, the ZOI delimiter
        # check (POP-EQ dropped, so any closing word ends the quotation), a
        # rule left out of the AST, and an atomic rule given children.
        failed = False
        for label, mutate in (
                ("CU_clause never matches",
                 lambda g, a: g.rules.__setitem__("CU_clause", ("class", frozenset()))),
                ("zoi_close without POP-EQ",
                 lambda g, a: g.annotations.pop("zoi_close")),
                ("sumti not recorded in the AST",
                 lambda g, a: a.rules.discard("sumti")),
                ("lujvo not atomic",
                 lambda g, a: a.atomic.discard("lujvo")),
                *([("the grammar of the peg mode", None)] if args.grammar == "camxes" else [])):
            mutated = Grammar(source if mutate else peg_source)
            mutated_spec = AstSpec(mutated, source if mutate else peg_source)
            if mutate:
                mutate(mutated, mutated_spec)
            differences, accepted, _, _ = compare_parallel(mutated, cases, outputs, mutated_spec)
            for case, actual, expected in differences[:3]:
                print(f"{case!r}\n  rust: {actual}\n  peg: {expected}")
            print(f"{label}: {len(cases)} cases; {accepted} accepted by PEG; "
                  f"{len(differences)} differences")
            if not differences:
                print(f"negative control failed: {label} produced no differences")
                failed = True
        if failed:
            return 1
        print("negative controls detected every mutated PEG")
        return 0
    differences, accepted, verdicts, ast_checked = compare_parallel(grammar, cases, outputs, spec)
    for case, actual, expected in differences[:30]:
        print(f"{case!r}\n  rust (plain, limit, ast, limit, truncated): {actual}\n  peg: {expected}")
    print(f"lojban_text ({args.grammar}): {len(cases)} cases; {accepted} accepted by PEG; "
          f"{len(differences)} differences; AST events compared for {ast_checked}")
    for kind in ("zoi", "la'o"):
        subset = [case for case in cases if quote_kind(case) == kind]
        print(f"  containing {kind.upper()}: {len(subset)} cases; "
              f"{sum(verdicts[case] for case in subset)} accepted")
    wrong = [(text, expected) for text, expected in fixed
             if verdicts[text.encode()] != expected]
    for text, expected in wrong:
        print(f"fixed case {text!r}: expected PEG accepted={expected}")
    print(f"fixed cases: {len(fixed)}; "
          f"{sum(expected for _, expected in fixed)} expected accepted; "
          f"{len(wrong)} unexpected PEG verdicts")
    if wrong:
        return 1
    if accepted * 10 < len(cases):
        print("corpus too weak: under 10% accepted")
        return 1
    return 1 if differences else 0


if __name__ == "__main__":
    raise SystemExit(main())
