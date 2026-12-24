#!/usr/bin/env python3
"""Differential audit of the optimized parser (development only).

Run from the repository with full history:
  python3 scripts/differential_audit.py --mode legacy
  python3 scripts/differential_audit.py --mode unpruned
Results compare consumed byte positions, resource limits and complete AST events.
The legacy parser is a regression reference, not a grammar oracle.
"""
import argparse
import hashlib
import itertools
import json
import pathlib
import random
import re
import shutil
import subprocess
import sys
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

def compile_runner(source, directory, mode=None):
    """The runner uses the default grammar mode unless `mode` names a `Mode` variant."""
    directory.mkdir()
    lib = directory / "liblojban_peg_rs.rlib"
    exe = directory / ("runner.exe" if __import__("os").name == "nt" else "runner")
    harness = directory / "runner.rs"
    text = HARNESS
    if mode is not None:
        created = "LojbanParser::new());\n"
        if text.count(created) != 1:
            raise RuntimeError("the harness no longer creates one parser")
        text = text.replace(created, created + f"    parser.set_mode(lojban_peg_rs::Mode::{mode});\n")
    harness.write_text(text, encoding="utf-8")
    run(["rustc", "--edition=2021", "--crate-name", "lojban_peg_rs",
         "--crate-type", "rlib", "-O", str(source), "-o", str(lib)])
    run(["rustc", "--edition=2021", "-O", str(harness),
         "--extern", f"lojban_peg_rs={lib}", "-o", str(exe)])
    return exe

GATE_LIMITS = (1, 2, 4, 8, 16, 32, 64, 256)

def gate_cases():
    """Inputs of --mode gate-limits: gate words in a few contexts."""
    return [(0, (prefix + gate + suffix).encode()) for prefix, gate, suffix in itertools.product(
        ("", "mi ", "lo nu ", "mi klama .i "),
        ("sa", "si", "su", "bu", "BU"),
        ("i", "i ", "i mi", "I?", "iy", "Iy", "iu", "u!su", "e.sa", "a\nklama"),
    )]

def force_gates_open(src_dir):
    """In the copy of src at src_dir, force the gates open after the scan.
    This bypasses FIRST-set and magic-word gate pruning, but retains Trie and
    phonology optimizations. It is not an independent PEG."""
    path = src_dir / "lib.rs"
    source = path.read_text(encoding="utf-8")
    marker = "        self.ast_mode = record_ast;"
    if source.count(marker) != 1:
        raise RuntimeError("Cannot locate parse initialization")
    fields = ("last_sa", "last_si", "last_su", "last_bahe", "last_pre",
              "last_zei", "last_bu", "last_guard", "last_zohu")
    override = "".join(f"        self.{field} = i32::MAX;\n" for field in fields)
    path.write_text(source.replace(marker, override + marker), encoding="utf-8")

def gate_limit_errors(cases, current, reference, opened, ledger):
    """Check --mode gate-limits outputs ((rule, input, limit) cases; outputs of
    the current parser, the pre-gate base and the current parser with gates
    forced open). A difference from the pre-gate base is allowed only in two
    cases:
    - the input's grammar change is reviewed in the legacy ledger, and the
      gated result equals the gates-open one; or the gates-open parser stops
      at the recursion limit and the gated result equals the gated result at
      the highest limit (the gates skip only attempts that fail, so the gated
      parser may finish within a limit that the gates-open one exceeds);
    - the pre-gate base stopped at the recursion limit, the current parser did
      not, and the gated result equals the gates-open one (a grammar change
      that ends the parse earlier).
    Every other case must satisfy INV-11 (docs/INVARIANTS.md): the gated
    result equals the gates-open one unless the gates-open parser alone stops
    at the recursion limit (R-5).
    Returns (differences, attributed)."""
    limit = "Some(RecursionLimit)"
    listed = {value for _, value in ledger}
    top = max(GATE_LIMITS)
    full = {(case[0], case[1]): a for case, a in zip(cases, current) if case[2] == top}
    differences, attributed = [], 0
    for case, a, b, c in zip(cases, current, reference, opened):
        a_limit, b_limit, c_limit = (x.split("\t")[1] == limit for x in (a, b, c))
        if a == b:
            if not (a == c or (c_limit and not a_limit)):
                differences.append((case, a, c))
            continue
        if case[1] in listed:
            ok = a == c or (c_limit and not a_limit and a == full.get((case[0], case[1])))
        else:
            ok = b_limit and not a_limit and a == c
        if ok:
            attributed += 1
        else:
            differences.append((case, a, b if case[1] not in listed else c))
    return differences, attributed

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

LEDGER = ROOT / "tests/corpus/legacy_grammar_changes.tsv"
LEDGER_HEADER = """# Reviewed grammar changes since the legacy parser (BASE in scripts/differential_audit.py).
# Every difference in `--mode legacy` must be listed here (rule: the StartRule id,
# 0 lojban_text to 6 CMAVO; word rules since #81), with the
# verdict and the SHA-256 (first 16 hex digits) of the whole runner output line
# (verdict, limit, AST verdict, AST limit, truncation and every AST event) for the
# legacy and the current parser. An entry that no longer differs, or differs in
# any other way, fails the audit. Add entries only with the change that causes
# them (`--record-ledger ISSUE`), so that they are reviewed with it.
# The last column is the input in readable form (\\, \\t, \\n, \\r and \\xNN
# escapes); it must equal the hex input, which is what is compared.
# issue\trule\thex\tlegacy\tcurrent\tlegacy_sha256\tcurrent_sha256\ttext
"""

def summary(output):
    plain, plain_limit = output.split("\t")[:2]
    return f"{plain} {plain_limit}"

def digest(output):
    return hashlib.sha256(output.encode("utf-8")).hexdigest()[:16]

def readable(value):
    """The input as text for the ledger's last column: printable ASCII as is,
    with backslash, tab, newline, carriage return and other bytes escaped."""
    escapes = {0x5c: "\\\\", 0x09: "\\t", 0x0a: "\\n", 0x0d: "\\r"}
    return "".join(escapes.get(byte, chr(byte) if 0x20 <= byte < 0x7f else f"\\x{byte:02x}")
                   for byte in value)

def ledger_entry(issue, case, current, reference):
    rule, value = case
    return (issue, rule, value, summary(reference), summary(current),
            digest(reference), digest(current))

def load_ledger(path=LEDGER):
    """Map (rule, input) to its reviewed ledger entry."""
    ledger = {}
    if not path.exists():
        return ledger
    for number, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
        if not line or line.startswith("# "):
            continue
        fields = line.split("\t")
        if len(fields) != 8:
            raise ValueError(f"{path.name}:{number}: expected 8 fields")
        issue, rule, value, legacy, current, legacy_sha, current_sha, text = fields
        if not re.fullmatch(r"#\d+(,#\d+)*", issue):
            raise ValueError(f"{path.name}:{number}: issue must look like #75 or #75,#77")
        if rule not in ("0", "1", "2", "3", "4", "5", "6"):
            raise ValueError(f"{path.name}:{number}: rule must be a StartRule id (0 to 6)")
        case = (int(rule), bytes.fromhex(value))
        if text != readable(case[1]):
            raise ValueError(f"{path.name}:{number}: text does not match the hex input")
        if case in ledger:
            raise ValueError(f"{path.name}:{number}: duplicate entry")
        ledger[case] = (issue, case[0], case[1], legacy, current, legacy_sha, current_sha)
    return ledger

def write_ledger(ledger, path=LEDGER):
    rows = sorted(ledger.values(), key=lambda entry: (entry[1], entry[2]))
    path.write_text(LEDGER_HEADER + "".join(
        f"{issue}\t{rule}\t{value.hex()}\t{legacy}\t{current}\t{legacy_sha}\t{current_sha}"
        f"\t{readable(value)}\n"
        for issue, rule, value, legacy, current, legacy_sha, current_sha in rows),
        encoding="utf-8")

def check_ledger(results, ledger):
    """Check legacy differences against the reviewed ledger.

    `results` maps every compared case to (current output, legacy output).
    Returns (listed differences, errors). A difference that is not listed,
    is for another start rule, or whose verdict, limit or AST differs from the
    listed one is an error, and so is a listed entry that was not compared or
    no longer differs."""
    listed, errors = [], []
    for case, (current, reference) in results.items():
        if current == reference:
            if case in ledger:
                errors.append(f"listed but no longer differs: {case!r}")
            continue
        if case not in ledger:
            errors.append(f"difference not in {LEDGER.name}: {case!r}")
        elif ledger[case][3:] != ledger_entry("", case, current, reference)[3:]:
            errors.append(f"difference does not match {LEDGER.name}: {case!r}")
        else:
            listed.append((case, current))
    for case in ledger:
        if case not in results:
            errors.append(f"listed but not compared: {case!r}")
    return listed, errors

def record_entries(differences, ledger, issue, wrong):
    """Add to `ledger` the unlisted differences ((case, current, legacy)
    triples, any start rule) whose case is not in `wrong`, the cases on which
    the current parser disagrees with the PEG interpreter. Returns how many."""
    added = 0
    for case, current, reference in differences:
        if case not in ledger and case not in wrong:
            ledger[case] = ledger_entry(issue, case, current, reference)
            added += 1
    return added

def oracle_rejects(texts):
    """Inputs among `texts` ((case, current output) pairs) on which the current
    parser disagrees with the independent PEG interpreter on grammar/lojban.peg
    for the case's start rule (whole verdict, resource limit and every AST
    event, as audit_text_peg.py and audit_arbitrary_peg.py)."""
    if not texts:
        return set()
    from audit_arbitrary_peg import RULES, oracle
    from audit_text_peg import AstSpec, ast_events, compare
    from peg_oracle import Grammar
    sys.setrecursionlimit(max(sys.getrecursionlimit(), 100000))
    source = (ROOT / "grammar/lojban.peg").read_text(encoding="utf-8")
    grammar = Grammar(source)
    spec = AstSpec(grammar, source)
    text = [(value, current) for (rule, value), current in texts if rule == 0]
    mismatches, _, _, _ = compare(grammar, [v for v, _ in text],
                                  [current.split("\t") for _, current in text], spec)
    wrong = {(0, value) for value, _, _ in mismatches}
    names = dict(RULES)
    for (rule, value), current in texts:
        if rule == 0:
            continue
        plain, plain_limit, ast, ast_limit, truncated, events = current.split("\t")
        end, nodes = oracle(grammar, spec, value, names[rule])
        expected = str(end if end >= 0 else -1)
        if ((plain, plain_limit, ast, ast_limit, truncated) != (expected, "None", expected, "None", "false")
                or (end >= 0 and json.loads(events) != ast_events(nodes, spec.ids))):
            wrong.add((rule, value))
    return wrong

def self_test():
    """Negative controls for the ledger check (no compilation)."""
    ok_case, other = (0, b"si mi klama"), (0, b"y mi klama")
    legacy = "-1\tNone\t-1\tNone\tfalse\t[]"
    current = "11\tNone\t11\tNone\tfalse\t[(0, 0, 11)]"
    ledger = {ok_case: ledger_entry("#75", ok_case, current, legacy)}
    def errors(results, entries=ledger):
        return check_ledger(results, entries)[1]
    assert errors({ok_case: (current, legacy)}) == [], "listed difference must pass"
    controls = {
        "unlisted difference": {ok_case: (current, legacy), other: (current, legacy)},
        "AST-only change": {ok_case: (current.replace("11)]", "10)]"), legacy)},
        "verdict change": {ok_case: (legacy, current)},
        "limit change": {ok_case: (current.replace("None", "Some(RecursionLimit)", 1), legacy)},
        "legacy output change": {ok_case: (current, legacy.replace("false", "true"))},
        "unlisted other start rule": {ok_case: (current, legacy), (6, b"si"): (current, legacy)},
        "same input under another start rule": {ok_case: (current, legacy),
                                                (6, b"si mi klama"): (current, legacy)},
        "listed but equal": {ok_case: (legacy, legacy)},
        "listed but not compared": {},
    }
    for name, results in controls.items():
        assert errors(results), f"{name} must fail"
    # A listed word-rule entry is held to its outputs like a rule-0 entry.
    word_case = (6, b"si")
    word_ledger = {**ledger, word_case: ledger_entry("#81", word_case, current, legacy)}
    both = {ok_case: (current, legacy), word_case: (current, legacy)}
    assert errors(both, word_ledger) == [], "listed word-rule difference must pass"
    for name, changed in {"word-rule current change": (current.replace("11)]", "10)]"), legacy),
                          "word-rule legacy change": (current, legacy.replace("false", "true"))}.items():
        assert errors({**both, word_case: changed}, word_ledger), f"{name} must fail"
    with tempfile.TemporaryDirectory() as tmp:
        path = pathlib.Path(tmp) / "ledger.tsv"
        write_ledger(ledger, path)
        assert load_ledger(path) == ledger, "ledger must round-trip"
        for bad in ("#75\t7\t7369\ta\tb\tc\td\tsi", "75\t0\t7369\ta\tb\tc\td\tsi", "#75\t0\t7369",
                    "#75\t0\t7369\ta\tb\tc\td"):
            path.write_text(bad + "\n", encoding="utf-8")
            try:
                load_ledger(path)
            except ValueError:
                continue
            raise AssertionError(f"malformed ledger line must fail: {bad!r}")
        for bad in ("#75\t0\t7369\ta\tb\tc\td\tsx", "#75\t0\t0969\ta\tb\tc\td\tti"):
            path.write_text(bad + "\n", encoding="utf-8")
            try:
                load_ledger(path)
            except ValueError:
                continue
            raise AssertionError(f"text that does not match the hex input must fail: {bad!r}")
    assert readable(b"a\\b\tc\nd\re\x00\xe2") == "a\\\\b\\tc\\nd\\re\\x00\\xe2", "readable escapes"
    # --record-ledger: only unlisted differences that the PEG interpreter
    # confirms are added, for any start rule; a refuted case of one rule does
    # not refute the same input under another rule.
    entries = dict(ledger)
    new_case, refuted, start_rule = (0, b"zo"), (0, b"mi"), (6, b"mi")
    added = record_entries([(ok_case, current, legacy), (new_case, current, legacy),
                            (refuted, current, legacy), (start_rule, current, legacy)],
                           entries, "#99", {refuted})
    assert added == 2 and set(entries) == {ok_case, new_case, start_rule}, \
        "record must skip listed and refuted cases"
    assert entries[ok_case] == ledger[ok_case], "record must keep listed entries"
    with tempfile.TemporaryDirectory() as tmp:
        path = pathlib.Path(tmp) / "ledger.tsv"
        write_ledger(entries, path)
        assert load_ledger(path) == entries, "a word-rule entry must round-trip"
    # The PEG interpreter check: a rejected input passes only as a rejection
    # without a resource limit; an accepted input needs its AST events.
    rejected = "-1\tNone\t-1\tNone\tfalse\t[]"
    assert oracle_rejects([((0, b"zo"), rejected)]) == set(), "PEG-confirmed rejection must pass"
    assert oracle_rejects([((6, b"klama"), rejected)]) == set(), "PEG-confirmed word-rule rejection must pass"
    assert oracle_rejects([((6, b"mi"), rejected)]) == {(6, b"mi")}, "PEG check: word-rule verdict must fail"
    oracle_controls = {
        "wrong verdict": (b"mi klama", rejected),
        "wrong limit": (b"zo", rejected.replace("None", "Some(RecursionLimit)")),
        "wrong AST": (b"mi klama", "8\tNone\t8\tNone\tfalse\t[]"),
    }
    for name, (value, output) in oracle_controls.items():
        assert oracle_rejects([((0, value), output)]) == {(0, value)}, f"PEG check: {name} must fail"
    # --mode gate-limits: a difference from the pre-gate base needs a reviewed
    # input (or a base that stopped at the limit) and the gates-open result;
    # every other case must equal the gates-open result (INV-11, R-5).
    deep = "-1\tSome(RecursionLimit)\t-1\tSome(RecursionLimit)\tfalse\t[]"
    gate_ok = {
        "listed, equal to gates-open": [((0, ok_case[1], 16), current, legacy, current)],
        "listed, gates-open at the limit, gated as at the top limit": [
            ((0, ok_case[1], 16), current, legacy, deep), ((0, ok_case[1], 256), current, current, current)],
        "base at the limit, equal to gates-open": [((0, b"zo", 16), legacy, deep, legacy)],
        "equal to base, gates-open alone at the limit (R-5)": [((0, b"zo", 16), legacy, legacy, deep)],
    }
    gate_controls = {
        "unlisted difference": [((0, b"zo", 16), current, legacy, current)],
        "listed, gates-open differs": [((0, ok_case[1], 16), current, legacy, legacy)],
        "listed, gates-open at the limit, gated not as at the top limit": [
            ((0, ok_case[1], 16), current, legacy, deep), ((0, ok_case[1], 256), legacy, legacy, legacy)],
        "base at the limit, gates-open differs": [((0, b"zo", 16), legacy, deep, current)],
        "base at the limit, gates-open at the limit": [((0, b"zo", 16), legacy, deep, deep)],
        "both at the limit, outputs differ": [((0, b"zo", 16), deep, deep.replace("[]", "[1]"), deep)],
        "current at the limit, base not": [((0, b"zo", 16), deep, legacy, deep)],
        "equal to base, gates-open differs (INV-11)": [((0, b"zo", 16), legacy, legacy, current)],
        "equal to base, gated alone at the limit (INV-11)": [((0, b"zo", 16), deep, deep, legacy)],
    }
    for name, rows in gate_ok.items():
        assert gate_limit_errors(*map(list, zip(*rows)), ledger)[0] == [], f"gate-limits: {name} must pass"
    for name, rows in gate_controls.items():
        assert gate_limit_errors(*map(list, zip(*rows)), ledger)[0], f"gate-limits: {name} must fail"
    # The checked-in ledger must be exactly what --record-ledger writes, so
    # that recording again (for example after a merge) reproduces it byte for byte.
    with tempfile.TemporaryDirectory() as tmp:
        path = pathlib.Path(tmp) / "ledger.tsv"
        write_ledger(load_ledger(), path)
        if path.read_bytes() != LEDGER.read_bytes():
            raise AssertionError(f"{LEDGER.name} is not in the form --record-ledger writes; "
                                 "sort it by input and rewrite the text column")
    print(f"ledger self-test: {len(controls) + 2 + len(oracle_controls) + len(gate_controls)} negative controls failed as expected")

def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--mode", choices=["legacy", "unpruned", "pr10-base", "gate-limits"])
    ap.add_argument("--self-test", action="store_true", help="run the ledger negative controls only")
    ap.add_argument("--record-ledger", metavar="ISSUE",
                    help="legacy mode: add unlisted lojban_text differences confirmed by the PEG interpreter")
    ap.add_argument("--pairs", type=int, default=1000)
    ap.add_argument("--report-only", action="store_true", help="report differences without failing CI")
    ap.add_argument("--snapshot", type=pathlib.Path, help="write pre-PR native reference results for Wasm validation")
    ap.add_argument("--lexical-report", type=pathlib.Path, help="contextualize corrected lexical cases in unpruned comparison")
    args = ap.parse_args()
    if args.self_test:
        self_test()
        return 0
    if args.mode is None:
        ap.error("--mode is required")
    if args.record_ledger and args.mode != "legacy":
        ap.error("--record-ledger requires legacy mode")
    if args.lexical_report and args.mode != "unpruned":
        ap.error("--lexical-report requires unpruned mode")
    if args.snapshot and args.mode != "pr10-base":
        ap.error("--snapshot requires pr10-base")
    if args.mode == "gate-limits":
        cases = gate_cases()
    elif args.mode == "pr10-base":
        cases = [(0, line) for line in (ROOT / "scripts/vy_public_cases.txt").read_bytes().splitlines()]
    else:
        cases = corpus(args.mode, args.pairs)
    ledger = load_ledger() if args.mode in ("legacy", "gate-limits") else {}
    if args.mode == "legacy":
        # Always compare the reviewed inputs, whatever the generated corpus
        # holds, and the gate-limits inputs without a limit: a grammar change
        # that reaches them is reviewed here before gate-limits accepts it.
        cases = sorted(set(cases) | set(ledger) | set(gate_cases()))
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
        cases = [(rule, value, limit) for rule, value in cases for limit in GATE_LIMITS]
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
            force_gates_open(ref_src)
        reference = compile_runner(ref_src / "lib.rs", tmp / "ref-bin")
        runners = [current, reference]
        if args.mode == "gate-limits":
            open_src = tmp / "open"
            shutil.copytree(ROOT / "src", open_src)
            force_gates_open(open_src)
            runners.append(compile_runner(open_src / "lib.rs", tmp / "open-bin"))
        outputs = [run([str(exe)], input=payload, stdout=subprocess.PIPE,
                       timeout=180).stdout.splitlines() for exe in runners]
    if any(len(out) != len(cases) for out in outputs):
        raise RuntimeError("Unexpected runner output count")
    if args.mode == "gate-limits":
        differences, attributed = gate_limit_errors(cases, *outputs, ledger)
        print(f"Reviewed grammar changes ({LEDGER.name}) on gate-limits inputs: "
              f"{attributed} differences from the pre-gate base checked against the gates-open parser")
        alone = sum(1 for a, _, c in zip(*outputs) if a != c
                    and c.split("\t")[1] == "Some(RecursionLimit)" and a.split("\t")[1] != "Some(RecursionLimit)")
        print(f"INV-11 on gate-limits inputs: {len(cases)} cases compared with the gates-open parser; "
              f"{alone} where only the gates-open parser stops at the recursion limit (R-5)")
        outputs = outputs[:2]
    else:
        differences = [(case, a, b) for case, a, b in zip(cases, *outputs) if a != b]
    if args.mode == "legacy":
        results = {case: (a, b) for case, a, b in zip(cases, *outputs)}
        if args.record_ledger:
            if not re.fullmatch(r"#\d+(,#\d+)*", args.record_ledger):
                ap.error("--record-ledger takes an issue such as #75 or #75,#77")
            new = [(case, a) for case, a, b in differences if case not in ledger]
            added = record_entries(differences, ledger, args.record_ledger, oracle_rejects(new))
            write_ledger(ledger)
            print(f"Recorded {added} entries for {args.record_ledger} in {LEDGER.name}")
        listed, errors = check_ledger(results, ledger)
        wrong = oracle_rejects(listed)
        errors += [f"current parser disagrees with the PEG interpreter: {case!r}"
                   for case, _ in listed if case[1] in wrong]
        for error in errors[:30]:
            print(error)
        print(f"Reviewed grammar changes since the legacy parser ({LEDGER.name}): "
              f"{len(listed) - len(wrong)} confirmed, {len(errors)} errors")
        listed_ok = {case for case, _ in listed if case[1] not in wrong}
        # Unlisted differences are shown below; the other errors were printed above.
        differences = [d for d in differences if d[0] not in listed_ok]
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
        limit_codes = {"None": 0, "Some(InputTooLong)": 1, "Some(RecursionLimit)": 2}
        records = []
        for (rule, value), output in zip(cases, outputs[1]):
            plain, plain_limit, ast, ast_limit, truncated, events = output.split("\t")
            records.append({"rule": rule, "hex": value.hex(),
                            "plain": [int(plain), limit_codes[plain_limit]],
                            "ast": [int(ast), limit_codes[ast_limit]],
                            "truncated": int(truncated == "true"),
                            "events": json.loads(events)})
        args.snapshot.write_text(json.dumps(records), encoding="utf-8")
    failures = len(differences)
    if args.mode == "legacy":
        # An unlisted difference counts in both: it is shown and is a ledger error.
        print(f"{args.mode}: {len(cases)} cases; {len(differences)} differences; "
              f"{len(errors)} ledger errors (unlisted differences included)")
        failures += len(errors)
    else:
        print(f"{args.mode}: {len(cases)} cases; {len(differences)} differences")
    return 0 if args.report_only or not failures else 1

if __name__ == "__main__":
    raise SystemExit(main())
