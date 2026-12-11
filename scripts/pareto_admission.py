#!/usr/bin/env python3
"""Conservative, fail-closed Pareto admission on a validated evidence manifest.

All costs are minimized. Intervals are simultaneous bounds on comparable
measurements, NOT ordinary uncorrected per-case confidence intervals.
This program checks the decision logic, not the authenticity of measurements.
"""
import argparse
import json
import math
import re
from pathlib import Path

MEMORY = ("native_parser_bytes", "native_peak_rss_bytes", "native_peak_stack_bytes",
          "wasm_linear_bytes", "wasm_peak_stack_bytes")
COMPUTE = ("native_parse_instructions", "native_ast_instructions",
           "wasm_parse_instructions", "wasm_ast_instructions",
           "native_parse_time", "native_ast_time", "wasm_parse_time", "wasm_ast_time")
METRICS = MEMORY + COMPUTE
GUARDS = ("native_parse_worst_ratio", "native_ast_worst_ratio",
          "wasm_parse_worst_ratio", "wasm_ast_worst_ratio")
LAYOUTS = ("default", "soa", "packed")
POLICY = "memo-pareto-v1"
GUARD_MAX = 1.05


def interval(value):
    if not isinstance(value, list) or len(value) != 3:
        raise ValueError("expected [lower, point, upper]")
    if any(type(x) not in (int, float) or not math.isfinite(x) or x <= 0 for x in value):
        raise ValueError("costs must be positive and finite")
    lo, point, hi = value
    if not lo <= point <= hi:
        raise ValueError("invalid bounds")
    return tuple(value)


def dominates(a, b, point=False):
    if point:
        return all(a[k][1] <= b[k][1] for k in METRICS) and any(
            a[k][1] < b[k][1] for k in METRICS)
    return all(a[k][2] <= b[k][0] for k in METRICS) and any(
        a[k][2] < b[k][0] for k in METRICS)


def excludes_domination(a, b):
    """Prove that b cannot dominate a, even at interval extremes."""
    return any(a[k][2] < b[k][0] for k in METRICS) or all(
        a[k][0] == a[k][2] == b[k][0] == b[k][2] for k in METRICS)


def evaluate(doc):
    if doc.get("policy") != POLICY:
        raise ValueError("wrong policy")
    for key, pattern in (("revision", r"[0-9a-f]{40}"),
                         ("corpus_sha256", r"[0-9a-f]{64}"),
                         ("environment_sha256", r"[0-9a-f]{64}")):
        if not isinstance(doc.get(key), str) or not re.fullmatch(pattern, doc[key]):
            raise ValueError("missing or invalid " + key)
    if doc.get("baseline") != "default":
        raise ValueError("baseline must be default")
    candidates = doc.get("candidates")
    if not isinstance(candidates, dict) or set(candidates) != set(LAYOUTS):
        raise ValueError("all three registered layouts must be supplied")
    complete, reasons, excluded = {}, {}, []
    for name in LAYOUTS:
        c = candidates[name]
        hard = c.get("hard_constraints")
        if hard is False:
            excluded.append(name)
            continue
        why = []
        if hard is not True:
            why.append("hard constraints unverified")
        if c.get("simultaneous_bounds_verified") is not True:
            why.append("simultaneous bounds unverified")
        vals = c.get("metrics", {})
        guards = c.get("guards", {})
        if set(vals) - set(METRICS) or set(guards) - set(GUARDS):
            raise ValueError("unknown metric or guard")
        for key in METRICS:
            if vals.get(key) is None:
                why.append("missing " + key)
        for key in GUARDS:
            if guards.get(key) is None:
                why.append("missing " + key)
        parsed = {k: interval(v) for k, v in vals.items() if v is not None}
        checked_guards = {k: interval(v) for k, v in guards.items() if v is not None}
        if (hard is True and c.get("simultaneous_bounds_verified") is True
                and any(v[0] > GUARD_MAX for v in checked_guards.values())):
            excluded.append(name)
            reasons[name] = ["confirmed per-workload regression"]
            continue
        if any(v[2] > GUARD_MAX for v in checked_guards.values()):
            why.append("per-workload regression not ruled out")
        if why:
            reasons[name] = why
        else:
            complete[name] = parsed
    point_frontier = [a for a in complete if not any(
        dominates(complete[b], complete[a], point=True) for b in complete if a != b)]
    dominated = {a: [b for b in complete if a != b and dominates(complete[b], complete[a])]
                 for a in complete}
    proven_frontier = [a for a in complete if all(
        excludes_domination(complete[a], complete[b]) for b in complete if a != b)]
    unknown = [a for a in LAYOUTS if a not in complete and a not in excluded]
    out = {"policy": POLICY, "point_frontier_complete_subset": point_frontier,
           "confirmed_dominated": {a: b for a, b in dominated.items() if b},
           "confirmed_frontier": proven_frontier if not unknown else [],
           "excluded": excluded, "unresolved": reasons,
           "selected_default": None, "status": "hold"}
    if unknown or "default" not in complete:
        return out
    base = complete["default"]
    jointly_improving = [
        a for a in proven_frontier if a != "default"
        and dominates(complete[a], base)
        and any(complete[a][k][2] < base[k][0] for k in MEMORY)
        and any(complete[a][k][2] < base[k][0] for k in COMPUTE)]
    if not jointly_improving:
        if "default" in proven_frontier:
            out["status"] = "retain_verified_default"
            out["selected_default"] = "default"
        return out

    def score(name):
        # Minimize the worse of the two group maxima; then the other.
        costs = complete[name]
        groups = [max(costs[k][2] / base[k][0] for k in group)
                  for group in (MEMORY, COMPUTE)]
        return tuple(sorted(groups, reverse=True))

    ranked = sorted((score(a), a) for a in jointly_improving)
    if len(ranked) > 1 and ranked[0][0] == ranked[1][0]:
        out["status"] = "hold_tied_default"
        return out
    out["status"] = "eligible_for_independent_review"
    out["selected_default"] = ranked[0][1]
    return out


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("manifest", type=Path)
    parser.add_argument("--historical", action="store_true",
                        help="Replay the retired three-layout decision protocol only")
    args = parser.parse_args()
    if not args.historical:
        parser.error("three-layout protocol is historical only; use --historical for replay, "
                     "or current_memo_admission.py for the seven-layout status")
    result = evaluate(json.loads(args.manifest.read_text()))
    print(json.dumps({"scope":"historical-three-layout-only",
                      "current_admission":False,"historical_result":result}, indent=2))


if __name__ == "__main__":
    main()
