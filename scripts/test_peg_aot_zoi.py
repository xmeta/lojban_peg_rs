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
)]
LONG = ([b"zoi gy " + b"x " * n + b"gy" for n in (100, 1000)]
        + [b"zoi gy " + b"x " * n for n in (100, 1000)]
        + [b" ".join(b"zoi d%d x" % i for i in range(n)) for n in (10, 100)])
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
        for value, (_, work, _) in zip(LONG, results):
            print(f"  {len(value)} bytes, {value.count(b'zoi')} ZOI: work {work}")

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
        for label, (old, new) in mutations.items():
            with self.subTest(label), tempfile.TemporaryDirectory() as tmp:
                self.assertIn(old, self.source)
                mutant = Runner(self.grammar, ("lojban_text",), pathlib.Path(tmp),
                                source=self.source.replace(old, new), wasm=False)
                got = [code for code, _, _ in self.run_cases(mutant, sample, wasm=False)]
                self.assertNotEqual(got, want, f"{label} not detected")

    def test_refuses_unsupported_scopes(self):
        for source, message in [
            ("root <- open\nopen <- w [b] #: PUSH\nw <- [a]", "must be a sequence element"),
            # A use outside any scope makes its callers need the delimiter too,
            # up to the root, which has none.
            ("root <- [x] close\nclose <- w [b] #: POP-EQ\nw <- [a]", "root needs a ZOI delimiter"),
            ("root <- open (open close)\nopen <- w [b] #: PUSH\nclose <- w [b] #: POP-EQ\n"
             "w <- [a]", "nested or repeated PUSH"),
            ("root <- open close\nopen <- [a] [b] #: PUSH\nclose <- w [b] #: POP-EQ\nw <- [a]",
             "sequence starting with a rule"),
            ("root <- open close\nopen <- w x #: PUSH\nclose <- w [b] #: POP-EQ\nw <- [a]\n"
             "x <- close", "nested scope"),
        ]:
            with self.subTest(source=source), self.assertRaisesRegex(ValueError, message):
                render_recursive(Grammar(source), ("root",))
        with self.assertRaisesRegex(ValueError, "root needs a ZOI delimiter"):
            render_recursive(self.grammar, ("zoi_close",))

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
