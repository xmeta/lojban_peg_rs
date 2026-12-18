"""Conservative eligibility check for a future recursive PEG AOT backend.

This checks a stateless dependency closure for recursion without guaranteed
byte progress and repetitions that may succeed empty. It does not enable
recursive Rust generation or prove a practical stack bound.
"""
import argparse
import json
from pathlib import Path

from generate_first import fixed_point, transfer, reachable_rules
from peg_oracle import Grammar

ROOT = Path(__file__).resolve().parents[1]
PHONOLOGY_ROOTS = ("nucleus", "glide", "falling_diphthong", "diphthong", "vowel", "y", "h")


def zero_position_refs(node, values):
    """Overapproximate rule calls that can start at the expression's position."""
    kind, data = node
    if kind == "ref":
        return {data}
    if kind in ("class", "any"):
        return set()
    if kind == "seq":
        result = set()
        for child in data:
            result.update(zero_position_refs(child, values))
            if not transfer(child, values, lambda _: 0)[1]:
                break
        return result
    if kind == "choice":
        return set().union(*(zero_position_refs(child, values) for child in data))
    if kind in ("!", "&", "?", "*", "+"):
        return zero_position_refs(data, values)
    raise ValueError(f"unsupported PEG node: {kind}")


def repetition_errors(node, values):
    kind, data = node
    if kind in ("*", "+"):
        if transfer(data, values, lambda _: 0)[1]:
            yield "potentially nullable repetition"
        yield from repetition_errors(data, values)
    elif kind in ("!", "&", "?"):
        yield from repetition_errors(data, values)
    elif kind in ("seq", "choice"):
        for child in data:
            yield from repetition_errors(child, values)
    elif kind not in ("ref", "class", "any"):
        raise ValueError(f"unsupported PEG node: {kind}")


def find_cycle(graph):
    """Return a deterministic cycle witness, or None."""
    active, done, path = set(), set(), []

    def visit(name):
        if name in active:
            return path[path.index(name):] + [name]
        if name in done:
            return None
        active.add(name)
        path.append(name)
        for target in sorted(graph[name]):
            cycle = visit(target)
            if cycle is not None:
                return cycle
        path.pop()
        active.remove(name)
        done.add(name)
        return None

    for name in sorted(graph):
        cycle = visit(name)
        if cycle is not None:
            return cycle
    return None


def analyze(grammar, roots, scoped_state=False):
    """With scoped_state the ZOI annotations are allowed; the caller must check
    that they are used only in the lexically scoped PUSH ... POP-EQ form."""
    roots = tuple(roots)
    if not roots or len(set(roots)) != len(roots):
        raise ValueError("roots must be nonempty and unique")
    if not set(roots) <= grammar.rules.keys():
        raise ValueError("unknown root")
    closure = reachable_rules(grammar, roots)
    annotated = sorted(closure & grammar.annotations.keys())
    if annotated and not scoped_state:
        raise ValueError(f"stateful annotation: {', '.join(annotated)}")

    # The existing fixed point treats predicates as possibly empty and
    # ordered choices as unions. Only the nullable component is needed.
    values = fixed_point(grammar, lambda _: 0)
    for name in sorted(closure):
        error = next(repetition_errors(grammar.rules[name], values), None)
        if error:
            raise ValueError(f"{name}: {error}")

    graph = {name: zero_position_refs(grammar.rules[name], values)
             for name in sorted(closure)}
    cycle = find_cycle(graph)
    if cycle is not None:
        raise ValueError("possible zero-progress recursion: " + " -> ".join(cycle))
    return {
        "roots": list(roots),
        "rules": sorted(closure),
        "may_nullable": sorted(name for name in closure if values[name][1]),
        "zero_position_calls": {name: sorted(targets) for name, targets in graph.items()},
    }


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--grammar", type=Path, default=ROOT / "grammar/lojban.peg")
    ap.add_argument("--root", action="append")
    ap.add_argument("--report", type=Path)
    args = ap.parse_args()
    grammar = Grammar(args.grammar.read_text(encoding="utf-8"))
    report = analyze(grammar, args.root or PHONOLOGY_ROOTS)
    if args.report:
        args.report.write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")
    print(f"Recursive AOT eligibility: {len(report['rules'])} rules; no zero-progress cycle")


if __name__ == "__main__":
    main()
