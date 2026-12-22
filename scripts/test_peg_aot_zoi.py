#!/usr/bin/env python3
"""Recursive PEG->Rust AOT with ZOI scopes: `lojban_text` against the
stateful PEG oracle and the production parser (#41 unit 1).

The generator passes the ZOI delimiter down the calls of a lexically scoped
`zoi_open zoi_word* zoi_close` sequence, as the production parser does. These
tests compare the generated `lojban_text` recognizer (Native and Wasm) with the
independent stateful oracle and with production `StartRule::LojbanText` on the
seeded text corpus of audit_text_peg.py, check exact depth and work limits,
detect mutations of the delimiter handling, and refuse unsupported shapes.
Development-only: production is not switched.
"""

import pathlib
import sys
import tempfile
import threading
import unittest

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))

from audit_text_peg import corpus, run_rust  # noqa: E402
from generate_peg_aot import ROOT, render_recursive  # noqa: E402
from peg_oracle import Grammar  # noqa: E402
from test_peg_aot_recursive import U64_MAX, Runner  # noqa: E402

CASES, SEED = 3000, 20261218
# ZOI shapes the seeded corpus may miss: delimiter normalization, nesting-like
# text, unterminated and empty quotations, and quotations next to erasers.
ZOI_CASES = [text.encode() for text in (
    "zoi gy broda gy", "zoi gy broda GY", "zoi gy broda g,y", "zoi .gy. broda .gy.",
    "zoi gy broda", "zoi gy gy", "zoi gy zoi gy", "zoi gy zoi da gy da",
    "zoi da'i x da,'i", "zoi dahi x da'i", "zoi da'i x DAHI", "zoi gy gy si",
    "zoi gy x gy si", "zoi gy x gy sa mi", "lo'u zoi gy x gy le'u", "zoi gy x gy cu valsi",
    "la'o gy x gy", "la'o .djan. x .djan.", "zoi gy x dy", "zoi gy x y gy",
    "zoi zoi x zoi", "mi zoi gy a b c gy .i zoi dy e dy", "zoi gy\nx\ngy",
    "zoi gy x gy zoi gy", "ZOI GY X GY", "zoi gy gy gy", "zoi gy x gyy gy",
    # A quotation inside a quotation's text with another delimiter: memoizing
    # zoi_word/zoi_close by position alone changes these verdicts.
    "zoi zoi su su", "zoi x zoi su su", "zoi su zoi bu bu", "la'o su mi la'o x x",
)]
# Distinct valid delimiter names (.bakan. etc.) for many quotations in a row.
NAMES = [b"%c%c%c%cn" % (c1, v1, c2, v2) for c1 in b"bdfgkmnprstvz" for v1 in b"aeiou"
         for c2 in b"bdfgkmnprstvz" for v2 in b"aeiou"]  # no l: "la" is not allowed in names
LONG = ([b"zoi gy " + b"x " * n + b"gy" for n in (100, 1000)]  # one long quotation
        + [b"zoi gy " + b"x " * n for n in (100, 1000)]
        # Many short closed quotations: work grows linearly.
        + [b" ".join(b"zoi .%s. x .%s." % (w, w) for w in NAMES[:n]) for n in (10, 50, 150)]
        # Never closed: each opening rescans the rest, so work grows quadratically.
        + [b" ".join(b"zoi .%s. x" % w for w in NAMES[:n]) for n in (10, 50, 150)])
UNLIMITED_DEPTH = 1_000_000


def stateful_oracle(grammar, values):
    """lojban_text end positions from the independent stateful oracle."""
    results = []

    def run():
        for value in values:
            results.append(grammar.parser(value, stateful=True).rule("lojban_text"))

    old = sys.getrecursionlimit()
    sys.setrecursionlimit(1_000_000)
    threading.stack_size(255 << 20)
    try:
        thread = threading.Thread(target=run)
        thread.start()
        thread.join()
    finally:
        threading.stack_size(0)
        sys.setrecursionlimit(old)
    assert len(results) == len(values)
    return results


class ZoiAotTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.grammar = Grammar((ROOT / "grammar/lojban.peg").read_text(encoding="utf-8"))
        cls.temp = tempfile.TemporaryDirectory()
        cls.source = render_recursive(cls.grammar, ("lojban_text",))
        cls.runner = Runner(cls.grammar, ("lojban_text",), pathlib.Path(cls.temp.name),
                            source=cls.source)
        cls.inputs = sorted(set(corpus(cls.grammar, CASES, SEED)) | set(ZOI_CASES))

    @classmethod
    def tearDownClass(cls):
        cls.temp.cleanup()

    def run_cases(self, runner, values, wasm=True):
        return runner.run([(0, v, 0, UNLIMITED_DEPTH, U64_MAX) for v in values], wasm=wasm)

    def test_oracle_production_and_limits(self):
        results = self.run_cases(self.runner, self.inputs)  # Native == Wasm checked
        oracle = stateful_oracle(self.grammar, self.inputs)
        production = [int(fields[0]) for fields in run_rust(self.inputs)]
        bad = [(v, code, want) for v, (code, _, _), want in zip(self.inputs, results, oracle)
               if code != want]
        self.assertEqual(bad[:5], [], f"{len(bad)} oracle differences")
        bad = [(v, code, want) for v, (code, _, _), want in zip(self.inputs, results, production)
               if code != want]
        self.assertEqual(bad[:5], [], f"{len(bad)} production differences")
        accepted = sum(code >= 0 for code, _, _ in results)
        zoi = sum(b"zoi" in v.lower() or b"la'o" in v.lower() for v in self.inputs)
        # Exact limits: the used depth and work suffice, one less stops.
        limited, expect = [], []
        for value, (code, work, peak) in zip(self.inputs, results):
            limited += [(0, value, 0, peak, work), (0, value, 0, peak - 1, U64_MAX),
                        (0, value, 0, UNLIMITED_DEPTH, work - 1)]
            expect += [code, -2, -3]
        got = [g[0] for g in self.runner.run(limited)]
        bad = [(case[1], case[3:], g, w) for case, g, w in zip(limited, got, expect) if g != w]
        self.assertEqual(bad[:5], [], f"{len(bad)} limit differences")
        print(f"ZOI AOT lojban_text: {len(self.inputs)} cases ({accepted} accepted, "
              f"{zoi} with ZOI or LA'O), oracle and production agree; "
              f"{len(limited)} limit cases; {len(self.source.splitlines())} lines")

    def test_long_quotations(self):
        results = self.run_cases(self.runner, LONG)
        oracle = stateful_oracle(self.grammar, LONG)
        production = [int(fields[0]) for fields in run_rust(LONG)]
        codes = [code for code, _, _ in results]
        self.assertEqual(codes, oracle)
        self.assertEqual(codes, production)
        for value, (code, work, _) in zip(LONG, results):
            print(f"  {len(value)} bytes, {value.count(b'zoi')} ZOI, end {code}: work {work}")
        closed, unclosed = [r[1] for r in results[4:7]], [r[1] for r in results[7:10]]
        self.assertTrue(all(code > 0 for code, _, _ in results[4:7]))  # parsed to the end
        # Work per quotation (n = 10, 50, 150): flat when closed (linear),
        # rising when never closed (quadratic part). Measured on main c6be8ac:
        # closed 706, 674, 672; unclosed 544, 637, 934. Ratios, not exact
        # counts, so grammar changes elsewhere do not break the check.
        # Inputs stay below the 4,096-byte capacity of the Wasm runner.
        per_closed = [w / n for w, n in zip(closed, (10, 50, 150))]
        per_unclosed = [w / n for w, n in zip(unclosed, (10, 50, 150))]
        self.assertLess(per_closed[2], 1.1 * per_closed[1])
        self.assertGreater(per_unclosed[2], 1.3 * per_unclosed[1])
        self.assertGreater(per_unclosed[1], per_unclosed[0])

    def test_negative_controls(self):
        # Each mutation of the delimiter handling must change some verdict.
        sample = [v for v in self.inputs if b"zoi" in v.lower() or b"la'o" in v.lower()][:400]
        sample += ZOI_CASES
        want = [code for code, _, _ in self.run_cases(self.runner, sample, wasm=False)]
        mutations = {
            "delimiter ignored": ("if !zoi_equal(&s[pos..word], d) {",
                                  "if !zoi_equal(&s[pos..word], d) && false {"),
            "delimiter compared exactly": ("(Some(x), Some(y)) if x == y => {}",
                                           "(Some(x), Some(y)) if x == y && x != b'\\'' => {}"),
            "commas compared": (".filter(|&x| x != b',')", ".filter(|_| true)"),
            "delimiter is one byte": ("let d: &[u8] = &s[open..word];",
                                      "let d: &[u8] = &s[open..(open + 1).min(word)];"),
        }
        # Memoize delimiter-dependent rules by (body, position) only, as a
        # careless speed-up would (test-only std code, cleared per parse).
        mutations["scoped rules memoized without the delimiter"] = (
            "    let result = body(c, s, pos, d);\n    c.depth -= 1;\n    result\n}",
            "    let key = (body as usize, pos);\n"
            "    if let Some(r) = SCOPED_MEMO.with(|m| m.borrow().get(&key).copied()) {\n"
            "        c.depth -= 1;\n        return Ok(r);\n    }\n"
            "    let result = body(c, s, pos, d);\n    c.depth -= 1;\n"
            "    if let Ok(r) = result {\n"
            "        SCOPED_MEMO.with(|m| m.borrow_mut().insert(key, r));\n    }\n    result\n}\n"
            "thread_local! {\n    static SCOPED_MEMO: std::cell::RefCell<std::collections::HashMap"
            "<(usize, usize), Option<usize>>> = Default::default();\n}")
        clear = ("    c.stride = s.len() + 1;\n    Ok(())\n}",
                 "    c.stride = s.len() + 1;\n"
                 "    SCOPED_MEMO.with(|m| m.borrow_mut().clear());\n    Ok(())\n}")
        for label, (old, new) in mutations.items():
            with self.subTest(label), tempfile.TemporaryDirectory() as tmp:
                self.assertIn(old, self.source)
                source = self.source.replace(old, new)
                if "SCOPED_MEMO" in new:
                    self.assertIn(clear[0], source)
                    source = source.replace(clear[0], clear[1], 1)
                mutant = Runner(self.grammar, ("lojban_text",), pathlib.Path(tmp),
                                source=source, wasm=False)
                got = [code for code, _, _ in self.run_cases(mutant, sample, wasm=False)]
                self.assertNotEqual(got, want, f"{label} not detected")

    def test_refuses_unsupported_scopes(self):
        for source, message in [
            ("root <- open\nopen <- w [b] #: PUSH\nw <- [a]", "must be a sequence element"),
            # A use outside any scope makes its callers need the delimiter too,
            # up to the root, which has none.
            ("root <- [x] mid\nmid <- !close w #: PEEK-DIFF\nclose <- w [b] #: POP-EQ\nw <- [a]",
             "root needs a ZOI delimiter"),
            ("root <- [x] close\nclose <- w [b] #: POP-EQ\nw <- [a]", "POP-EQ consumed inside root"),
            ("root <- open (open close) close\nopen <- w [b] #: PUSH\nclose <- w [b] #: POP-EQ\n"
             "w <- [a]", "PUSH inside a scope"),
            ("root <- open close\nopen <- [a] [b] #: PUSH\nclose <- w [b] #: POP-EQ\nw <- [a]",
             "sequence starting with a rule"),
            ("root <- open close\nopen <- w x #: PUSH\nclose <- w [b] #: POP-EQ\nw <- [a]\n"
             "x <- close", "nested scope"),
        ] + [(case + "\nopen <- w [ ] #: PUSH\nclose <- w [ ]? #: POP-EQ\nw <- [pqr]+", message)
             for case, message in [
            # Shapes where the oracle's stack and the passed delimiter would
            # differ (review of #98: each gave another verdict on "p p p" or
            # "p q p"), and shapes whose generated code would not compile.
            ("root <- open close close", "exactly one direct POP-EQ"),
            ("root <- open close (!close w [ ]?)*", "used after the closing POP-EQ"),
            ("root <- open m\nm <- close close", "POP-EQ consumed inside m"),
            ("root <- open close? close", "POP-EQ consumed before the closing"),
            ("root <- open a close\na <- open !close", "exactly one direct POP-EQ"),
            ("root <- open a close\na <- open close", "PUSH inside a scope"),
            ("root <- open w", "exactly one direct POP-EQ"),  # `d` unused
            # Re-review of #98: a POP-EQ consumed inside a lookahead changes
            # what the rest of that lookahead sees in the oracle.
            ("root <- open !(close close) close", "POP-EQ consumed before the closing"),
            ("root <- open &(close close) close", "POP-EQ consumed before the closing"),
            ("root <- open !(close !close) close", "POP-EQ consumed before the closing"),
            ("root <- open mid* close\nmid <- !(close close) w [ ] #: PEEK-DIFF",
             "POP-EQ consumed inside mid"),
            ("root <- open mid* close\nmid <- !(close mid2) w [ ] #: PEEK-DIFF\n"
             "mid2 <- !close w [ ]? #: PEEK-DIFF", "POP-EQ consumed inside mid"),
            ("root <- open shut\nshut <- close [ ] #: POP-EQ", "POP-EQ body uses the delimiter"),
            ("root <- open shut\nshut <- w [ ] close #: POP-EQ", "POP-EQ body uses the delimiter"),
        ]]:
            with self.subTest(source=source), self.assertRaisesRegex(ValueError, message):
                render_recursive(Grammar(source), ("root",))
        with self.assertRaisesRegex(ValueError, "root needs a ZOI delimiter"):
            render_recursive(self.grammar, ("zoi_close",))

    def test_scoped_rules_are_counted_and_depth_checked(self):
        # `w` is bounded, so it and `open` are evaluated directly and free.
        # On "ab x y ab" the counted calls are, by hand: root 1 (memoized),
        # mid 3 (at x, y, ab; it fails at ab), close 4 (under !close at x, y,
        # ab, then the closing match) = 8. The deepest nesting is
        # root > mid > close = 3. Both limits are exact, and dropping the
        # counting or the depth check of scoped_rule is detected.
        grammar = Grammar("root <- open mid* close\nopen <- w [ ] #: PUSH\n"
                          "mid <- !close w [ ] #: PEEK-DIFF\nclose <- w !w #: POP-EQ\n"
                          "w <- [abxy] [abxy]?")
        source = render_recursive(grammar, ("root",))
        value = b"ab x y ab"
        cases = [(0, value, 0, UNLIMITED_DEPTH, U64_MAX), (0, value, 0, 3, 8),
                 (0, value, 0, 2, U64_MAX), (0, value, 0, UNLIMITED_DEPTH, 7)]
        scoped = source.index("fn scoped_rule")
        mutations = {
            "scoped work not counted": "    c.work += 1;\n",
            "scoped depth not checked": "    if c.depth >= c.max_depth {\n        return Err(Stop::RecursionLimit);\n    }\n",
        }
        with tempfile.TemporaryDirectory() as tmp:
            got = Runner(grammar, ("root",), pathlib.Path(tmp), source=source).run(cases)
        self.assertEqual(grammar.parser(value, stateful=True).rule("root"), 9)
        self.assertEqual(got[0], (9, 8, 3))
        self.assertEqual([g[0] for g in got[1:]], [9, -2, -3])
        for label, text in mutations.items():
            with self.subTest(label), tempfile.TemporaryDirectory() as tmp:
                at = source.index(text, scoped)
                mutant = source[:at] + source[at + len(text):]
                got_m = Runner(grammar, ("root",), pathlib.Path(tmp), source=mutant,
                               wasm=False).run(cases, wasm=False)
                self.assertNotEqual(got_m, got, f"{label} not detected")

    def test_small_scope(self):
        # Hand-made grammar: the closing word must equal the opening one.
        grammar = Grammar("root <- open mid* close\nopen <- w [ ] #: PUSH\n"
                          "mid <- !close w [ ] #: PEEK-DIFF\nclose <- w !w #: POP-EQ\nw <- [abcxy]+")
        with tempfile.TemporaryDirectory() as tmp:
            runner = Runner(grammar, ("root",), pathlib.Path(tmp))
            values = [b"ab x y AB", b"ab x y ab", b"ab ab", b"ab x", b"a,b x ab", b"ab x abc"]
            got = [code for code, _, _ in self.run_cases(runner, values)]
        want = [grammar.parser(v, stateful=True).rule("root") for v in values]
        self.assertEqual(got, want)
        self.assertEqual(got[1:3], [9, 5])  # matching close; empty quotation
        self.assertTrue(got[0] == got[3] == got[5] == -1)


if __name__ == "__main__":
    unittest.main()
