#!/usr/bin/env python3
"""Rule and branch coverage ledger for grammar/lojban.peg (#42).

Evaluates the existing audit corpora with the independent interpreter in
`peg_oracle.py` (no Rust code involved) and records, for every PEG rule, how
often an evaluation was attempted, succeeded and failed, and for every branch
point which outcomes were observed:

- ordered choice: each alternative that succeeded (and "none" if all failed),
- `?`: taken (the child matched, possibly consuming nothing) or skipped
  (the child failed),
- `*` `+`: taken (at least one match) or skipped (zero matches),
- `&` `!`: satisfied (the predicate itself succeeded) or unsatisfied.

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
import random
import sys

import audit_arbitrary_peg
import audit_text_peg
from audit_text_peg import AstSpec
from peg_oracle import FAIL, Grammar, Parser, Unsupported, lexical_words, refs

ROOT = pathlib.Path(__file__).resolve().parents[1]
CASES = ROOT / "tests/corpus/rule_coverage_cases.tsv"
LEDGER = ROOT / "grammar/rule_coverage.json"
NOTES = ROOT / "grammar/rule_coverage_notes.json"
TEXT_CASES, TEXT_SEED = 6000, 20261208
ARBITRARY_CASES, ARBITRARY_SEED = 3000, 20261209
START_RULES = tuple(rule for _, rule in audit_arbitrary_peg.RULES)
BRANCH_KINDS = ("choice", "?", "*", "+", "&", "!")
# Rule outcome gaps that need a note, by category.
GAPS = ("unreached", "never_succeeds", "never_fails")


def branch_points(grammar):
    """{id(node): (rule, index, kind, alternatives, node)} in pre-order per rule."""
    points = {}

    def walk(rule, node, counter):
        kind, data = node
        if kind in BRANCH_KINDS:
            alternatives = len(data) if kind == "choice" else 0
            points[id(node)] = (rule, counter[0], kind, alternatives, node)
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
    """Rules whose body can never fail (least fixed point; predicates may fail).

    A POP-EQ rule fails when its span differs from the stack top even if its
    body cannot fail, so annotated rules of that kind are never infallible.
    """
    known = set()
    changed = True
    while changed:
        changed = False
        for name, node in grammar.rules.items():
            if grammar.annotations.get(name) == "POP-EQ":
                continue
            if name not in known and never_fails_node(node, known):
                known.add(name)
                changed = True
    return known


def never_fails_node(node, total_rules):
    """True when `node` cannot fail, given the infallible rules `total_rules`."""
    kind, data = node
    if kind in ("?", "*"):
        return True
    if kind == "+":
        return never_fails_node(data, total_rules)
    if kind == "seq":
        return all(never_fails_node(child, total_rules) for child in data)
    if kind == "choice":
        return any(never_fails_node(child, total_rules) for child in data)
    if kind == "ref":
        return data in total_rules
    return False


def impossible_outcomes(node, total_rules):
    """Branch outcomes that no input can produce, from the structure alone.

    Sound but incomplete: an outcome is listed only when the child (or an
    earlier alternative) can never fail. Context that rules an outcome out,
    such as a preceding predicate, is not used.
    """
    kind, data = node
    if kind == "choice":
        first_total = next((i for i, child in enumerate(data)
                            if never_fails_node(child, total_rules)), None)
        if first_total is None:
            return set()
        return {str(i) for i in range(first_total + 1, len(data))} | {"none"}
    if not never_fails_node(data, total_rules):
        return set()
    # `*` is counted "skipped" when it matches zero times. Its child failing
    # immediately is the only way to stop, so no outcome of `*` is excluded
    # (a child that succeeds without consuming makes the oracle raise).
    return {"&": {"unsatisfied"}, "!": {"satisfied"}, "?": {"skipped"},
            "+": {"skipped"}}.get(kind, set())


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
            satisfied = matched == (kind == "&")
            counts["satisfied" if satisfied else "unsatisfied"] += 1
            return (pos if satisfied else FAIL), stack
        if kind == "?":
            # Classify by the child's own result: a child that succeeds
            # without consuming input is still taken.
            end, state = self.eval(data, pos, stack)
            counts["skipped" if end == FAIL else "taken"] += 1
            return (pos, stack) if end == FAIL else (end, state)
        end, state = super().eval(node, pos, stack)
        if kind == "+":
            counts["skipped" if end == FAIL else "taken"] += 1
        else:  # "*": non-progressing repetition raises, so end == pos means zero matches
            counts["skipped" if end == pos else "taken"] += 1
        return end, state


def outcomes(kind, alternatives):
    if kind == "choice":
        return [str(i) for i in range(alternatives)] + ["none"]
    if kind in ("&", "!"):
        return ["satisfied", "unsatisfied"]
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
    observed = excluded = total = 0
    contradictions = []
    for key, (rule, index, kind, alternatives, node) in sorted(
            points.items(), key=lambda item: (item[1][0], item[1][1])):
        names = outcomes(kind, alternatives)
        never = impossible_outcomes(node, total_rules)
        seen = [o for o in names if branches[key][o]]
        contradictions += [f"{rule}#{index}:{o}" for o in seen if o in never]
        impossible = [o for o in names if not branches[key][o] and o in never]
        missing = [o for o in names if not branches[key][o] and o not in never]
        observed += len(seen)
        excluded += len(impossible)
        total += len(names)
        entry = per_rule[rule]
        entry["branch_outcomes"] = [entry.get("branch_outcomes", [0, 0])[0] + len(seen),
                                    entry.get("branch_outcomes", [0, 0])[1] + len(names)]
        if missing or impossible:  # only unobserved outcomes are listed, by pre-order index
            branch = {"index": index, "kind": kind, "missing": missing}
            if impossible:
                branch["impossible"] = impossible
            entry["branches"].append(branch)
    if contradictions:
        raise RuntimeError(f"outcomes classified impossible were observed: {contradictions[:5]}")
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
        "branch_outcomes": {"observed": observed, "structurally_impossible": excluded,
                            "unobserved": total - observed - excluded, "total": total},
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


BRANCH_NOTES = ROOT / "grammar/rule_coverage_branch_notes.json"


def check_branch_notes(result, branch_notes):
    """Every unobserved branch outcome has exactly one note; no stale notes.

    A note names a rule, outcomes as "INDEX:OUTCOME" (pre-order index of the
    branch point, as in the ledger), a category from "categories" and an
    optional reason; "context_impossible" needs a reason (the argument).
    """
    problems = []
    categories = branch_notes.get("categories", {})
    missing = {(name, f"{b['index']}:{o}") for name, rule in result["rules"].items()
               for b in rule["branches"] for o in b.get("missing", ())}
    seen = set()
    for note in branch_notes.get("notes", []):
        rule = note.get("rule", "")
        if note.get("category") not in categories:
            problems.append(f"unknown branch note category: {rule} {note.get('category')}")
        if note.get("category") == "context_impossible" and not note.get("reason", "").strip():
            problems.append(f"context_impossible note without a reason: {rule}")
        for outcome in note.get("outcomes", []):
            key = (rule, outcome)
            if key in seen:
                problems.append(f"duplicate branch note: {rule} {outcome}")
            seen.add(key)
            if key not in missing:
                problems.append(f"stale branch note: {rule} {outcome}")
    for rule, outcome in sorted(missing - seen):
        problems.append(f"missing branch note: {rule} {outcome}")
    return problems


def render(result):
    return json.dumps(result, indent=1, sort_keys=True, ensure_ascii=False) + "\n"


# --find-cases: candidate inputs from a random top-down expansion of the
# grammar down to words, plus SA erasures between words of one selma'o.
# Erasure and quotation rules are not expanded (they would dominate the
# output); predicates are ignored, so most candidates are rejected texts,
# which is fine: they only need to reach a branch outcome.
NOT_EXPANDED = {"si_clause", "su_clause", "sa_clause", "zei_clause", "bu_clause",
                "ZEI_clause", "BU_clause", "SI_clause", "SU_clause", "erasable_clause",
                "spaces", "EOF", "post_clause", "pre_clause", "indicators", "free",
                "faho_clause"}
SA_KINDS = ("BRIVLA", "CMEVLA", "LE", "LA", "KOhA", "I", "NIhO", "NU", "NOI", "GOI", "FA",
            "PU", "BAI", "A", "JA", "GIhA", "JOI", "GA", "KE", "TO", "SEI", "LU", "ZO",
            "ZOI", "LOhU", "COI", "PA", "LI", "PEhO", "VEI", "NUhI", "FIhO", "TUhE")


def candidates(grammar, rng):
    words = collections.defaultdict(list)
    for word, name in lexical_words(grammar):
        words[name].append(word.decode())
    words["BRIVLA"] = list(audit_text_peg.BRIVLA)
    words["CMEVLA"] = list(audit_text_peg.CMEVLA)

    def expand(node, depth, out):
        kind, data = node
        if kind == "ref":
            word_rule = data[:-7] if data.endswith("_clause") else data
            if word_rule in words:
                out.append(rng.choice(words[word_rule]))
            elif data not in NOT_EXPANDED and depth <= 14:
                expand(grammar.rules[data], depth + 1, out)
        elif kind == "seq":
            for child in data:
                expand(child, depth, out)
        elif kind == "choice":
            expand(rng.choice(data), depth, out)
        elif kind == "?" and rng.random() < 0.5:
            expand(data, depth, out)
        elif kind in ("*", "+"):
            for _ in range(rng.choice((0, 1, 1, 2) if kind == "*" else (1, 1, 2))):
                expand(data, depth, out)

    def sentence():
        out = []
        expand(("ref", "text"), 0, out)
        return " ".join(out)

    while True:
        if rng.random() < 0.25:
            kind = rng.choice(SA_KINDS)
            middle = " ".join(rng.choice(words[rng.choice(SA_KINDS)])
                              for _ in range(rng.randint(0, 2)))
            text = (f"{sentence()} {rng.choice(words[kind])} {middle} sa "
                    f"{rng.choice(words[kind])} {sentence()}")
        else:
            text = sentence()
        text = " ".join(text.split())
        if rng.random() < 0.1:
            text = text.replace(" ", rng.choice(("", ", ", "  ")), 1)
        if len(text) <= 400:
            yield text


# --find-cases ... --mutate: edit one or two words of a fixed case instead
# of expanding the grammar. A word becomes another word of its selma'o, a
# word with a vowel, ' or y appended (CMAVO-shaped non-words, for the
# `&post_word` checks after a selma'o's spelling), is dropped or doubled, or
# with `--mutate free` also followed by a free modifier or nai (INSERTS).
# Known texts keep the deep contexts that random expansion rarely reaches.
WORD_SUFFIXES = ("'a", "'u", "a", "i", "y", "'y")
# Inserted after a word: free modifiers (UI, XI, TO, SEI, vocatives, MAI)
# and nai/ke'e/bo, which many constructions accept after their first word.
INSERTS = ("ui", "nai", "ui nai", "xi pa", "to mi toi", "sei mi cusku se'u", "doi djan.",
           "coi", "pa mai", "pe'i", "ke'e", "bo", "soi mi", "xi by", "to'i mi toi")


def mutations(grammar, rng, inserts=False):
    words, selmao = collections.defaultdict(list), {}
    for word, name in lexical_words(grammar):
        words[name].append(word.decode())
        selmao[word.decode()] = name
    seeds = [text for text, _ in audit_text_peg.FIXED_CASES if text.strip()]
    while True:
        tokens = rng.choice(seeds).split()
        for _ in range(rng.choice((1, 1, 2))):
            i = rng.randrange(len(tokens))
            word, roll = tokens[i], rng.random()
            if roll < 0.5 and word.lower() in selmao:
                tokens[i] = rng.choice(words[selmao[word.lower()]])
            elif roll < 0.8:
                tokens[i] = word + rng.choice(WORD_SUFFIXES)
            elif roll < (0.85 if inserts else 0.9) and len(tokens) > 1:
                del tokens[i]
            elif roll < 0.9 or not inserts:
                tokens.insert(i, word)
            else:
                tokens.insert(i + 1, rng.choice(INSERTS))
        yield " ".join(tokens)


def find_cases(grammar, result, count, seed, mutate=None):
    """Greedy: keep a candidate when it adds an outcome still unobserved.

    Afterwards a case is dropped when every wanted outcome it reaches (not
    only those it reached first) is reached by the other remaining cases.
    """
    points = branch_points(grammar)
    by_name = {(rule, index): key for key, (rule, index, *_) in points.items()}
    wanted = {(by_name[(rule, b["index"])], outcome)
              for rule, entry in result["rules"].items()
              for b in entry["branches"] for outcome in b["missing"]}
    initially_wanted = set(wanted)
    chosen = []
    rng = random.Random(seed)
    generator = (mutations(grammar, rng, inserts=mutate == "free") if mutate
                 else candidates(grammar, rng))
    for _ in range(count):
        text = next(generator)
        rules = collections.defaultdict(collections.Counter)
        branches = collections.defaultdict(collections.Counter)
        parser = CoverageParser(grammar, text.encode(), points, rules, branches)
        try:
            accepted = parser.rule_state("lojban_text", 0, ())[0] != FAIL
        except (Unsupported, RecursionError):
            continue
        reached = {(key, o) for key, c in branches.items() for o in c}
        if reached & wanted:
            wanted -= reached
            chosen.append((text, accepted, reached & initially_wanted))
    return prune(chosen), len(wanted)


def prune(chosen):
    """Drop, in order, each case whose outcomes the other kept cases all reach."""
    kept = list(chosen)
    for case in chosen:
        others = set().union(*(c[2] for c in kept if c is not case))
        if case[2] <= others:
            kept.remove(case)
    return kept


# Small fixed grammar for the counting controls: each branch kind with known
# outcomes on known inputs, so a miscount fails directly (not via the corpus).
FIXTURE = """
start <- opt star plus pos neg pick
opt <- inner?
inner <- [a]?
star <- [b]*
plus <- [c]+
pos <- &[d] [d]
neg <- ![e] [d]?
pick <- [f] / [g] / [h]
"""


def fixture_counts(grammar, cases):
    points, rules, branches, unsupported = measure(grammar, [("start", c) for c in cases])
    assert not unsupported, unsupported
    named = {}
    for key, (rule, index, kind, _, _) in points.items():
        named[(rule, index)] = dict(branches[key])
    return named, rules


def fixture_self_test():
    """Direct assertions on the counters; returns a list of failures."""
    failures = []
    grammar = Grammar(FIXTURE)

    def expect(label, got, want):
        if got != want:
            failures.append(f"{label}: expected {want}, got {got}")

    # Empty input: opt's child `inner` succeeds with zero bytes, so the outer
    # `?` is taken and only the inner `?` is skipped.
    named, _ = fixture_counts(grammar, [b"cdf"])
    expect("outer ? on empty", named[("opt", 0)], {"taken": 1})
    expect("inner ? on empty", named[("inner", 0)], {"skipped": 1})
    expect("* with zero matches", named[("star", 0)], {"skipped": 1})
    expect("+ with one match", named[("plus", 0)], {"taken": 1})
    expect("& satisfied", named[("pos", 0)], {"satisfied": 1})
    expect("! satisfied", named[("neg", 0)], {"satisfied": 1})
    expect("choice first alternative", named[("pick", 0)], {"0": 1})
    named, _ = fixture_counts(grammar, [b"abbcdg"])
    expect("inner ? on a", named[("inner", 0)], {"taken": 1})
    expect("* with matches", named[("star", 0)], {"taken": 1})
    expect("choice second alternative", named[("pick", 0)], {"1": 1})
    # `!` unsatisfied and `&` unsatisfied on otherwise identical inputs.
    named, _ = fixture_counts(Grammar(FIXTURE.replace("neg <- ![e] [d]?", "neg <- ![f] [d]?")),
                              [b"cdf"])
    expect("! unsatisfied", named[("neg", 0)], {"unsatisfied": 1})
    named, _ = fixture_counts(grammar, [b"cef"])
    expect("& unsatisfied", named[("pos", 0)], {"unsatisfied": 1})
    expect("+ with no match", fixture_counts(grammar, [b"df"])[0][("plus", 0)], {"skipped": 1})
    # Single-factor mutation on the same input: making `pick` unmatchable is
    # the only change, and it alone must turn a success into a gap.
    base_rules = fixture_counts(grammar, [b"cdf"])[1]
    mutated = Grammar(FIXTURE)
    mutated.rules["pick"] = ("class", frozenset())
    mutated_rules = fixture_counts(mutated, [b"cdf"])[1]
    expect("baseline pick", dict(base_rules["pick"]), {"success": 1})
    expect("mutated pick", dict(mutated_rules["pick"]), {"failure": 1})
    # Structural exclusions: only outcomes no input can produce are excluded.
    total = Grammar(IMPOSSIBLE_FIXTURE)
    known = infallible(total)
    found = {(rule, index): impossible_outcomes(node, known)
             for rule, index, _, _, node in branch_points(total).values()}
    expect("? of a total child", found[("opt", 0)], {"skipped"})
    expect("+ of a total child", found[("plus", 0)], {"skipped"})
    expect("* of a total child", found[("star", 0)], set())
    expect("& of a total child", found[("pos", 0)], {"unsatisfied"})
    expect("! of a total child", found[("neg", 0)], {"satisfied"})
    expect("choice after a total alternative", found[("pick", 0)], {"2", "none"})
    expect("? of a fallible child", found[("fallible", 0)], set())
    expect("choice without a total alternative", found[("open", 0)], set())
    expect("+ of a fallible child", found[("fplus", 0)], set())
    expect("& of a fallible child", found[("fpos", 0)], set())
    expect("! of a fallible child", found[("fneg", 0)], set())
    expect("? of a ref to a fallible rule", found[("fref", 0)], set())
    expect("? of a rule total by a two-step fixed point", found[("deep", 0)], {"skipped"})
    expect("infallible rules", sorted(known),
           ["deep", "fallible", "fref", "mid", "opt", "pick", "plus", "star", "top", "total"])
    # A POP-EQ rule can fail on a stack mismatch even with a total body.
    stateful = Grammar("s <- pushed popped\npushed <- [a]? #: PUSH\npopped <- [a]? #: POP-EQ\n")
    expect("POP-EQ rule is fallible", sorted(infallible(stateful)), ["pushed"])
    # The pruning keeps a case only for an outcome no other kept case reaches.
    pruned = prune([("a", True, {1, 2}), ("b", True, {2}), ("c", True, {1, 3})])
    expect("pruning", [case[0] for case in pruned], ["b", "c"])
    return failures


# Each branch point applies to `total` (infallible) or a fallible child.
IMPOSSIBLE_FIXTURE = """
start <- opt plus star pos neg pick fallible open fplus fpos fneg fref deep
total <- [a]?
opt <- total?
plus <- total+
star <- total*
pos <- &total [b]
neg <- !total [b]
pick <- [c] / total / [d]
fallible <- [e]?
open <- [f] / [g]
fplus <- [h]+
fpos <- &open [h]
fneg <- !open [h]
fref <- open?
mid <- total [i]*
top <- mid
deep <- top?
"""


def main():
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--check", action="store_true")
    ap.add_argument("--self-test", action="store_true",
                    help="counting controls on a fixture grammar, and a removed note must fail")
    ap.add_argument("--find-cases", nargs=2, type=int, metavar=("COUNT", "SEED"),
                    help="print TSV lines for candidates that reach unobserved outcomes")
    ap.add_argument("--mutate", nargs="?", const="words", choices=("words", "free"),
                    help="with --find-cases: edit words of the fixed cases instead of "
                         "expanding the grammar; 'free' also inserts INSERTS")
    args = ap.parse_args()
    sys.setrecursionlimit(100000)
    source = (ROOT / "grammar/lojban.peg").read_text(encoding="utf-8")
    grammar = Grammar(source)
    work = workload(grammar)
    result = ledger(grammar, source, work)
    notes = json.loads(NOTES.read_text(encoding="utf-8")) if NOTES.exists() else {}
    if args.find_cases:
        kept, left = find_cases(grammar, result, *args.find_cases, mutate=args.mutate)
        points = branch_points(grammar)
        for text, accepted, new in kept:
            reached = " ".join(sorted(f"{points[k][0]}#{points[k][1]}:{o}" for k, o in new))
            print(f"# {reached}\n{int(accepted)}\t{text}")
        print(f"# {len(kept)} cases; {left} outcomes still unobserved", file=sys.stderr)
        return 0
    if args.self_test:
        failures = fixture_self_test()
        for failure in failures:
            print(f"counting control failed: {failure}")
        failed = bool(failures)
        # A gap without a note must be reported (note completeness, not counting).
        if notes:
            dropped = dict(notes)
            dropped.pop(next(iter(dropped)))
            if not check_notes(result, dropped):
                print("negative control failed: removed note not detected")
                failed = True
        branch_notes = json.loads(BRANCH_NOTES.read_text(encoding="utf-8"))
        if branch_notes.get("notes"):
            dropped = dict(branch_notes, notes=branch_notes["notes"][1:])
            if not check_branch_notes(result, dropped):
                print("negative control failed: removed branch note not detected")
                failed = True
            stale = dict(branch_notes, notes=branch_notes["notes"] + [
                {"rule": "text", "outcomes": ["0:none"], "category": "unreached"}])
            if not any(p.startswith("stale") for p in check_branch_notes(result, stale)):
                print("negative control failed: stale branch note not detected")
                failed = True
        if failed:
            return 1
        print("counting controls on the fixture grammar and the removed-note and "
              "branch-note controls passed")
        return 0
    s = result["summary"]
    print(f"{s['rules']} rules ({s['ast_rules']} AST); without gaps "
          f"{s['rules_without_gaps']}; gaps {s['gaps']}; "
          f"branch outcomes {s['branch_outcomes']['observed']}/{s['branch_outcomes']['total']} "
          f"observed, {s['branch_outcomes']['structurally_impossible']} structurally impossible; "
          f"statically unreachable {len(s['statically_unreachable'])}")
    problems = check_notes(result, notes)
    branch_notes = (json.loads(BRANCH_NOTES.read_text(encoding="utf-8"))
                    if BRANCH_NOTES.exists() else {})
    problems += check_branch_notes(result, branch_notes)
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
