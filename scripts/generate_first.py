"""Generate guarded token-FIRST masks; compute byte FIRST and may-nullable.

Both analyses use monotone fixed points over finite bitsets. Ordered choice
is conservatively unioned; predicates may succeed empty and never consume.
Token analysis is *conditional* on the explicit first_contract.json
assumptions, not a proof of the scanner or lexical disjointness.
"""
import argparse
import json
import pathlib
import re
from peg_oracle import Grammar, Expression, lexical_rules, refs
from selmao_abi import check_ids

ROOT = pathlib.Path(__file__).resolve().parents[1]
GRAMMAR = ROOT / "grammar/lojban.peg"
CONTRACT = ROOT / "grammar/first_contract.json"
LAYOUT = ROOT / "grammar/selmao_layout.json"
OUTPUT = ROOT / "src/first_generated.rs"
ALL_BYTES = (1 << 256) - 1

def transfer(node, values, raw):
    kind, data = node
    if kind == "ref":
        return values[data]
    if kind == "class":
        return raw(data), False
    if kind == "any":
        return raw(range(256)), False
    if kind in ("&", "!"):
        return 0, True
    if kind in ("?", "*", "+"):
        first, nullable = transfer(data, values, raw)
        return first, nullable or kind != "+"
    if kind == "choice":
        first, nullable = 0, False
        for child in data:
            f, n = transfer(child, values, raw)
            first |= f
            nullable |= n
        return first, nullable
    if kind == "seq":
        first, nullable = 0, True
        for child in data:
            if not nullable:
                break
            f, n = transfer(child, values, raw)
            first |= f
            nullable &= n
        return first, nullable
    raise ValueError(f"unsupported IR: {kind}")

def fixed_point(grammar, raw, atoms=None):
    atoms = atoms or {}
    if not atoms.keys() <= grammar.rules.keys():
        raise ValueError("unknown atomic rule")
    values = {name: atoms.get(name, (0, False)) for name in grammar.rules}
    # Finite lattice; monotonicity guarantees termination. Never infer
    # non-nullability from a failed bounded search or input sample.
    while True:
        next_values = dict(values)
        for name, node in grammar.rules.items():
            if name in atoms:
                continue
            f, n = transfer(node, values, raw)
            old_f, old_n = values[name]
            if old_f & ~f or (old_n and not n):
                raise AssertionError(f"nonmonotone analysis: {name}")
            next_values[name] = f, n
        if next_values == values:
            return values
        values = next_values

def byte_first(grammar):
    # Stateful ZOI predicates are ignored for this over-approximation:
    # their additional constraints cannot introduce new consumed bytes.
    return fixed_point(grammar, lambda chars: sum(1 << b for b in set(chars)))

def reachable_rules(grammar, roots):
    pending = list(roots)
    seen = set()
    while pending:
        name = pending.pop()
        if name not in seen:
            seen.add(name)
            pending.extend(refs(grammar.rules[name]))
    return seen

def guarded_first(grammar, source, contract, ids):
    if set(ids) != set(lexical_rules(grammar)):
        raise ValueError("classifier ID/PEG lexical rule mismatch")
    if sorted(ids.values()) != list(range(1, len(ids)+1)) or len(ids) > 127:
        raise ValueError("invalid classifier IDs")
    check_ids(ids)
    symbols = dict(ids, OTHER=0)
    all_tokens = (1 << (len(ids)+1)) - 1
    atoms = {name: (1 << sid, False) for name, sid in ids.items()}
    # These are the only manual abstraction boundaries. Changes to their
    # expressions or to the gate vocabulary require explicit review.
    required = {"pre_clause", "BRIVLA", "CMEVLA", "BY_clause", "zei_clause", "bu_clause", "ybu"}
    if set(contract["assumptions"]) != required:
        raise ValueError("review changes to the guarded abstraction")
    for name, spec in contract["assumptions"].items():
        if Expression(spec["expression"]).parse() != grammar.rules[name]:
            raise ValueError(f"guard assumption changed: {name}")
        mask = 0
        for symbol in spec["first"]:
            mask |= 1 << symbols[symbol]
        atoms[name] = (mask, spec["nullable"])
    if set(contract["gate_lexical_rules"]) != {"SA", "SI", "SU", "BAhE", "BU", "ZEI", "ZOhU"}:
        raise ValueError("incomplete gate vocabulary contract")
    for name, expr in contract["gate_lexical_rules"].items():
        if Expression(expr).parse() != grammar.rules[name]:
            raise ValueError(f"review scanner for changed gate rule: {name}")
    # Classifier IDs are atoms too: their lexical definitions and lookaheads
    # can change the token observed by a handwritten gate.
    reachable = reachable_rules(grammar, atoms)
    pinned = contract["dependency_rules"]
    expected = reachable - required - contract["gate_lexical_rules"].keys()
    if expected != pinned.keys():
        raise ValueError(f"guard dependency set changed: {sorted(expected ^ pinned.keys())}")
    for name, expr in pinned.items():
        if Expression(expr).parse() != grammar.rules[name]:
            raise ValueError(f"guard dependency changed: {name}")
    annotations = {name: value for name, value in grammar.annotations.items() if name in reachable}
    if annotations != contract["dependency_annotations"]:
        raise ValueError(f"guard dependency annotations changed: {annotations}")
    # Raw byte terminals in token analysis are unknown, not OTHER.
    # Mapping them to OTHER would be an unsound under-approximation.
    return fixed_point(grammar, lambda _: all_tokens, atoms)

def render(source, contract, ids):
    grammar = Grammar(source)
    values = guarded_first(grammar, source, contract, ids)
    lines = ["// @generated by scripts/generate_first.py; do not edit.",
             "// Valid only past last_guard; see grammar/first_contract.json.", ""]
    names = contract["guarded_rules"]
    if len(names) != len(set(names)):
        raise ValueError("duplicate guarded rules")
    for name in names:
        first, nullable = values[name]
        # A rule which may succeed empty cannot be rejected by its FIRST.
        # Require explicit removal of the runtime gate instead of narrowing.
        if nullable or not first:
            raise ValueError(f"unsafe FIRST gate for {name}: nullable={nullable}, mask={first}")
        lo, hi = first & ((1 << 64)-1), first >> 64
        lines.append(f"pub(crate) const FIRST_{name.upper()}: (u64, u64) = (0x{lo:016X}, 0x{hi:016X});")
    return "\n".join(lines) + "\n"

def check_sites(contract):
    source = (ROOT / "src/grammar.rs").read_text(encoding="utf-8")
    # Every current mask call must be in the matching guarded wrapper.
    sites = []
    fn = None
    lines = source.splitlines()
    for i, line in enumerate(lines):
        match = re.search(r"fn r_(\w+)\(", line)
        if match:
            fn = match.group(1)
        if "mask128_has(" not in line:
            continue
        expected = f"mask128_has(FIRST_{fn.upper()}, sid)"
        if expected not in line or lines[i-2].strip() != "if pos > self.last_guard {" or (
                lines[i-1].strip() != "let sid = self.classify_selmao(s, pos).0;"):
            raise ValueError(f"unreviewed FIRST gate at line {i+1}: {fn}")
        sites.append(fn)
    if sites != contract["guarded_rules"]:
        raise ValueError("FIRST gate sites changed; review contract")

def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--check", action="store_true")
    ap.add_argument("--report", type=pathlib.Path)
    args = ap.parse_args()
    source = GRAMMAR.read_text(encoding="utf-8")
    contract = json.loads(CONTRACT.read_text(encoding="utf-8"))
    ids = json.loads(LAYOUT.read_text(encoding="utf-8"))["ids"]
    check_sites(contract)
    result = render(source, contract, ids)
    if args.check:
        if OUTPUT.read_text(encoding="utf-8") != result:
            raise SystemExit("generated FIRST masks are stale; run python3 scripts/generate_first.py")
    else:
        OUTPUT.write_text(result, encoding="utf-8")
    grammar = Grammar(source)
    bytesets = byte_first(grammar)
    if args.report:
        args.report.write_text(json.dumps({
            "rules": {name: {"first_bytes_hex": f"{mask:064x}", "may_nullable": nullable}
                      for name, (mask, nullable) in bytesets.items()},
            "guarded_rules": contract["guarded_rules"],
            "assumptions": contract["assumptions"],
        }, indent=2)+"\n", encoding="utf-8")
    print(f"FIRST: {len(bytesets)} byte rules, {sum(n for _, n in bytesets.values())} may-nullable, "
          f"{len(contract['guarded_rules'])} guarded token masks")

if __name__ == "__main__":
    main()
