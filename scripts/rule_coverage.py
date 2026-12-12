#!/usr/bin/env python3
"""Rule and branch coverage ledger for grammar/lojban.peg (#42).

Evaluates the existing audit corpora with the independent interpreter in
`peg_oracle.py` (no Rust code involved) and records, for every PEG rule, how
often an evaluation was attempted, succeeded and failed, and for every branch
point which outcomes were observed:

- ordered choice: each alternative that succeeded (and "none" if all failed),
- `?` `*` `+`: taken (at least one match) or skipped (zero matches),
- `&` `!`: predicate satisfied or not.

Counts are memo misses of one interpreter per (case, start rule), so they are
deterministic. The corpora are the `lojban_text` corpus of
`audit_text_peg.py` and the seven-start-rule corpus of
`audit_arbitrary_peg.py`, with the default seeds used in CI. Coverage means
"observed on this corpus", not proof of correctness; the Rust parser is
checked against the same interpreter on these corpora by those two audits.

Every rule that is unreached, never succeeds, or never fails although its
body can fail (rules that structurally cannot fail, such as `X?`, are exempt)
must have a reason in grammar/rule_coverage_notes.json; unknown or stale notes fail.

  python3 scripts/rule_coverage.py            # rewrite grammar/rule_coverage.json
  python3 scripts/rule_coverage.py --check    # CI: ledger up to date, notes complete
  python3 scripts/rule_coverage.py --self-test
"""
import argparse
import collections
import json
import pathlib
import sys

import audit_arbitrary_peg
import audit_text_peg
from audit_text_peg import AstSpec
from peg_oracle import FAIL, Grammar, Parser, Unsupported, refs

ROOT = pathlib.Path(__file__).resolve().parents[1]
LEDGER = ROOT / "grammar/rule_coverage.json"
NOTES = ROOT / "grammar/rule_coverage_notes.json"
TEXT_CASES, TEXT_SEED = 6000, 20261208
ARBITRARY_CASES, ARBITRARY_SEED = 3000, 20261209
START_RULES = tuple(rule for _, rule in audit_arbitrary_peg.RULES)
BRANCH_KINDS = ("choice", "?", "*", "+", "&", "!")
# Rule outcome gaps that need a note, by category.
GAPS = ("unreached", "never_succeeds", "never_fails")


def branch_points(grammar):
    """{id(node): (rule, index, kind, alternatives)} in pre-order per rule."""
    points = {}

    def walk(rule, node, counter):
        kind, data = node
        if kind in BRANCH_KINDS:
            alternatives = len(data) if kind == "choice" else 0
            points[id(node)] = (rule, counter[0], kind, alternatives)
            counter[0] += 1
        if kind in ("seq", "choice"):
            for child in data:
                walk(rule, child, counter)
        elif kind in ("?", "*", "+", "&", "!"):
            walk(rule, data, counter)

    for rule, node in grammar.rules.items():
        walk(rule, node, [0])
    return points


def infallible(grammar):
    """Rules whose body can never fail (least fixed point; predicates may fail)."""
    known = set()

    def never_fails(node):
        kind, data = node
        if kind in ("?", "*"):
            return True
        if kind == "+":
            return never_fails(data)
        if kind == "seq":
            return all(never_fails(child) for child in data)
        if kind == "choice":
            return any(never_fails(child) for child in data)
        if kind == "ref":
            return data in known
        return False  # class, any, & and !

    changed = True
    while changed:
        changed = False
        for name, node in grammar.rules.items():
            if name not in known and never_fails(node):
                known.add(name)
                changed = True
    return known


def reachable(grammar, starts):
    seen, todo = set(), list(starts)
    while todo:
        rule = todo.pop()
        if rule not in seen:
            seen.add(rule)
            todo.extend(refs(grammar.rules[rule]))
    return seen


class CoverageParser(Parser):
    """Stateful oracle that counts rule outcomes and branch outcomes."""

    def __init__(self, grammar, value, points, rules, branches):
        super().__init__(grammar, value, stateful=True)
        self.points, self.rules, self.branches = points, rules, branches

    def rule_state(self, name, pos, stack):
        hit = (name, pos, stack) in self.memo
        result = super().rule_state(name, pos, stack)
        if not hit:
            self.rules[name]["success" if result[0] != FAIL else "failure"] += 1
        return result

    def eval(self, node, pos, stack):
        kind, data = node
        if kind not in BRANCH_KINDS:
            return super().eval(node, pos, stack)
        counts = self.branches[id(node)]
        if kind == "choice":
            for i, child in enumerate(data):
                end, state = self.eval(child, pos, stack)
                if end != FAIL:
                    counts[str(i)] += 1
                    return end, state
            counts["none"] += 1
            return FAIL, stack
        if kind in ("&", "!"):
            matched = self.eval(data, pos, stack)[0] != FAIL
            counts["matched" if matched else "unmatched"] += 1
            return (pos if matched == (kind == "&") else FAIL), stack
        end, state = super().eval(node, pos, stack)
        if kind == "+":
            counts["skipped" if end == FAIL else "taken"] += 1
        else:
            counts["skipped" if end == pos else "taken"] += 1
        return end, state


def outcomes(kind, alternatives):
    if kind == "choice":
        return [str(i) for i in range(alternatives)] + ["none"]
    if kind in ("&", "!"):
        return ["matched", "unmatched"]
    return ["taken", "skipped"]


def measure(grammar, workload):
    points = branch_points(grammar)
    rules = {name: collections.Counter() for name in grammar.rules}
    branches = {key: collections.Counter() for key in points}
    unsupported = []
    for rule, case in workload:
        try:
            CoverageParser(grammar, case, points, rules, branches).rule_state(rule, 0, ())
        except Unsupported as error:
            unsupported.append((rule, case, str(error)))
    return points, rules, branches, unsupported


def workload(grammar):
    text = audit_text_peg.corpus(grammar, TEXT_CASES, TEXT_SEED)
    arbitrary = audit_arbitrary_peg.corpus(ARBITRARY_CASES, ARBITRARY_SEED)
    return ([("lojban_text", case) for case in text] +
            [(rule, case) for case in arbitrary for rule in START_RULES])


def ledger(grammar, source, work):
    points, rules, branches, unsupported = measure(grammar, work)
    if unsupported:
        raise RuntimeError(f"interpreter raised Unsupported: {unsupported[:3]}")
    ast = AstSpec(grammar, source).rules
    live = reachable(grammar, START_RULES)
    total_rules = infallible(grammar)
    per_rule = {}
    for name in grammar.rules:
        counts = rules[name]
        # A rule that structurally cannot fail is not a gap for never failing.
        gaps = [gap for gap, missing in (
            ("unreached", not counts["success"] and not counts["failure"]),
            ("never_succeeds", counts["failure"] and not counts["success"]),
            ("never_fails", counts["success"] and not counts["failure"]
             and name not in total_rules)) if missing]
        per_rule[name] = {"ast": name in ast, "statically_reachable": name in live,
                          "infallible": name in total_rules,
                          "success": counts["success"], "failure": counts["failure"],
                          "gaps": gaps, "branches": []}
    observed = total = 0
    for key, (rule, index, kind, alternatives) in sorted(
            points.items(), key=lambda item: (item[1][0], item[1][1])):
        names = outcomes(kind, alternatives)
        seen = [o for o in names if branches[key][o]]
        missing = [o for o in names if not branches[key][o]]
        observed += len(seen)
        total += len(names)
        entry = per_rule[rule]
        entry["branch_outcomes"] = [entry.get("branch_outcomes", [0, 0])[0] + len(seen),
                                    entry.get("branch_outcomes", [0, 0])[1] + len(names)]
        if missing:  # only unobserved outcomes are listed, by pre-order index
            entry["branches"].append({"index": index, "kind": kind, "missing": missing})
    summary = {
        "corpus": {"lojban_text": [TEXT_CASES, TEXT_SEED],
                   "seven_start_rules": [ARBITRARY_CASES, ARBITRARY_SEED],
                   "evaluations": len(work)},
        "rules": len(per_rule),
        "ast_rules": sum(r["ast"] for r in per_rule.values()),
        "statically_unreachable": sorted(n for n, r in per_rule.items()
                                         if not r["statically_reachable"]),
        "infallible_rules": len(total_rules),
        "rules_without_gaps": sum(not r["gaps"] for r in per_rule.values()),
        "ast_rules_with_success": sum(r["ast"] and r["success"] > 0
                                      for r in per_rule.values()),
        "gaps": {gap: sum(gap in r["gaps"] for r in per_rule.values()) for gap in GAPS},
        "branch_outcomes": {"observed": observed, "total": total},
    }
    return {"summary": summary, "rules": per_rule}


def check_notes(result, notes):
    """Return problems: gaps without a note, and notes that match no gap."""
    problems = []
    needed = {(name, gap) for name, rule in result["rules"].items() for gap in rule["gaps"]}
    given = {(name, gap) for name, entry in notes.items() for gap in entry["gaps"]}
    for name, gap in sorted(needed - given):
        problems.append(f"missing note: {name} {gap}")
    for name, gap in sorted(given - needed):
        problems.append(f"stale note: {name} {gap}")
    for name, entry in notes.items():
        if not entry.get("reason", "").strip():
            problems.append(f"empty reason: {name}")
    return problems


def render(result):
    return json.dumps(result, indent=1, sort_keys=True, ensure_ascii=False) + "\n"


def main():
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--check", action="store_true")
    ap.add_argument("--self-test", action="store_true",
                    help="negative controls: a mutated grammar or a removed note must fail")
    args = ap.parse_args()
    sys.setrecursionlimit(100000)
    source = (ROOT / "grammar/lojban.peg").read_text(encoding="utf-8")
    grammar = Grammar(source)
    work = workload(grammar)
    result = ledger(grammar, source, work)
    notes = json.loads(NOTES.read_text(encoding="utf-8")) if NOTES.exists() else {}
    if args.self_test:
        failed = False
        # A rule that can never match must surface as a new gap without a note.
        mutated = Grammar(source)
        mutated.rules["CU_clause"] = ("class", frozenset())
        problems = check_notes(ledger(mutated, source, work[: len(work) // 4]), notes)
        if not any(p.startswith("missing note: CU_clause") for p in problems):
            print("negative control failed: CU_clause mutation not detected")
            failed = True
        if notes:
            dropped = dict(notes)
            dropped.pop(next(iter(dropped)))
            if not check_notes(result, dropped):
                print("negative control failed: removed note not detected")
                failed = True
        if render(result) == render(ledger(grammar, source, work[: len(work) // 2])):
            print("negative control failed: halving the corpus changed nothing")
            failed = True
        if failed:
            return 1
        print("negative controls detected the mutated grammar, removed note and reduced corpus")
        return 0
    s = result["summary"]
    print(f"{s['rules']} rules ({s['ast_rules']} AST); without gaps "
          f"{s['rules_without_gaps']}; gaps {s['gaps']}; "
          f"branch outcomes {s['branch_outcomes']['observed']}/{s['branch_outcomes']['total']}; "
          f"statically unreachable {len(s['statically_unreachable'])}")
    problems = check_notes(result, notes)
    if args.check:
        current = LEDGER.read_text(encoding="utf-8") if LEDGER.exists() else ""
        if current != render(result):
            problems.append(f"{LEDGER.relative_to(ROOT)} is out of date; "
                            "run python3 scripts/rule_coverage.py")
    else:
        LEDGER.write_text(render(result), encoding="utf-8")
    for problem in problems:
        print(problem)
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
