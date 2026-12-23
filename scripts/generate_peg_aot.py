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
    /// A repetition matched without consuming input, or (with AST events)
    /// the AST walk could not follow a match the recognizer reported. The
    /// generator refuses possibly nullable repetitions and the walk asks the
    /// same deterministic recognizers, so this is unreachable; it stops the
    /// parse instead of panicking or looping if that reasoning is ever wrong.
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

/// Depth limit for nesting of memoized and delimiter-dependent rules. Nesting grows with vowel and `y` runs
/// (about 2 levels per byte), so long runs stop with `RecursionLimit` instead of
/// overflowing the stack. Measured at this limit (VALIDATION.md): about 200 KiB
/// of native stack for the word-start closures and 330 KiB with `lojban_text`
/// and all start rules; in Wasm the engine's call stack is the binding limit.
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
    /// `budget` counts evaluations of memoized rules and every call of a rule
    /// that depends on a ZOI delimiter (memo hits and directly evaluated
    /// bounded rules are free); `u64::MAX` is unlimited.
    /// Not the production `WorkBudget` unit, which also charges scanned bytes.
    pub fn new(max_depth: u32, budget: u64, memo: &'m mut [u32]) -> Self {
        Ctx { depth: 0, max_depth, work: 0, budget, peak: 0, stride: 0, memo }
    }
    /// Counted evaluations of the last parse. Without ZOI scopes this is at
    /// most `memo_len(input length)`; delimiter-dependent rules are not
    /// memoized, so with them it can grow quadratically (VALIDATION.md).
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


ZOI_PRELUDE = """
/// Evaluates a rule that depends on the ZOI delimiter `d`. It cannot be
/// memoized by (rule, pos), so it is depth-checked and counted in `work` on
/// every call.
fn scoped_rule(c: &mut Ctx<'_>, s: &[u8], pos: usize, d: &[u8],
               body: fn(&mut Ctx<'_>, &[u8], usize, &[u8]) -> Outcome) -> Outcome {
    if c.depth >= c.max_depth {
        return Err(Stop::RecursionLimit);
    }
    if c.work >= c.budget {
        return Err(Stop::WorkBudget);
    }
    c.work += 1;
    c.depth += 1;
    c.peak = c.peak.max(c.depth);
    let result = body(c, s, pos, d);
    c.depth -= 1;
    result
}

/// ZOI delimiter comparison: commas ignored, ASCII case folded, `h` as `'`.
fn zoi_equal(a: &[u8], b: &[u8]) -> bool {
    fn key(x: u8) -> u8 {
        match x {
            b'h' | b'H' => b'\\'',
            b'A'..=b'Z' => x | 0x20,
            _ => x,
        }
    }
    let mut a = a.iter().copied().filter(|&x| x != b',').map(key);
    let mut b = b.iter().copied().filter(|&x| x != b',').map(key);
    loop {
        match (a.next(), b.next()) {
            (None, None) => return true,
            (Some(x), Some(y)) if x == y => {}
            _ => return false,
        }
    }
}
"""


def _needs_d(node, push, scoped):
    """True when `node` uses the ZOI delimiter without opening its own scope."""
    kind, data = node
    if kind == "ref":
        return data in scoped
    if kind == "seq":
        for child in data:
            if child[0] == "ref" and child[1] in push:
                return False
            if _needs_d(child, push, scoped):
                return True
        return False
    if kind == "choice":
        return any(_needs_d(child, push, scoped) for child in data)
    if kind in ("!", "&", "?", "*", "+"):
        return _needs_d(data, push, scoped)
    return False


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


def zoi_scopes(grammar, order):
    """Check the ZOI annotations and return (push, scoped).

    Only the lexically scoped form is supported, as in the production parser:
    a sequence `... P X ...` where P is a PUSH rule and every later use of the
    delimiter (a POP-EQ or PEEK-DIFF rule, or a rule that refers to one) is a
    sibling after P in that sequence, possibly under `*`, `+`, `?`, `!`, `&`.
    The delimiter is then a value passed down the calls (`d`), not a stack, so
    it never enters a memo key: rules that need it are evaluated unmemoized.
    """
    annotations = {rule: grammar.annotations[rule] for rule in order
                   if rule in grammar.annotations}
    push = {rule for rule, kind in annotations.items() if kind == "PUSH"}
    if set(annotations.values()) - {"PUSH", "POP-EQ", "PEEK-DIFF"}:
        raise ValueError("stateful annotation: unknown kind")
    scoped = {rule for rule, kind in annotations.items() if kind != "PUSH"}

    def free_refs(node, acc):
        """Refs not under a scope opened by an earlier PUSH sibling."""
        kind, data = node
        if kind == "ref":
            acc.add(data)
        elif kind == "seq":
            for child in data:
                if child[0] == "ref" and child[1] in push:
                    acc.add(child[1])
                    break  # later siblings are inside the scope
                free_refs(child, acc)
        elif kind == "choice":
            for child in data:
                free_refs(child, acc)
        elif kind in ("!", "&", "?", "*", "+"):
            free_refs(data, acc)
        return acc

    changed = True
    while changed:  # rules that use the delimiter without opening a scope
        changed = False
        for rule in order:
            if (rule not in scoped and rule not in push
                    and free_refs(grammar.rules[rule], set()) & scoped):
                scoped.add(rule)
                changed = True
    pop = {rule for rule, kind in annotations.items() if kind == "POP-EQ"}

    def closure(node):
        """Rules reachable from `node` through rule bodies."""
        seen, todo = set(), list(_refs(node, set()))
        while todo:
            rule = todo.pop()
            if rule not in seen:
                seen.add(rule)
                todo.extend(_refs(grammar.rules[rule], set()))
        return seen

    def pops(node, seen=frozenset()):
        """True when `node` may consume a POP-EQ, not only test one under `!`/`&`
        that holds a single rule reference.

        The oracle pops its stack there; the generated code keeps `d`, so a
        later use of the delimiter would see a different value.
        """
        kind, data = node
        if kind == "ref":
            if data in pop:
                return True
            if data in scoped and data not in seen:
                return pops(grammar.rules[data], seen | {data})
            return False  # unscoped rules reach POP-EQ only in their own scope
        if kind in ("seq", "choice"):
            return any(pops(child, seen) for child in data)
        if kind in ("?", "*", "+"):
            return pops(data, seen)
        if kind in ("!", "&") and data[0] != "ref":
            # The oracle restores its stack after a lookahead, but inside it
            # a consumed POP-EQ changes what later elements see: `!(close
            # close)`. Only a lookahead of one rule is free (a scoped rule is
            # itself refused above if its body pops).
            return pops(data, seen)
        return False

    for rule in push:
        body = grammar.rules[rule]
        if body[0] != "seq" or body[1][0][0] != "ref":
            raise ValueError(f"stateful annotation: PUSH body must be a sequence starting with a rule: {rule}")
        if closure(body) & (scoped | push):
            raise ValueError(f"stateful annotation: nested scope in {rule}")
    for rule in sorted(scoped):
        body = grammar.rules[rule]
        if grammar.annotations.get(rule) == "POP-EQ":
            if body[0] != "seq" or body[1][0][0] != "ref":
                raise ValueError(f"stateful annotation: POP-EQ body must be a sequence starting with a rule: {rule}")
            if any(_needs_d(child, push, scoped) for child in body[1]):
                raise ValueError(f"stateful annotation: POP-EQ body uses the delimiter: {rule}")
        elif pops(body):
            raise ValueError(f"stateful annotation: POP-EQ consumed inside {rule}")
        if closure(body) & push:
            raise ValueError(f"stateful annotation: nested scope in {rule}")

    def check_scope(rest):
        """`rest`: the siblings after a PUSH. The oracle's stack and `d` must agree:
        one direct POP-EQ closes the scope, nothing before it pops or pushes,
        and nothing after it uses the delimiter."""
        direct = [i for i, child in enumerate(rest) if child[0] == "ref" and child[1] in pop]
        if len(direct) != 1:
            raise ValueError("stateful annotation: a scope needs exactly one direct POP-EQ element")
        # After the closing element the stack is back to its outer state, so
        # a later sibling may open a scope of its own (post_clause can).
        if any(closure(child) & push for child in rest[:direct[0]]):
            raise ValueError("stateful annotation: PUSH inside a scope")
        if any(pops(child) for child in rest[:direct[0]]):
            raise ValueError("stateful annotation: POP-EQ consumed before the closing element")
        if any(_needs_d(child, push, scoped) for child in rest[direct[0] + 1:]):
            raise ValueError("stateful annotation: delimiter used after the closing POP-EQ")

    def check(node, inside):
        """Every scoped use must be under a scope opened by a PUSH sibling."""
        kind, data = node
        if kind == "ref":
            if data in scoped and not inside:
                raise ValueError(f"stateful annotation: {data} used outside a PUSH scope")
            if data in push and not inside == "seq-child":
                raise ValueError(f"stateful annotation: {data} must be a sequence element")
        elif kind == "seq":
            opened = False
            for i, child in enumerate(data):
                if child[0] == "ref" and child[1] in push:
                    if opened or inside:
                        raise ValueError("stateful annotation: nested or repeated PUSH")
                    check(child, "seq-child")
                    check_scope(data[i + 1:])
                    opened = True
                else:
                    check(child, inside or opened)
        elif kind == "choice":
            for child in data:
                check(child, inside)
        elif kind in ("!", "&", "?", "*", "+"):
            check(data, inside)

    for rule in order:
        check(grammar.rules[rule], rule in scoped)
    return push, scoped


def render_recursive(grammar, roots, memoize_all=False, ast=None):
    """Emit Rust for the closure of `roots`, recursion and ZOI scopes included.

    With `ast=(ids, atomic)` it also emits `parse_ast_N`, which records the
    AST events of a match in the production layout (see AST_PRELUDE).
    """
    roots = tuple(roots)
    report = analyze(grammar, roots, scoped_state=True)  # validates roots and progress
    order = report["rules"]  # sorted: output does not depend on hash order
    push, scoped = zoi_scopes(grammar, order)
    if scoped & set(roots):
        raise ValueError("stateful annotation: a root needs a ZOI delimiter")
    names = {name: f"rule_{i}" for i, name in enumerate(order)}
    functions = []

    def needs_d(node):
        return _needs_d(node, push, scoped)

    def call(name, takes_d, at="pos"):
        return f"{name}(c, s, {at}, d)" if takes_d else f"{name}(c, s, {at})"

    emitted = {}  # id(node) -> (node, result), for the AST walkers

    def emit(node):
        """Return (function name, whether it takes the delimiter `d`)."""
        result = emit_new(node)
        emitted[id(node)] = (node, result)  # keeps `node` alive, so its id stays unique
        return result

    def recognizer(node):
        """The recognizer already emitted for `node` (emitted now if none)."""
        return emitted[id(node)][1] if id(node) in emitted else emit(node)

    def emit_new(node):
        kind, data = node
        if kind == "ref":
            return names[data], data in scoped
        takes_d = needs_d(node)
        if kind == "class":
            if not data:
                raise ValueError("empty byte class")
            pattern = " | ".join(str(byte) for byte in sorted(data))
            body = [f"Ok(s.get(pos).filter(|b| matches!(**b, {pattern})).map(|_| pos + 1))"]
        elif kind == "any":
            body = ["Ok(s.get(pos).map(|_| pos + 1))"]
        elif kind == "seq":
            body = []
            for child in data:
                if child[0] == "ref" and child[1] in push:
                    # Open a scope: the delimiter is the span of the PUSH
                    # rule's first element (a memoized rule, so no rework).
                    first, _ = emit(grammar.rules[child[1]][1][0])
                    body.extend(["let open = pos;",
                                 f"let Some(pos) = {names[child[1]]}(c, s, pos)? else {{",
                                 "    return Ok(None);", "};",
                                 f"let Some(word) = {first}(c, s, open)? else {{",
                                 "    return Err(Stop::NoProgress); // matched just above",
                                 "};",
                                 "let d: &[u8] = &s[open..word];"])
                    continue
                name, child_d = emit(child)
                body.extend([f"let Some(pos) = {call(name, child_d)}? else {{",
                             "    return Ok(None);", "};"])
            body.append("Ok(Some(pos))")
        elif kind == "choice":
            children = [emit(child) for child in data]
            body = []
            for name, child_d in children[:-1]:
                body.extend([f"if let Some(end) = {call(name, child_d)}? {{",
                             "    return Ok(Some(end));", "}"])
            body.append(call(*children[-1]))
        elif kind in ("!", "&", "?", "*", "+"):
            child, child_d = emit(data)
            if kind in ("!", "&"):
                condition = "is_none" if kind == "!" else "is_some"
                body = [f"Ok({call(child, child_d)}?.{condition}().then_some(pos))"]
            elif kind == "?":
                body = [f"Ok(Some({call(child, child_d)}?.unwrap_or(pos)))"]
            else:
                # analyze() rejected possibly nullable repetitions.
                if kind == "+":
                    first = [f"let Some(mut end) = {call(child, child_d)}? else {{",
                             "    return Ok(None);", "};"]
                else:
                    first = ["let mut end = pos;"]
                body = [*first,
                        f"while let Some(next) = {call(child, child_d, 'end')}? {{",
                        "    if next <= end {", "        return Err(Stop::NoProgress);", "    }",
                        "    end = next;", "}", "Ok(Some(end))"]
        else:
            raise ValueError(f"unsupported expression: {kind}")
        name = f"expr_{len(functions)}"
        ctx = "_c" if kind in ("class", "any") else "c"  # leaves do not touch resources
        params = f"{ctx}: &mut Ctx<'_>, s: &[u8], pos: usize" + (", d: &[u8]" if takes_d else "")
        functions.append("\n".join([f"fn {name}({params}) -> Outcome {{",
                                    *("    " + line for line in body), "}"]))
        return name, takes_d

    # memoize_all: the #40 unit 1 layout, kept only as a benchmark baseline.
    fixed = set() if memoize_all else fixed_rules(grammar, order) - set(roots)  # roots keep a memo row
    fixed -= scoped
    memoized = [rule for rule in order if rule not in fixed and rule not in scoped]
    slots = {rule: i for i, rule in enumerate(memoized)}
    for rule in order:
        node = grammar.rules[rule]
        if rule in scoped:
            if grammar.annotations.get(rule) == "POP-EQ":
                # The first element must equal the delimiter (normalized).
                first, _ = emit(node[1][0])
                rest, rest_d = emit(("seq", node[1][1:])) if len(node[1]) > 1 else (None, False)
                lines = [f"let Some(word) = {first}(c, s, pos)? else {{", "    return Ok(None);", "};",
                         "if !zoi_equal(&s[pos..word], d) {", "    return Ok(None);", "}"]
                lines.append(call(rest, rest_d, "word") if rest else "Ok(Some(word))")
                body_name = f"expr_{len(functions)}"
                functions.append("\n".join(
                    [f"fn {body_name}(c: &mut Ctx<'_>, s: &[u8], pos: usize, d: &[u8]) -> Outcome {{",
                     *("    " + line for line in lines), "}"]))
            else:
                body_name, body_d = emit(node)
                if not body_d:  # keep one signature for scoped rules
                    inner = body_name
                    body_name = f"expr_{len(functions)}"
                    functions.append(f"fn {body_name}(c: &mut Ctx<'_>, s: &[u8], pos: usize, _d: &[u8]) -> Outcome {{\n"
                                     f"    {inner}(c, s, pos)\n}}")
            # Depends on the delimiter: counted and depth-checked, not memoized.
            functions.append(f"// {rule} (#: {grammar.annotations.get(rule, 'scoped')})\n"
                             f"fn {names[rule]}(c: &mut Ctx<'_>, s: &[u8], pos: usize, d: &[u8]) -> Outcome {{\n"
                             f"    scoped_rule(c, s, pos, d, {body_name})\n}}")
            continue
        expr, _ = emit(node)
        if rule in fixed:
            # Bounded work (no repetition, no recursion): recomputing is O(1)
            # in the input length, so it needs no memo row or work charge.
            line = f"{expr}(c, s, pos)"
        else:
            line = f"memo_rule(c, {slots[rule]}, s, pos, {expr})"
        functions.append(f"// {rule}\n"
                         f"fn {names[rule]}(c: &mut Ctx<'_>, s: &[u8], pos: usize) -> Outcome {{\n"
                         f"    {line}\n}}")
    if ast is not None:
        render_ast(grammar, order, roots, names, push, scoped, recognizer, call, needs_d,
                   functions, *ast)
    for i, rule in enumerate(roots):
        functions.append(f"/// Entry for `{rule}`. A stop leaves `c` with partial counts.\n"
                         f"pub fn parse_{i}(c: &mut Ctx<'_>, s: &[u8], pos: usize) -> Outcome {{\n"
                         f"    start(c, s)?;\n"
                         f"    if pos > s.len() {{\n        return Ok(None);\n    }}\n"
                         f"    {names[rule]}(c, s, pos)\n}}")
    functions.insert(0, f"/// Memoized rules in the generated closure (memo rows).\n"
                        f"pub const RULES: usize = {len(memoized)};")
    prelude = (RECURSIVE_PRELUDE + (ZOI_PRELUDE if scoped else "")
               + (AST_PRELUDE if ast is not None else ""))
    return ("// Generated by generate_peg_aot.py --recursive; development-only.\n"
            + prelude + "\n" + "\n\n".join(functions) + "\n")


AST_PRELUDE = """
/// AST event buffer owned by the caller, in the production layout: pairs
/// `(rule_id << 1 | exit, byte position)`, an enter pair then an exit pair per
/// node. If the events of a match do not fit, the parse keeps its verdict and
/// the buffer reports `truncated()` with no events, as production does.
pub struct Ast<'b> {
    buf: &'b mut [u32],
    len: usize,
    truncated: bool,
}

impl<'b> Ast<'b> {
    pub fn new(buf: &'b mut [u32]) -> Self {
        Ast { buf, len: 0, truncated: false }
    }
    /// Events of the last `parse_ast_N` match; empty after a non-match, a stop
    /// or a truncation.
    pub fn events(&self) -> &[u32] {
        if self.truncated { &[] } else { self.buf.get(..self.len).unwrap_or_default() }
    }
    pub const fn truncated(&self) -> bool {
        self.truncated
    }
    fn put<const N: usize>(&mut self, items: [u32; N]) {
        if self.truncated {
            return;
        }
        match self.buf.get_mut(self.len..self.len + N) {
            Some(slots) => {
                slots.copy_from_slice(&items);
                self.len += N;
            }
            None => self.truncated = true,
        }
    }
    // enter/exit are unused when no recorded rule has children; leaf is
    // unused when every recorded rule has them.
    #[allow(dead_code)]
    fn enter(&mut self, id: u32, pos: usize) {
        self.put([id << 1, pos as u32]);
    }
    #[allow(dead_code)]
    fn exit(&mut self, id: u32, end: usize) {
        self.put([(id << 1) | 1, end as u32]);
    }
    #[allow(dead_code)]
    fn leaf(&mut self, id: u32, pos: usize, end: usize) {
        self.put([id << 1, pos as u32, (id << 1) | 1, end as u32]);
    }
}

/// Walks a rule that is known to match at `pos` and records its AST events
/// (second pass, after the recognizer filled the memo). Counted in `work`
/// like the recognizer's rules, and limited by the same depth check: the walk
/// is not proven to nest no deeper than the recognizer (a memo hit can sit
/// deeper than the rule's first evaluation), although on the measured texts
/// it never did (VALIDATION.md).
#[allow(dead_code)] // unused when no recorded rule has children
fn ast_rule(c: &mut Ctx<'_>, a: &mut Ast<'_>,
            walk: impl FnOnce(&mut Ctx<'_>, &mut Ast<'_>) -> Result<usize, Stop>)
            -> Result<usize, Stop> {
    if c.depth >= c.max_depth {
        return Err(Stop::RecursionLimit);
    }
    if c.work >= c.budget {
        return Err(Stop::WorkBudget);
    }
    c.work += 1;
    c.depth += 1;
    c.peak = c.peak.max(c.depth);
    let result = walk(c, a);
    c.depth -= 1;
    result
}
"""


def render_ast(grammar, order, roots, names, push, scoped, emit, call, needs_d,
               functions, ids, atomic):
    """Append the AST walkers and `parse_ast_N` entries to `functions`.

    The AST is built in a second pass over a match the recognizer already
    found, so only the matching path is recorded and nothing needs rolling
    back: each walker asks the (memoized) recognizers which alternative and
    how many repetitions matched, and records events only along that path.
    Semantics follow the oracle's AstParser: a rule in `ids` becomes a node,
    an `atomic` rule (or a PUSH/POP-EQ rule) becomes a leaf, predicates and
    PUSH/POP-EQ bodies record nothing, other rules pass their children up.
    """
    unknown = (set(ids) | set(atomic)) - set(grammar.rules)
    if unknown:
        raise ValueError(f"AST rules not in the grammar: {sorted(unknown)}")
    if not set(atomic) <= set(ids):
        raise ValueError(f"atomic AST rules without an id: {sorted(set(atomic) - set(ids))}")
    if any(not 0 <= i < 1 << 31 for i in ids.values()):
        raise ValueError("AST rule id out of range")
    if len(set(ids.values())) != len(ids):
        raise ValueError("duplicate AST rule id")
    # As AstParser: only PUSH and POP-EQ bodies record nothing; a PEEK-DIFF
    # rule is an ordinary rule here.
    annotated = {rule for rule, kind in grammar.annotations.items() if kind in ("PUSH", "POP-EQ")}
    leaf = {rule for rule in ids if rule in atomic or rule in annotated}
    # Fixpoint: a rule records events if it is a node or a non-annotated
    # rule whose body records some outside predicates.
    records = {rule: rule in ids for rule in order}

    def expr_records(node):
        kind, data = node
        if kind == "ref":
            return records[data]
        if kind in ("seq", "choice"):
            return any(expr_records(child) for child in data)
        if kind in ("?", "*", "+"):
            return expr_records(data)
        return False  # class, any, `!`, `&`

    changed = True
    while changed:
        changed = False
        for rule in order:
            if not records[rule] and rule not in annotated and expr_records(grammar.rules[rule]):
                records[rule] = changed = True
    walked = {}  # id(node) -> (node, name)
    rule_walker = {rule: f"ast_{names[rule]}" for rule in order}

    def recognize(node, at="pos"):
        name, takes_d = emit(node)
        return f"{call(name, takes_d, at)}?"

    def wcall(name, takes_d, at="pos"):
        return f"{name}(c, a, s, {at}, d)?" if takes_d else f"{name}(c, a, s, {at})?"

    def walk(node):
        """Walker for an expression that records events; returns its name."""
        if id(node) in walked:
            return walked[id(node)][1]
        kind, data = node
        if kind == "ref":
            pending.append(data)
            return rule_walker[data]
        body = []
        if kind == "seq":
            for child in data:
                if child[0] == "ref" and child[1] in push:
                    first, _ = emit(grammar.rules[child[1]][1][0])
                    body.append("let open = pos;")
                    if records[child[1]]:
                        pending.append(child[1])
                        body.append(f"let pos = {wcall(rule_walker[child[1]], False)};")
                    else:
                        body.extend([f"let Some(pos) = {names[child[1]]}(c, s, pos)? else {{",
                                     "    return Err(Stop::NoProgress);", "};"])
                    body.extend([f"let Some(word) = {first}(c, s, open)? else {{",
                                 "    return Err(Stop::NoProgress);", "};",
                                 "let d: &[u8] = &s[open..word];"])
                elif expr_records(child):
                    body.append(f"let pos = {wcall(walk(child), needs_d(child))};")
                else:
                    body.extend([f"let Some(pos) = {recognize(child)} else {{",
                                 "    return Err(Stop::NoProgress);", "};"])
            body.append("Ok(pos)")
        elif kind == "choice":
            for child in data:
                if expr_records(child):
                    body.extend([f"if {recognize(child)}.is_some() {{",
                                 f"    return Ok({wcall(walk(child), needs_d(child))});", "}"])
                else:
                    body.extend([f"if let Some(end) = {recognize(child)} {{",
                                 "    return Ok(end);", "}"])
            body.append("Err(Stop::NoProgress)")
        elif kind == "?":
            body = [f"if {recognize(data)}.is_some() {{",
                    f"    return Ok({wcall(walk(data), needs_d(data))});", "}", "Ok(pos)"]
        elif kind in ("*", "+"):
            body = ["let mut end = pos;",
                    f"while {recognize(data, 'end')}.is_some() {{",
                    f"    let next = {wcall(walk(data), needs_d(data), 'end')};",
                    "    if next <= end {", "        return Err(Stop::NoProgress);", "    }",
                    "    end = next;", "}", "Ok(end)"]
        else:
            raise ValueError(f"no AST events in {kind}")
        name = f"walk_{len(functions)}"
        takes_d = needs_d(node)
        params = "c: &mut Ctx<'_>, a: &mut Ast<'_>, s: &[u8], pos: usize" + (", d: &[u8]" if takes_d else "")
        functions.append("\n".join([f"fn {name}({params}) -> Result<usize, Stop> {{",
                                    *("    " + line for line in body), "}"]))
        walked[id(node)] = (node, name)
        return name

    pending = [rule for rule in roots if records[rule]]
    done = set()
    while pending:  # only walkers reachable from the roots, so none is dead code
        rule = pending.pop()
        if rule in done:
            continue
        done.add(rule)
        takes_d = rule in scoped
        d_param, d_arg = (", d: &[u8]", ", d") if takes_d else ("", "")
        match = (f"let Some(end) = {names[rule]}(c, s, pos{d_arg})? else {{\n"
                 "        return Err(Stop::NoProgress); // the caller saw it match\n    };")
        if rule in leaf or (rule in ids and not expr_records(grammar.rules[rule])):
            # A leaf, or a node whose body records nothing: no walk needed.
            body = [match, f"a.leaf({ids[rule]}, pos, end);", "Ok(end)"]
        else:
            inner = walk(grammar.rules[rule])
            inner_d = needs_d(grammar.rules[rule])
            closure = (f"ast_rule(c, a, |c, a| {inner}(c, a, s, pos{', d' if inner_d else ''}))?")
            if rule in ids:
                body = [f"a.enter({ids[rule]}, pos);", f"let end = {closure};",
                        f"a.exit({ids[rule]}, end);", "Ok(end)"]
            else:
                body = [f"Ok({closure})"]
        functions.append(f"// AST walker for {rule}\n"
                         f"fn {rule_walker[rule]}(c: &mut Ctx<'_>, a: &mut Ast<'_>, s: &[u8], pos: usize{d_param})"
                         " -> Result<usize, Stop> {\n"
                         + "\n".join("    " + line for line in body) + "\n}")
    for i, rule in enumerate(roots):
        walker = (f"    let walked = {rule_walker[rule]}(c, a, s, pos)?;\n"
                  "    if walked != end {\n        return Err(Stop::NoProgress);\n    }\n"
                  if records[rule] else "")
        functions.append(f"/// Entry for `{rule}` with AST events in `a`. A stop leaves no events.\n"
                         f"pub fn parse_ast_{i}(c: &mut Ctx<'_>, s: &[u8], pos: usize, a: &mut Ast<'_>) -> Outcome {{\n"
                         "    a.len = 0;\n    a.truncated = false;\n"
                         f"    let result = (|| {{\n"
                         f"        let Some(end) = parse_{i}(c, s, pos)? else {{\n            return Ok(None);\n        }};\n"
                         + "".join("    " + line + "\n" for line in walker.splitlines())
                         + "        Ok(Some(end))\n    })();\n"
                         "    if !matches!(result, Ok(Some(_))) {\n        a.len = 0;\n        a.truncated = false;\n    }\n"
                         "    result\n}")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--grammar", type=Path, default=ROOT / "grammar/lojban.peg")
    parser.add_argument("--root", action="append", help="entry rule; repeat to select more")
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument("--recursive", action="store_true",
                        help="allow progressing recursion; emit depth and work limits")
    parser.add_argument("--ast", action="store_true",
                        help="with --recursive: also emit AST events (IDs of src/ast_names.rs)")
    args = parser.parse_args()
    if args.ast and not args.recursive:
        parser.error("--ast needs --recursive")
    source = args.grammar.read_text(encoding="utf-8")
    grammar = Grammar(source)
    if args.recursive:
        ast = None
        if args.ast:
            from audit_text_peg import AstSpec  # the public ID table and its leaves
            spec = AstSpec(grammar, source)
            ast = (spec.ids, spec.atomic)
        output = render_recursive(grammar, args.root or RECURSIVE_ROOTS, ast=ast)
    else:
        output = render(grammar, args.root or PILOT_ROOTS)
    args.out.write_text(output, encoding="utf-8", newline="\n")


if __name__ == "__main__":
    main()
