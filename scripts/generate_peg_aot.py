"""Experimental byte PEG -> Rust AOT compiler for stateless rules.

`render` is the acyclic pilot: it refuses recursive dependencies, stateful
annotations and potentially nullable repetitions. `render_recursive` (#40)
also accepts recursion when analyze_peg_recursion proves that every cycle
consumes input. It memoizes every rule in a caller-owned table (one entry per
rule and position), so work is at most RULES * (len + 1) rule evaluations, and
makes resources explicit: nesting depth, work (rule evaluations, as in #45) and
memo capacity are checked, and a limit stops the whole parse with an error
instead of a wrong verdict. Neither generates production AST or ZOI state
(#41); unsupported closures fail at generation time.
"""
import argparse
from pathlib import Path

from analyze_peg_recursion import analyze
from peg_oracle import Grammar, refs

ROOT = Path(__file__).resolve().parents[1]
PILOT_ROOTS = ("pause", "initial_spaces", "consonant", "cluster", "initial_pair")
# Phonology closure (#40 first target) and the word-level entry rules of the CLI.
RECURSIVE_ROOTS = ("nucleus", "glide", "falling_diphthong", "diphthong", "vowel", "y", "h",
                   "gismu", "lujvo", "fuhivla", "cmevla", "cmavo", "any_word")


def dependency_order(grammar, roots):
    """Validate the transitive closure before emitting any code."""
    active, done, order = set(), set(), []

    def visit(name):
        if name in active:
            raise ValueError(f"recursive dependency: {name}")
        if name in done:
            return
        if name not in grammar.rules:
            raise ValueError(f"unknown rule: {name}")
        if name in grammar.annotations:
            raise ValueError(f"stateful annotation: {name}")
        active.add(name)
        for dependency in refs(grammar.rules[name]):
            visit(dependency)
        active.remove(name)
        done.add(name)
        order.append(name)

    for name in roots:
        visit(name)
    return order


def render(grammar, roots=PILOT_ROOTS):
    roots = tuple(roots)
    if not roots or len(set(roots)) != len(roots):
        raise ValueError("roots must be nonempty and unique")
    order = dependency_order(grammar, roots)
    names = {name: f"rule_{i}" for i, name in enumerate(order)}
    nullable = {}
    functions = []

    def may_empty(node):
        kind, data = node
        if kind == "ref":
            return nullable[data]
        if kind in ("class", "any"):
            return False
        if kind == "seq":
            return all(may_empty(child) for child in data)
        if kind == "choice":
            return any(may_empty(child) for child in data)
        if kind in ("!", "&", "?", "*"):
            return True
        if kind == "+":
            return may_empty(data)
        raise ValueError(f"unsupported expression: {kind}")

    def emit(node):
        kind, data = node
        if kind == "ref":
            return names[data]
        if kind == "class":
            if not data:
                raise ValueError("empty byte class")
            pattern = " | ".join(str(byte) for byte in sorted(data))
            body = [f"s.get(pos).filter(|b| matches!(**b, {pattern})).map(|_| pos + 1)"]
        elif kind == "any":
            body = ["s.get(pos).map(|_| pos + 1)"]
        elif kind in ("seq", "choice"):
            children = [emit(child) for child in data]
            if kind == "seq":
                body = [f"let pos = {child}(s, pos)?;" for child in children]
                body.append("Some(pos)")
            else:
                body = []
                for child in children[:-1]:
                    body.extend([f"if let Some(end) = {child}(s, pos) {{",
                                 "    return Some(end);", "}"])
                body.append(f"{children[-1]}(s, pos)")
        elif kind in ("!", "&", "?", "*", "+"):
            child = emit(data)
            if kind in ("!", "&"):
                condition = "is_none" if kind == "!" else "is_some"
                body = [f"{child}(s, pos).{condition}().then_some(pos)"]
            elif kind == "?":
                body = [f"Some({child}(s, pos).unwrap_or(pos))"]
            else:
                if may_empty(data):
                    raise ValueError("potentially nullable repetition")
                start = f"{child}(s, pos)?" if kind == "+" else "pos"
                body = [f"let mut end = {start};",
                        f"while let Some(next) = {child}(s, end) {{",
                        '    assert!(next > end, "non-progressing repetition");',
                        "    end = next;", "}", "Some(end)"]
        else:
            raise ValueError(f"unsupported expression: {kind}")
        name = f"expr_{len(functions)}"
        functions.append("\n".join([f"fn {name}(s: &[u8], pos: usize) -> Option<usize> {{",
                                    *("    " + line for line in body), "}"]))
        return name

    for rule in order:
        node = grammar.rules[rule]
        nullable[rule] = may_empty(node)
        expr = emit(node)
        functions.append(f"fn {names[rule]}(s: &[u8], pos: usize) -> Option<usize> {{\n"
                         f"    {expr}(s, pos)\n}}")
    for i, rule in enumerate(roots):
        functions.append(f"pub fn parse_{i}(s: &[u8], pos: usize) -> Option<usize> {{\n"
                         f"    if pos > s.len() {{ return None; }}\n"
                         f"    {names[rule]}(s, pos)\n}}")
    return "// Generated by generate_peg_aot.py; development-only.\n" + "\n\n".join(functions) + "\n"


RECURSIVE_PRELUDE = """\
/// Why a parse stopped before reaching a verdict.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stop {
    /// Rule nesting reached the depth limit.
    RecursionLimit,
    /// Rule evaluations reached the work budget.
    WorkBudget,
    /// The memo table is shorter than `memo_len(input length)`.
    MemoCapacity,
    /// A repetition matched without consuming input. The generator refuses
    /// possibly nullable repetitions, so this is unreachable; it stops the
    /// parse instead of panicking or looping if that check is ever wrong.
    #[allow(dead_code)] // not constructed when the closure has no repetition
    NoProgress,
}

/// Resource state of a parse. The caller owns the memo table; nothing is allocated.
/// Every `parse_N` call starts from zero depth and work, so a `Ctx` may be reused
/// for other inputs and entries, also after a `Stop`.
pub struct Ctx<'m> {
    depth: u32,
    max_depth: u32,
    work: u64,
    budget: u64,
    peak: u32,
    stride: usize,
    memo: &'m mut [u32],
}

/// Depth limit for memoized-rule nesting. Nesting grows with vowel and `y` runs
/// (about 2 levels per byte), so long runs stop with `RecursionLimit` instead of
/// overflowing the stack. Measured at this limit (VALIDATION.md): about 200 KiB
/// of native stack, and in Wasm the engine's call stack is the binding limit.
pub const DEFAULT_MAX_DEPTH: u32 = 2048;

/// Memo entries needed for an input of `len` bytes: one per rule and position.
/// `None` when the count overflows `usize` (32-bit targets) or an end position
/// would not fit the `u32` entry encoding; parsing such input stops with
/// `MemoCapacity`.
pub const fn memo_len(len: usize) -> Option<usize> {
    if len > u32::MAX as usize - 2 {
        return None;
    }
    match len.checked_add(1) {
        Some(stride) => RULES.checked_mul(stride),
        None => None,
    }
}

impl<'m> Ctx<'m> {
    /// `budget` counts evaluations of memoized rules (memo hits and directly
    /// evaluated bounded rules are free); `u64::MAX` is unlimited.
    /// Not the production `WorkBudget` unit, which also charges scanned bytes.
    pub fn new(max_depth: u32, budget: u64, memo: &'m mut [u32]) -> Self {
        Ctx { depth: 0, max_depth, work: 0, budget, peak: 0, stride: 0, memo }
    }
    /// Memoized-rule evaluations of the last parse. At most `memo_len(input length)`.
    pub const fn work(&self) -> u64 {
        self.work
    }
    /// Deepest rule nesting of the last parse.
    pub const fn peak_depth(&self) -> u32 {
        self.peak
    }
}

/// `Ok(Some(end))` match, `Ok(None)` no match, `Err` resource limit.
pub type Outcome = Result<Option<usize>, Stop>;

/// Resets the counters and clears the memo for a new parse.
/// Entries: 0 unknown, 1 no match, end + 2 match. With `need` checked, every
/// slot `id * stride + pos` (id < RULES, pos <= len) is below `need`.
fn start(c: &mut Ctx<'_>, s: &[u8]) -> Result<(), Stop> {
    c.depth = 0;
    c.work = 0;
    c.peak = 0;
    let need = match memo_len(s.len()) {
        Some(need) if need <= c.memo.len() => need,
        _ => return Err(Stop::MemoCapacity),
    };
    c.memo[..need].fill(0);
    c.stride = s.len() + 1;
    Ok(())
}

/// Evaluates rule `id` at `pos` once per parse; later calls read the memo.
#[inline]
fn memo_rule(c: &mut Ctx<'_>, id: usize, s: &[u8], pos: usize,
             body: fn(&mut Ctx<'_>, &[u8], usize) -> Outcome) -> Outcome {
    let slot = id * c.stride + pos;
    match c.memo[slot] {
        0 => {}
        1 => return Ok(None),
        end => return Ok(Some(end as usize - 2)),
    }
    if c.depth >= c.max_depth {
        return Err(Stop::RecursionLimit);
    }
    if c.work >= c.budget {
        return Err(Stop::WorkBudget);
    }
    c.work += 1;
    c.depth += 1;
    c.peak = c.peak.max(c.depth);
    let result = body(c, s, pos);
    c.depth -= 1;
    if let Ok(found) = result {
        // Stateless rules: the result depends only on (rule, pos).
        c.memo[slot] = found.map_or(1, |end| end as u32 + 2);
    }
    result
}
"""


def _refs(node, acc):
    kind, data = node
    if kind == "ref":
        acc.add(data)
    elif kind in ("seq", "choice"):
        for child in data:
            _refs(child, acc)
    elif kind in ("!", "&", "?", "*", "+"):
        _refs(data, acc)
    return acc


def _has_repetition(node):
    kind, data = node
    if kind in ("*", "+"):
        return True
    if kind in ("seq", "choice"):
        return any(_has_repetition(child) for child in data)
    if kind in ("!", "&", "?"):
        return _has_repetition(data)
    return False


def fixed_rules(grammar, order):
    """Rules whose evaluation cost does not depend on the input length:
    no repetition and no recursion anywhere below them."""
    fixed = {}

    def visit(rule, stack):
        if rule in fixed:
            return fixed[rule]
        if rule in stack:
            return False  # cycle: never fixed (stack members resolve to False)
        node = grammar.rules[rule]
        result = not _has_repetition(node) and all(
            visit(ref, stack | {rule}) for ref in sorted(_refs(node, set())))
        fixed[rule] = result
        return result

    return {rule for rule in order if visit(rule, frozenset())}


def render_recursive(grammar, roots, memoize_all=False):
    """Emit Rust for the stateless closure of `roots`, recursion included."""
    roots = tuple(roots)
    report = analyze(grammar, roots)  # validates roots, annotations, progress
    order = report["rules"]  # sorted: output does not depend on hash order
    names = {name: f"rule_{i}" for i, name in enumerate(order)}
    functions = []

    def emit(node):
        kind, data = node
        if kind == "ref":
            return names[data]
        if kind == "class":
            if not data:
                raise ValueError("empty byte class")
            pattern = " | ".join(str(byte) for byte in sorted(data))
            body = [f"Ok(s.get(pos).filter(|b| matches!(**b, {pattern})).map(|_| pos + 1))"]
        elif kind == "any":
            body = ["Ok(s.get(pos).map(|_| pos + 1))"]
        elif kind in ("seq", "choice"):
            children = [emit(child) for child in data]
            body = []
            if kind == "seq":
                for child in children:
                    body.extend([f"let Some(pos) = {child}(c, s, pos)? else {{",
                                 "    return Ok(None);", "};"])
                body.append("Ok(Some(pos))")
            else:
                for child in children[:-1]:
                    body.extend([f"if let Some(end) = {child}(c, s, pos)? {{",
                                 "    return Ok(Some(end));", "}"])
                body.append(f"{children[-1]}(c, s, pos)")
        elif kind in ("!", "&", "?", "*", "+"):
            child = emit(data)
            if kind in ("!", "&"):
                condition = "is_none" if kind == "!" else "is_some"
                body = [f"Ok({child}(c, s, pos)?.{condition}().then_some(pos))"]
            elif kind == "?":
                body = [f"Ok(Some({child}(c, s, pos)?.unwrap_or(pos)))"]
            else:
                # analyze() rejected possibly nullable repetitions.
                if kind == "+":
                    first = [f"let Some(mut end) = {child}(c, s, pos)? else {{",
                             "    return Ok(None);", "};"]
                else:
                    first = ["let mut end = pos;"]
                body = [*first,
                        f"while let Some(next) = {child}(c, s, end)? {{",
                        "    if next <= end {", "        return Err(Stop::NoProgress);", "    }",
                        "    end = next;", "}", "Ok(Some(end))"]
        else:
            raise ValueError(f"unsupported expression: {kind}")
        name = f"expr_{len(functions)}"
        ctx = "_c" if kind in ("class", "any") else "c"  # leaves do not touch resources
        functions.append("\n".join([f"fn {name}({ctx}: &mut Ctx<'_>, s: &[u8], pos: usize) -> Outcome {{",
                                    *("    " + line for line in body), "}"]))
        return name

    # memoize_all: the #40 unit 1 layout, kept only as a benchmark baseline.
    fixed = set() if memoize_all else fixed_rules(grammar, order) - set(roots)  # roots keep a memo row
    memoized = [rule for rule in order if rule not in fixed]
    slots = {rule: i for i, rule in enumerate(memoized)}
    for rule in order:
        expr = emit(grammar.rules[rule])
        if rule in fixed:
            # Bounded work (no repetition, no recursion): recomputing is O(1)
            # in the input length, so it needs no memo row or work charge.
            call = f"{expr}(c, s, pos)"
        else:
            call = f"memo_rule(c, {slots[rule]}, s, pos, {expr})"
        functions.append(f"// {rule}\n"
                         f"fn {names[rule]}(c: &mut Ctx<'_>, s: &[u8], pos: usize) -> Outcome {{\n"
                         f"    {call}\n}}")
    for i, rule in enumerate(roots):
        functions.append(f"/// Entry for `{rule}`. A stop leaves `c` with partial counts.\n"
                         f"pub fn parse_{i}(c: &mut Ctx<'_>, s: &[u8], pos: usize) -> Outcome {{\n"
                         f"    start(c, s)?;\n"
                         f"    if pos > s.len() {{\n        return Ok(None);\n    }}\n"
                         f"    {names[rule]}(c, s, pos)\n}}")
    functions.insert(0, f"/// Memoized rules in the generated closure (memo rows).\n"
                        f"pub const RULES: usize = {len(memoized)};")
    return ("// Generated by generate_peg_aot.py --recursive; development-only.\n"
            + RECURSIVE_PRELUDE + "\n" + "\n\n".join(functions) + "\n")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--grammar", type=Path, default=ROOT / "grammar/lojban.peg")
    parser.add_argument("--root", action="append", help="entry rule; repeat to select more")
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument("--recursive", action="store_true",
                        help="allow progressing recursion; emit depth and work limits")
    args = parser.parse_args()
    grammar = Grammar(args.grammar.read_text(encoding="utf-8"))
    if args.recursive:
        output = render_recursive(grammar, args.root or RECURSIVE_ROOTS)
    else:
        output = render(grammar, args.root or PILOT_ROOTS)
    args.out.write_text(output, encoding="utf-8", newline="\n")


if __name__ == "__main__":
    main()
