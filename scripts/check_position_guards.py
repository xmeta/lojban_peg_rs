#!/usr/bin/env python3
"""規則関数に負の位置（失敗 -1）が渡らないことの静的証明器。

`rule_contract_tests.rs` の網羅テストで、位置 -1 で呼ぶとパニックする規則関数が
見つかった（INV-15 の反例）。よって生成コードの「位置が負なら呼ばない」ガードは
安全性に必須である。本スクリプトはそのガードが全呼び出し箇所で成立することを示す。

方法（保守的な抽象解釈）:
- 各関数本体を行単位・ブロック単位で解析し、「非負と分かっている変数」の集合を流す。
  分岐は合流で積集合、ループは不動点まで反復、return/break/continue 後は到達不能。
- 非負の根拠になるのは: `X >= 0` 等の条件、非負変数・非負リテラルの代入、
  `seq_start!`/`step!`/`optional!`/`repeat(..).0` の意味（いずれも非負入力から非負）。
  関数呼び出しの結果は一般に非負とみなさない。
- 関数 f の引数 `pos` は、f のすべての呼び出し箇所で引数が非負と示せたときだけ非負とする
  （最大不動点）。入口 `parse_internal` は位置 0 で呼ぶ。
- 結論として、位置 -1 で失敗しうる（パニックする）関数の集合 `--partial` が、
  「負の位置で呼ばれない」と示せた集合に含まれることを検査する。

保守的なので「示せない」は反例を意味しない。示せない呼び出し箇所があれば一覧を出して失敗する。
"""
import argparse
import pathlib
import re
import sys

SOURCES = ["src/grammar.rs", "src/phonology.rs", "src/lib.rs", "src/vy_cache.rs", "src/tables.rs"]

FN_RE = re.compile(r"^\s*(?:pub(?:\(crate\))?\s+)?(?:const\s+)?fn\s+(\w+)\s*(?:<[^>]*>)?\((.*)")
IDENT = r"[A-Za-z_][A-Za-z0-9_]*"


def strip_comment(line):
    i = line.find("//")
    return line if i < 0 else line[:i]


def split_top(expr, sep):
    """括弧の外側で sep（'&&' / '||'）により分割する。"""
    parts, depth, cur, i = [], 0, "", 0
    while i < len(expr):
        c = expr[i]
        if c in "([{":
            depth += 1
        elif c in ")]}":
            depth -= 1
        if depth == 0 and expr.startswith(sep, i):
            parts.append(cur)
            cur = ""
            i += len(sep)
            continue
        cur += c
        i += 1
    parts.append(cur)
    return [p.strip() for p in parts]


def strip_parens(e):
    e = e.strip()
    while e.startswith("(") and e.endswith(")"):
        depth = 0
        for i, c in enumerate(e):
            depth += c == "("
            depth -= c == ")"
            if depth == 0 and i < len(e) - 1:
                return e
        e = e[1:-1].strip()
    return e


def call_args(text, i):
    """text[i] から始まる引数列（対応する ')' まで）をトップレベルのカンマで分割する。"""
    depth, cur, args = 1, "", []
    while i < len(text) and depth:
        c = text[i]
        if c in "([{":
            depth += 1
        elif c in ")]}":
            depth -= 1
            if depth == 0:
                break
        if c == "," and depth == 1:
            args.append(cur.strip())
            cur = ""
        else:
            cur += c
        i += 1
    if depth != 0:
        raise ValueError(f"unterminated or multiline rule call: {text!r}")
    args.append(cur.strip())
    if any(not arg for arg in args):
        raise ValueError(f"missing or unsupported rule argument: {text!r}")
    return args


def kill_assigned(text, facts):
    """認識できない形の代入・束縛（複数行の文など）の対象を事実から外す（健全性のため）。"""
    if facts is None:
        return None
    out = set(facts)
    for m in re.finditer(r"\b(\w+)\s*(?:[-+*/|&^]|<<|>>)?=(?!=)", text):
        out.discard(m.group(1))
    for m in re.finditer(r"\blet\s+(?:mut\s+)?\(?([\w, ]+)", text):
        for v in m.group(1).split(","):
            out.discard(v.strip())
    return frozenset(out)


def meet(a, b):
    if a is None:
        return b
    if b is None:
        return a
    return a & b


class Analyzer:
    def __init__(self, functions, nonneg_params, params):
        self.functions = functions
        self.params = params  # 関数名 -> 引数位置（s の後）ごとの i32 引数名（i32 以外は None）
        self.nonneg_params = nonneg_params  # 関数名 -> pos を非負と仮定してよいか
        self.calls = []  # (caller, callee, arg, proven, file, line)

    # ---- 式の評価 ----------------------------------------------------------
    def nonneg(self, e, facts):
        e = strip_parens(strip_comment(e).strip().rstrip(";"))
        if facts is None:
            return True
        if re.fullmatch(r"\d+", e):
            return True
        if re.fullmatch(IDENT, e):
            return e in facts
        m = re.fullmatch(r"self\.repeat\(s, (\w+), Self::\w+\)\.0", e)
        if m:
            return m.group(1) in facts
        m = re.fullmatch(r"optional!\(self, s, (\w+), \w+\)", e)
        if m:
            return m.group(1) in facts
        m = re.fullmatch(r"(\w+) as (?:i32|usize)", e)
        if m and m.group(1) in facts:
            # 位置は 0..=len、len <= i32::MAX（parse_internal が検査）なので相互変換で符号は変わらない
            return True
        m = re.fullmatch(r"\((\w+) \+ (\d+)\) as (?:i32|usize)", e)
        if m and m.group(1) in facts:
            return True
        m = re.fullmatch(r"(\w+) \+ (\d+)", e)
        if m and m.group(1) in facts:
            # 非負 + 非負リテラル（最大 +5）。溢れないことは MAX_INPUT_LEN による（Kani K11）
            return True
        m = re.fullmatch(r"if (.+?) \{ (.+?) \} else \{ (.+?) \}", e)
        if m:
            t = self.cond_facts(m.group(1), facts, True)
            f = self.cond_facts(m.group(1), facts, False)
            return self.nonneg(m.group(2), t) and self.nonneg(m.group(3), f)
        return False

    def atom_facts(self, atom, facts, truth):
        """条件の原子式が truth のときに得られる非負の事実。"""
        a = strip_parens(atom)
        if a.startswith("!") and not a.startswith("!="):
            return self.atom_facts(a[1:], facts, not truth)
        m = re.fullmatch(r"(\w+) (>=|<|>|<=|==|!=) (-?\w+)", a)
        if not m:
            return facts
        x, op, n = m.groups()
        out = set(facts)
        if not truth:
            op = {">=": "<", "<": ">=", ">": "<=", "<=": ">", "==": "!=", "!=": "=="}[op]
        num = int(n) if re.fullmatch(r"-?\d+", n) else None
        if op == ">=" and ((num is not None and num >= 0) or n in facts):
            out.add(x)
        if op == ">" and ((num is not None and num >= -1) or n in facts):
            out.add(x)
        if op == "==" and ((num is not None and num >= 0) or n in facts):
            out.add(x)
        if op == "<=" and x in facts:
            pass
        return frozenset(out)

    def cond_facts(self, cond, facts, truth):
        if facts is None:
            return None
        cond = strip_parens(cond)
        ands = split_top(cond, "&&")
        if len(ands) > 1:
            if truth:
                for a in ands:
                    facts = self.cond_facts(a, facts, True)
                return facts
            return facts  # ¬(A∧B) からは何も得ない
        ors = split_top(cond, "||")
        if len(ors) > 1:
            if not truth:
                for o in ors:
                    facts = self.cond_facts(o, facts, False)
                return facts
            return facts
        return self.atom_facts(cond, facts, truth)

    def check_calls_in(self, expr, facts, ctx):
        """式中の呼び出しを、&& / || の短絡評価を考慮して検査する。"""
        ands = split_top(expr, "&&")
        if len(ands) > 1:
            f = facts
            for a in ands:
                self.check_calls_in(a, f, ctx)
                f = self.cond_facts(a, f, True)
            return
        ors = split_top(expr, "||")
        if len(ors) > 1:
            f = facts
            for o in ors:
                self.check_calls_in(o, f, ctx)
                f = self.cond_facts(o, f, False)
            return
        self.record_calls(expr, facts, ctx)

    def record_calls(self, text, facts, ctx):
        caller, path, lineno = ctx
        found = []
        for m in re.finditer(r"(?:self\.|Self::)(r_\w+)\(", text):
            callee = m.group(1)
            args = call_args(text, m.end())
            if text[m.start():].startswith("Self::"):
                args = args[1:]  # Self::r_f(self, s, ...)
            found.append((callee, args[1:]))
        for m in re.finditer(r"self\.(?:repeat|not_ahead|and_ahead)\(s, (\w+), Self::(r_\w+)\)", text):
            found.append((m.group(2), [m.group(1)]))
        for m in re.finditer(r"optional!\(self, s, (\w+), (r_\w+)\)", text):
            found.append((m.group(2), [m.group(1)]))
        for callee, args in found:
            if callee not in self.functions:
                raise ValueError(f"{path}:{lineno}: unknown rule {callee}")
            params = self.params.get(callee, [])
            if len(args) != len(params) or not any(params):
                raise ValueError(
                    f"{path}:{lineno}: unsupported arity or missing position for "
                    f"{callee}: {args!r}, expected {params!r}"
                )
            for k, name in enumerate(params):
                if name is None:
                    continue
                self.calls.append(
                    (caller, (callee, name), args[k].strip(), self.nonneg(args[k], facts), path, lineno)
                )

    # ---- 文とブロック ------------------------------------------------------
    def assign(self, var, value, facts):
        if facts is None:
            return None
        ok = self.nonneg(value, facts)
        out = set(facts)
        out.discard(var)
        if ok:
            out.add(var)
        return frozenset(out)

    def stmt(self, line, facts, ctx, loops):
        s = strip_comment(line).strip()
        if facts is None:
            self.record_calls(s, facts, ctx)
            return None
        if not s:
            return facts
        m = re.fullmatch(r"seq_start!\(self, (\w+) = (\w+), \w+\);", s)
        if m:
            return self.assign(m.group(1), m.group(2), facts)
        m = re.fullmatch(r"step!\((\w+) = (.+)\);", s)
        if m:
            v, e = m.groups()
            inner = frozenset(facts | {v})
            self.check_calls_in(e, inner, ctx)
            ok = v in facts and self.nonneg(e, inner)
            out = set(facts)
            out.discard(v)
            if ok:
                out.add(v)
            return frozenset(out)
        if s.startswith("return") or re.match(r"^(self\.)?\w*!?\(?.*\breturn\b", s) and s.startswith("return"):
            self.check_calls_in(s[len("return"):].rstrip(";"), facts, ctx)
            return None
        if s in ("break;", "continue;"):
            kind = s[:-1]
            if loops:
                loops[-1][kind] = meet(loops[-1][kind], facts)
            return None
        m = re.fullmatch(r"let (?:mut )?(\w+)(?:\s*:\s*[\w&'\[\] ]+)? = (.+);", s)
        if m:
            v, e = m.groups()
            self.check_calls_in(e, facts, ctx)
            return self.assign(v, e, facts)
        m = re.fullmatch(r"let \(([\w, ]+)\) = (.+);", s)
        if m:
            self.check_calls_in(m.group(2), facts, ctx)
            out = set(facts)
            for v in m.group(1).split(","):
                out.discard(v.strip())
            return frozenset(out)
        m = re.fullmatch(r"(\w+) = (.+);", s)
        if m:
            v, e = m.groups()
            self.check_calls_in(e, facts, ctx)
            return self.assign(v, e, facts)
        m = re.fullmatch(r"(\w+) (\+|-|\*|\|)= (.+);", s)
        if m:
            v, op, e = m.groups()
            self.check_calls_in(e, facts, ctx)
            out = set(facts)
            if not (op == "+" and v in facts and self.nonneg(e, facts)):
                out.discard(v)
            return frozenset(out)
        self.check_calls_in(s.rstrip(";"), facts, ctx)
        return kill_assigned(s, facts)

    def block(self, lines, i, facts, ctx, loops):
        """lines[i] からブロック末尾 `}` の直前まで。(閉じ括弧の行番号, 出口の事実)"""
        while i < len(lines):
            raw = strip_comment(lines[i]).strip()
            if raw.startswith("}"):
                return i, facts
            if raw.endswith("{"):
                i, facts = self.compound(lines, i, facts, ctx, loops)
                continue
            if raw.endswith("=> {") or raw.endswith("{{"):
                raise ValueError(f"unsupported block at line {i}")
            facts = self.stmt(lines[i], facts, (ctx[0], ctx[1], ctx[2] + i), loops)
            i += 1
        return i, facts

    def compound(self, lines, i, facts, ctx, loops):
        head = strip_comment(lines[i]).strip()[:-1].strip()
        sub = (ctx[0], ctx[1], ctx[2] + i)
        m = re.fullmatch(r"if (.+)", head)
        if m and not head.startswith("if let"):
            outs = None
            cond = m.group(1)
            cur = facts
            while True:
                self.check_calls_in(cond, cur, sub)
                then_f = self.cond_facts(cond, cur, True)
                j, out = self.block(lines, i + 1, then_f, ctx, loops)
                outs = meet(outs, out) if outs is not None or out is not None else None
                if out is None and outs is None:
                    outs = None
                cur = self.cond_facts(cond, cur, False)
                close = strip_comment(lines[j]).strip()
                me = re.fullmatch(r"\} else if (.+) \{", close)
                if me:
                    cond, i = me.group(1), j
                    sub = (ctx[0], ctx[1], ctx[2] + j)
                    continue
                if close == "} else {":
                    k, out2 = self.block(lines, j + 1, cur, ctx, loops)
                    return k + 1, self._meet_all(outs, out2, then_seen=True)
                return j + 1, self._meet_all(outs, cur, then_seen=True)
        if head == "loop" or head.startswith("while ") or head.startswith("for "):
            is_while = head.startswith("while ")
            cond = head[len("while "):] if is_while else None
            entry = facts
            if head.startswith("for "):
                mv = re.match(r"for (\w+) in", head)
                if entry is not None and mv:
                    entry = frozenset(entry - {mv.group(1)})
                    # `for i in (0..n)` / `for i in 0..n`（.rev() 可）の i は 0..n-1 の usize
                    if re.match(r"for \w+ in \(?0\.\.", head):
                        entry = frozenset(entry | {mv.group(1)})
            hd = entry
            for _ in range(100):
                loops.append({"break": None, "continue": None})
                body = self.cond_facts(cond, hd, True) if is_while else hd
                if is_while:
                    self.check_calls_in(cond, hd, sub)
                j, end = self.block(lines, i + 1, body, ctx, loops)
                lc = loops.pop()
                new_hd = meet(entry, meet(end, lc["continue"]))
                if new_hd == hd:
                    break
                hd = new_hd
            else:
                raise RuntimeError("loop fixpoint did not converge")
            exit_f = lc["break"]
            if is_while:
                exit_f = meet(exit_f, self.cond_facts(cond, hd, False))
            elif head.startswith("for "):
                exit_f = meet(exit_f, hd)
            return j + 1, exit_f
        # その他のブロック（if let / unsafe / 素のブロックなど）：入口の事実で解析し、合流は保守的に。
        # ヘッダで代入・束縛される変数（`let x = if ... {` など）は以後非負とみなさない。
        self.check_calls_in(head, facts, sub)
        facts = kill_assigned(head, facts)
        inner = facts
        mv = re.match(r"(?:if|while) let .*?(\w+)\)? = ", head)
        j, out = self.block(lines, i + 1, inner, ctx, loops)
        close = strip_comment(lines[j]).strip()
        if close == "} else {":
            k, out2 = self.block(lines, j + 1, facts, ctx, loops)
            return k + 1, meet(out, out2)
        return j + 1, meet(out, facts) if not head.startswith("unsafe") and head != "" else out

    @staticmethod
    def _meet_all(a, b, then_seen):
        return meet(a, b)

    def run_function(self, name, path, start, lines):
        facts = frozenset(
            v for v in self.params.get(name, []) if v and self.nonneg_params.get((name, v), False)
        )
        j, _ = self.block(lines, 0, facts, (name, path, start), [])


def load_functions(overrides=None):
    funcs = {}
    for path in SOURCES:
        text = source_text(path, overrides)
        src = text.split("\n")
        i = 0
        depth_before = 0
        while i < len(src):
            line = src[i]
            m = FN_RE.match(line)
            if m and "macro_rules" not in line:
                name = m.group(1)
                # シグネチャの終端 `{` を探す
                j = i
                while not strip_comment(src[j]).rstrip().endswith("{"):
                    j += 1
                if strip_comment(src[j]).rstrip().endswith(";"):
                    i = j + 1
                    continue
                sig = " ".join(src[i : j + 1])
                depth = 1
                k = j + 1
                while depth:
                    t = strip_comment(src[k])
                    depth += t.count("{") - t.count("}")
                    k += 1
                body = src[j + 1 : k - 1]
                params = re.search(r"\((.*?)\)\s*(?:->|\{)", sig)
                plist = [x.strip() for x in params.group(1).split(",")] if params else []
                plist = [x for x in plist if x and not x.startswith("&") and x != "self" and "self" not in x]
                i32 = [x.split(":")[0].strip() if x.endswith(": i32") else None for x in plist]
                # 第1引数は入力 `s`（規則関数の規約）。s の後の引数だけを位置として扱う。
                if plist and plist[0].startswith("s:"):
                    i32 = i32[1:]
                else:
                    i32 = []
                funcs.setdefault(name, []).append((path, j + 2, body, i32))
                i = j + 1  # 入れ子の fn も拾う
                continue
            i += 1
    return funcs


# The transfer functions below model only these exact macro/helper definitions.
# Changes require explicit re-analysis, not automatic acceptance of new semantics.
PINNED_MACROS = ["step","seq_start","optional","restore_if_failed","memo_lookup","memo_lookup_pure"]
PINNED_HELPERS = ["repeat","lookahead","and_ahead","not_ahead"]
PINNED_DEFINITIONS = {
    "step": "macro_rules! step { ($q:ident = $e:expr) => { if $q >= 0 { $q = $e; } }; }",
    "seq_start": "macro_rules! seq_start { ($self:ident, $q:ident = $pos:expr, $mark:ident) => { let mut $q: i32 = $pos; let $mark = $self.ast_checkpoint(); }; }",
    "optional": "macro_rules! optional { ($self:ident, $s:ident, $pos:expr, $rule:ident) => {{ let start = $pos; let mark = $self.ast_checkpoint(); let next = $self.$rule($s, start); if next < 0 { $self.ast_restore(mark); } if next >= 0 { next } else { start } }}; }",
    "restore_if_failed": "macro_rules! restore_if_failed { ($self:ident, $pos:expr, $mark:expr) => { if $pos < 0 { $self.ast_restore($mark); } }; }",
    "memo_lookup": "macro_rules! memo_lookup { ($self:ident, $pos:expr, $rule:expr) => {{ let idx = Self::memo_idx($pos, $rule); let key = $self.memo_key($pos, $rule); if let Some(v) = $self.memo_get(idx, key) { return v; } (idx, key) }}; }",
    "memo_lookup_pure": "macro_rules! memo_lookup_pure { ($self:ident, $pos:expr, $rule:expr) => {{ let idx = Self::memo_idx($pos, $rule); let key = $self.memo_key($pos, $rule); if let Some(v) = $self.memo_get_pure(idx, key) { return v; } (idx, key) }}; }",
    "repeat": "pub(crate) fn repeat( &mut self, s: &[u8], mut pos: i32, e: impl Fn(&mut Self, &[u8], i32) -> i32, ) -> (i32, i32) { let mut count = 0; loop { let mark = self.ast_checkpoint(); let next = e(self, s, pos); if next < 0 || next == pos { self.ast_restore(mark); return (pos, count); } pos = next; count += 1; } }",
    "lookahead": "fn lookahead(&mut self, s: &[u8], pos: i32, e: impl Fn(&mut Self, &[u8], i32) -> i32) -> i32 { let mark = self.ast_checkpoint(); let mode = self.ast_mode; self.ast_mode = false; let end = e(self, s, pos); self.ast_mode = mode; self.ast_restore(mark); end }",
    "and_ahead": "pub(crate) fn and_ahead( &mut self, s: &[u8], pos: i32, e: impl Fn(&mut Self, &[u8], i32) -> i32, ) -> i32 { if self.lookahead(s, pos, e) >= 0 { pos } else { -1 } }",
    "not_ahead": "pub(crate) fn not_ahead( &mut self, s: &[u8], pos: i32, e: impl Fn(&mut Self, &[u8], i32) -> i32, ) -> i32 { if self.lookahead(s, pos, e) < 0 { pos } else { -1 } }"
}

TEST_ONLY = {
    "src/tests.rs", "src/prop_tests.rs", "src/invariant_tests.rs",
    "src/rule_contract_tests.rs", "src/kani_proofs.rs",
}


def source_text(path, overrides):
    if overrides is not None and path in overrides:
        return overrides[path]
    return pathlib.Path(path).read_text(encoding="utf-8")


def definition(text, pattern):
    lines = text.splitlines()
    starts = [i for i, line in enumerate(lines) if re.match(pattern, line)]
    if len(starts) != 1:
        raise ValueError(f"modeled definition missing or duplicated: {pattern}")
    depth = 0
    started = False
    body = []
    for line in lines[starts[0]:]:
        line = strip_comment(line)
        body.append(line)
        depth += line.count("{") - line.count("}")
        started |= "{" in line
        if started and depth == 0:
            return " ".join(" ".join(body).split())
    raise ValueError(f"unterminated modeled definition: {pattern}")


def independent_inventory(overrides, funcs):
    """Lexical cross-check of the strict generated-code subset.

    Any rule reference outside a recognized one-line direct call, callback,
    optional macro or function definition is unsupported, not a proof success.
    This is not a general Rust parser or a proof of parser semantics.
    """
    paths = sorted(
        p.as_posix() for p in pathlib.Path("src").rglob("*.rs")
        if p.as_posix() not in TEST_ONLY
    )
    sources = {path: source_text(path, overrides) for path in paths}
    for name in PINNED_MACROS:
        pattern = rf"^\s*macro_rules!\s+{name}\s*\{{"
        occurrences = [path for path, text in sources.items()
                       for line in text.splitlines() if re.match(pattern, line)]
        if occurrences != ["src/grammar.rs"] or definition(sources["src/grammar.rs"], pattern) != PINNED_DEFINITIONS[name]:
            raise ValueError(f"unverified modeled macro: {name}")
    for name in PINNED_HELPERS:
        pattern = rf"^\s*(?:pub\(crate\)\s+)?fn\s+{name}\s*\("
        occurrences = [path for path, text in sources.items()
                       for line in text.splitlines() if re.match(pattern, line)]
        if occurrences != ["src/lib.rs"] or definition(sources["src/lib.rs"], pattern) != PINNED_DEFINITIONS[name]:
            raise ValueError(f"unverified modeled helper: {name}")

    refs = set()
    for path, text in sources.items():
        for lineno, raw in enumerate(text.splitlines(), 1):
            if raw.lstrip().startswith("//"):
                continue
            line = strip_comment(raw)
            if "//" in raw and re.search(r"\br_\w+\b", raw[len(line):]) and re.search(r"""["']""", line):
                raise ValueError(f"{path}:{lineno}: ambiguous comment/string in rule reference")
            for m in re.finditer(r"\br_\w+\b", line):
                name = m.group()
                before, after = line[:m.start()], line[m.end():]
                if name not in funcs or path not in SOURCES:
                    raise ValueError(f"{path}:{lineno}: rule outside analyzed sources: {name}")
                if re.search(r"\bfn\s+$", before):
                    parsed = FN_RE.match(line)
                    if not parsed or parsed.group(1) != name:
                        raise ValueError(f"{path}:{lineno}: unsupported rule definition: {name}")
                    continue
                direct = re.search(r"(?:self\.|Self::)$", before) and after.startswith("(")
                callback = re.search(r"self\.(?:repeat|not_ahead|and_ahead)\(s, \w+, Self::$", before) and after.startswith(")")
                optional = re.search(r"optional!\(self, s, \w+, $", before) and after.startswith(")")
                if not (direct or callback or optional):
                    raise ValueError(f"{path}:{lineno}: unrecognized rule reference: {name}")
                if direct:
                    call_args(line, m.end() + 1)  # disallow incomplete/multiline invocation
                macros = re.findall(r"\b(\w+)!\s*[(\[{]", line)
                if any(macro not in ("step", "optional") for macro in macros):
                    raise ValueError(f"{path}:{lineno}: unrecognized macro enclosing {name}")
                key = (path, lineno, name)
                if key in refs:
                    raise ValueError(f"{path}:{lineno}: multiple references to {name} on one line")
                refs.add(key)
    return refs


def analyse(overrides=None):
    funcs = load_functions(overrides)
    refs = independent_inventory(overrides, funcs)
    names = set(funcs)
    params = {n: funcs[n][0][3] for n in names}
    nonneg = {(n, v): True for n in names for v in params[n] if v}
    for _ in range(1000):
        an = Analyzer(names, nonneg, params)
        for name, defs in funcs.items():
            for path, start, body, _ in defs:
                an.run_function(name, path, start, body)
        changed = False
        for caller, callee, arg, ok, path, line in an.calls:
            if not ok and nonneg.get(callee):
                nonneg[callee] = False
                changed = True
        if not changed:
            break
    observed = {(path, line, callee[0]) for _, callee, _, _, path, line in an.calls}
    if refs != observed:
        raise ValueError(f"call-site inventory mismatch: missing={sorted(refs - observed)}, extra={sorted(observed - refs)}")
    return funcs, names, nonneg, an


MUTANTS = [
    # (説明, ファイル, 置換前, 置換後)：いずれも負の位置が部分関数へ届きうる変更
    ("drop a step! guard before r_falling_diphthong", "src/grammar.rs",
     "step!(q{n} = self.r_falling_diphthong(s, q{n}));", "q{n} = self.r_falling_diphthong(s, q{n});"),
    ("drop the failure check in r_CMAVO_impl", "src/phonology.rs",
     "let end = self.r_cmavo_form(s, pos);\n        if end < 0 {\n            return -1;\n        }",
     "let end = self.r_cmavo_form(s, pos);"),
    ("call r_initial_pair on an unchecked result", "src/phonology.rs",
     "let p1 = pos + 1;", "let p1 = self.r_consonant(s, pos);"),
    ("pass the alternative result instead of the sequence position", "src/grammar.rs",
     "let a4371 = self.r_gismu(s, pos);", "let a4371 = self.r_gismu(s, self.r_lujvo(s, pos));"),
    ("reject multiline unchecked call", "src/grammar.rs",
     "step!(q{n} = self.r_falling_diphthong(s, q{n}));",
     "q{n} = self.r_falling_diphthong(\n s,\n -1,\n );"),
    ("reject missing position", "src/grammar.rs",
     "step!(q{n} = self.r_falling_diphthong(s, q{n}));",
     "q{n} = self.r_falling_diphthong(s);"),
    ("reject unrecognized indirect reference", "src/grammar.rs",
     "step!(q{n} = self.r_falling_diphthong(s, q{n}));",
     "let f = Self::r_falling_diphthong; q{n} = f(self, s, -1);"),
    ("reject changed step macro definition", "src/grammar.rs",
     "        if $q >= 0 {\n            $q = $e;\n        }", "        $q = $e;"),
]


def self_test(partial):
    ok = True
    for desc, path, before, after in MUTANTS:
        text = open(path, encoding="utf-8").read()
        if "{n}" in before:
            m = re.search(before.replace("(", r"\(").replace(")", r"\)").replace("{n}", r"(\d+)", 1).replace("{n}", r"\1"), text)
            if not m:
                print(f"self-test anchor missing: {desc}")
                return False
            n = m.group(1)
            before, after = before.replace("{n}", n), after.replace("{n}", n)
        if text.count(before) < 1:
            print(f"self-test anchor missing: {desc}")
            return False
        try:
            _, _, nonneg, _ = analyse({path: text.replace(before, after, 1)})
            caught = any(not nonneg.get((p, "pos"), False) for p in partial)
        except ValueError as exc:
            print(f"  rejected unsupported mutation: {exc}")
            caught = True
        print(f"  mutant {'caught' if caught else 'SURVIVED'}: {desc}")
        ok &= caught
    return ok


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--partial", default="", help="位置 -1 で失敗しうる関数（カンマ区切り）")
    ap.add_argument("--verbose", action="store_true")
    ap.add_argument("--self-test", action="store_true", help="ガードを外す変異をすべて検出することを確認する")
    args = ap.parse_args()

    partial = [p for p in args.partial.split(",") if p]
    if not partial or len(set(partial)) != len(partial):
        print("provide a nonempty unique partial rule inventory", file=sys.stderr)
        return 2
    try:
        funcs, names, nonneg, an = analyse()
    except ValueError as exc:
        print(f"UNSUPPORTED: {exc}", file=sys.stderr)
        return 2
    missing = [p for p in partial if p not in names]
    if missing:
        print("unknown functions:", missing)
        return 2
    calls_to_partial = [c for c in an.calls if c[1] == (c[1][0], "pos") and c[1][0] in partial]
    unproven = [c for c in calls_to_partial if not c[3]]
    unproven_callees = sorted({p for p in partial if not nonneg.get((p, "pos"), False)})
    print(f"functions analysed: {len(names)}; position arguments checked: {len(an.calls)}")
    print(f"independently reconciled call sites: {len({(c[4], c[5], c[1][0]) for c in an.calls})}")
    print(f"call sites of the {len(partial)} partial functions: {len(calls_to_partial)}; unproven: {len(unproven)}")
    proven = sum(1 for k, v in nonneg.items() if v)
    print(f"i32 position parameters proven never negative: {proven} of {len(nonneg)}")
    for c in unproven:
        print(f"  UNPROVEN {c[4]}:{c[5]} {c[0]} -> {c[1][0]}({c[2]})")
    for p in unproven_callees:
        if not any(c[1] == p for c in unproven):
            # 引数は非負でも、呼び出し元の pos が非負と示せない
            for c in an.calls:
                if c[1] == (p, "pos"):
                    print(f"  TRANSITIVE {c[4]}:{c[5]} {c[0]} -> {p}({c[2]}) [caller pos unproven]")
    if args.verbose:
        for k in sorted(nonneg):
            if not nonneg[k]:
                print("  not proven:", k)
    if args.self_test and not self_test(partial):
        return 1
    return 1 if unproven_callees else 0


if __name__ == "__main__":
    sys.exit(main())
