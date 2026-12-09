import unittest
from pathlib import Path
from peg_oracle import (AstParser, Grammar, Unsupported, ast_atomic_rules, ast_events,
                        lexical_rules, lexical_words)

ROOT = Path(__file__).resolve().parents[1]

class PegSemantics(unittest.TestCase):
    def test_ordered_choice_is_not_longest_or_backtracking(self):
        g = Grammar("s <- ([a] / [a] [b]) [c]\nt <- [a] / [a] [b]")
        p = g.parser(b"abc")
        self.assertEqual(p.rule("s"), -1)
        self.assertEqual(p.rule("t"), 1)

    def test_predicates_and_possessive_repetition(self):
        g = Grammar("s <- &([a] [b]) ![b] [a] [b]? !.\nt <- [a]* [a]\nu <- [a]+")
        self.assertEqual(g.parser(b"ab").rule("s"), 2)
        self.assertEqual(g.parser(b"aa").rule("t"), -1)
        self.assertEqual(g.parser(b"").rule("u"), -1)

    def test_classes_and_offsets(self):
        g = Grammar("a <- [aA] ; h <- ['hH]\ns <- a h [.\\t\\n\\r?!\\u0020]")
        self.assertEqual(g.parser(b"xxAH\n").rule("s", 2), 5)
        self.assertEqual(g.parser(b"a'\xff").rule("s"), -1)

    def test_fail_closed(self):
        for source in ("s <- missing", "s <- [a]\ns <- [b]", "s <- $"):
            with self.assertRaises(ValueError):
                Grammar(source)
        for source in ("s <- s", "s <- (&[a])*", "s <- [a] #: PUSH"):
            with self.assertRaises(Unsupported):
                Grammar(source).parser(b"a").rule("s")

    def test_stateful_delimiter_annotations(self):
        g = Grammar(
            "word <- [abhAB',]+\nsp <- [ ]\n"
            "o <- word sp #: PUSH\n"
            "w <- !c [x]+ sp #: PEEK-DIFF\n"
            "c <- word sp? #: POP-EQ\n"
            "s <- o w* c !.\n"
            "v <- (o [z])? c\n"
            "p <- &o c\n"
            "t <- o [z] / o c\n"
            "f <- o [z]\n"
            "vc <- (o [z])? c\n"
            "tc <- o [z] / c\n"
            "rc <- (o [z])* c\n"
            "zw <- ![b] ![b] #: PUSH\n"
            "lr <- zw lr / [a]\n"
            "bad <- [a] #: PUSH\n")
        # Both evaluators must agree on the stateful semantics; AstParser has
        # its own rule_state/eval, so every check runs against it as well.
        factories = (("Parser", lambda text: g.parser(text, stateful=True)),
                     ("AstParser", lambda text: AstParser(g, text, set(g.rules), set())))
        for label, make in factories:
            with self.subTest(label):
                self.check_stateful(g, make)
        with self.assertRaises(Unsupported):
            g.parser(b"ab x ab").rule("s")

    def check_stateful(self, g, make):
        def run(rule, text):
            return make(text.encode()).rule(rule)
        self.assertEqual(run("s", "ab x ab"), 7)
        self.assertEqual(run("s", "ab ab"), 5)
        self.assertEqual(run("s", "ab x ba"), -1)
        # Commas removed, case folded, h equals the apostrophe.
        self.assertEqual(run("s", "ah x A'"), 7)
        self.assertEqual(run("s", "a,b x AB"), 8)
        # Content words that equal the delimiter end the quotation early.
        self.assertEqual(run("s", "ab ab x ab"), -1)
        # POP-EQ needs a pushed delimiter; failed alternatives and
        # predicates leave the stack as it was before them.
        self.assertEqual(run("c", "ab"), -1)
        self.assertEqual(run("v", "ab"), -1)
        self.assertEqual(run("p", "ab "), -1)
        self.assertEqual(run("t", "ab ab"), 5)
        # Each failed construct below follows a successful PUSH ("ab "):
        # a leaked delimiter would let c match "ab" at position 0.
        self.assertEqual(run("vc", "ab ab"), -1)
        self.assertEqual(run("tc", "ab "), -1)
        self.assertEqual(run("rc", "ab ab"), -1)
        parser = make(b"ab x ab")
        self.assertEqual(parser.rule_state("o", 0, ())[:2], (3, (b"ab",)))
        self.assertEqual(parser.rule_state("f", 0, ())[:2], (-1, ()))
        self.assertEqual(parser.rule_state("s", 0, ())[:2], (7, ()))
        # Same rule and position, different stacks: memo entries are distinct
        # and a memo hit returns the stack recorded for that key.
        parser = make(b"ab")
        self.assertEqual(parser.rule_state("c", 0, (b"ab",))[:2], (2, ()))
        self.assertEqual(parser.rule_state("c", 0, ())[:2], (-1, ()))
        self.assertEqual(parser.rule_state("c", 0, (b"ba",))[:2], (-1, (b"ba",)))
        self.assertEqual(parser.rule_state("c", 0, (b"x", b"ab"))[:2], (2, (b"x",)))
        self.assertEqual(parser.rule_state("c", 0, (b"ab",))[:2], (2, ()))
        # A zero-width PUSH makes left recursion change the stack on every
        # entry; it is rejected rather than recursing without bound.
        with self.assertRaisesRegex(Unsupported, "left recursion"):
            run("lr", "a")
        with self.assertRaises(Unsupported):
            run("bad", "a")

    def test_ast_nodes(self):
        g = Grammar(
            "s <- a (b / c) &d e? !.\n"
            "a <- w [ ]\nw <- [x]+\n"
            "b <- w [!]\nc <- w [?]\n"
            "d <- w\ne <- w\n"
            "t <- a a\n")
        record = {"s", "a", "w", "b", "c", "d", "e", "t"}
        def nodes(rule, text, atomic=frozenset({"w"})):
            parser = AstParser(g, text.encode(), record, atomic)
            return parser.rule_state(rule, 0, ())
        # b fails after w matched: its nodes are discarded; the lookahead
        # &d records nothing; w is atomic, so a leaf without children.
        end, stack, tree = nodes("s", "xx x?xxx")
        self.assertEqual((end, stack), (8, ()))
        self.assertEqual(tree, (("s", 0, 8, (
            ("a", 0, 3, (("w", 0, 2, ()),)),
            ("c", 3, 5, (("w", 3, 4, ()),)),
            ("e", 5, 8, (("w", 5, 8, ()),)))),))
        # Rules outside the record set are transparent; children of a
        # non-atomic rule are kept.
        end, _, tree = nodes("a", "x ", atomic=frozenset())
        self.assertEqual(tree, (("a", 0, 2, (("w", 0, 1, ()),)),))
        # Memo hits return the same nodes as the first evaluation.
        parser = AstParser(g, b"x x ", record, {"w"})
        first = parser.rule_state("a", 0, ())
        self.assertEqual(parser.rule_state("a", 0, ()), first)
        self.assertEqual(parser.rule_state("t", 0, ())[2][0][3][0], first[2][0])
        self.assertEqual(nodes("s", "xx x")[0], -1)
        self.assertEqual(nodes("s", "xx x")[2], ())
        ids = {"a": 0, "s": 1, "w": 2}
        self.assertEqual(ast_events((("s", 0, 2, (("a", 0, 2, (("w", 0, 1, ()),)),)),), ids),
                         [2, 0, 0, 0, 4, 0, 5, 1, 1, 2, 3, 2])

    def test_ast_record_set_and_annotations(self):
        g = Grammar("top <- mid [y]\nmid <- leaf leaf\nleaf <- [x]\n")
        def tree(record, atomic):
            return AstParser(g, b"xxy", record, atomic).ast("top")
        # mid is not recorded: its recorded children attach to top.
        self.assertEqual(tree({"top", "leaf"}, set()),
                         (3, (("top", 0, 3, (("leaf", 0, 1, ()), ("leaf", 1, 2, ()))),)))
        # Recorded and non-atomic: a level of its own.
        self.assertEqual(tree({"top", "mid", "leaf"}, set()),
                         (3, (("top", 0, 3, (("mid", 0, 2, (("leaf", 0, 1, ()),
                                                             ("leaf", 1, 2, ()))),)),)))
        # Atomic: a leaf even though its body has recorded rules.
        self.assertEqual(tree({"top", "mid", "leaf"}, {"mid"}),
                         (3, (("top", 0, 3, (("mid", 0, 2, ()),)),)))
        self.assertEqual(tree({"top", "leaf"}, {"top"}), (3, (("top", 0, 3, ()),)))
        self.assertEqual(AstParser(g, b"xx", {"top", "leaf"}, set()).ast("top"), (-1, ()))
        # The rule() API returns the end position, as Parser.rule does.
        self.assertEqual(AstParser(g, b"xxy", {"top"}, set()).rule("top"), 3)
        self.assertEqual(AstParser(g, b"xy", {"top"}, set()).rule("top"), -1)
        with self.assertRaises(Unsupported):
            AstParser(Grammar("s <- s"), b"a", {"s"}, set()).rule("s")

        # PUSH/POP-EQ bodies record nothing; a PEEK-DIFF body is ordinary.
        z = Grammar(
            "word <- [ab]+\nsp <- [ ]\n"
            "o <- word sp #: PUSH\n"
            "w <- !c [x]+ sp #: PEEK-DIFF\n"
            "c <- word sp? #: POP-EQ\n"
            "s <- o w* c !.\n"
            "q <- &(o w c) o w c\n")
        record = set(z.rules)
        self.assertEqual(AstParser(z, b"ab x ab", record, set()).ast("s"),
                         (7, (("s", 0, 7, (("o", 0, 3, ()), ("w", 3, 5, (("sp", 4, 5, ()),)),
                                           ("c", 5, 7, ()))),)))
        self.assertEqual(AstParser(z, b"ab x ba", record, set()).rule_state("s", 0, ()),
                         (-1, (), ()))
        # The lookahead pushes and pops; afterwards the stack and nodes are
        # those of the main path only.
        self.assertEqual(AstParser(z, b"ab x ab", record, set()).rule_state("q", 0, ()),
                         (7, (), (("q", 0, 7, (("o", 0, 3, ()), ("w", 3, 5, (("sp", 4, 5, ()),)),
                                                ("c", 5, 7, ()))),)))
        # End and stack match the plain stateful Parser on every rule and input.
        for text in (b"ab x ab", b"ab x ba", b"ab ab", b"ab", b"", b"ab x"):
            for name in z.rules:
                for stack in ((), (b"ab",)):
                    plain = z.parser(text, stateful=True).rule_state(name, 0, stack)
                    self.assertEqual(
                        AstParser(z, text, record, set()).rule_state(name, 0, stack)[:2], plain)

    def test_ast_atomic_rules_comment(self):
        source = (ROOT / "grammar/lojban.peg").read_text(encoding="utf-8")
        self.assertEqual(ast_atomic_rules(source), {
            "any_word", "CMEVLA", "gismu", "lujvo", "fuhivla",
            "zoi_open", "zoi_word", "zoi_close"})
        with self.assertRaises(ValueError):
            ast_atomic_rules("s <- [a]\n")

    def test_generator_rejects_reversed_prefix_order(self):
        from generate_selmao import vocabulary
        source = (ROOT / "grammar/lojban.peg").read_text(encoding="utf-8")
        # FA contains fai before fa. Reverse the order without adding or
        # removing words: layout and membership alone cannot catch this.
        line = next(line for line in source.splitlines() if line.startswith("FA "))
        self.assertIn("f a i / f a", line)
        bad = source.replace(line, line.replace("f a i / f a", "f a / f a i"))
        with self.assertRaisesRegex(ValueError, "unsupported ordered choice"):
            vocabulary(bad)

    def test_comment_and_separator_inside_classes(self):
        from peg_source import preprocess
        from generate_phonology import definitions, byte_class
        source = "s <- [;#] ; t <- [a] # ordinary ; comment\nu <- [b] #: PUSH\n"
        clean, annotations = preprocess(source)
        self.assertEqual(annotations, {"u": "PUSH"})
        self.assertEqual(byte_class(definitions(source)["s"]), {35, 59})
        g = Grammar(source)
        for b in (b";", b"#"):
            self.assertEqual(g.parser(b).rule("s"), 1)
        self.assertEqual(g.parser(b"\n").rule("s"), -1)
        self.assertEqual(g.parser(b"a").rule("t"), 1)
        with self.assertRaises(Unsupported):
            g.parser(b"b").rule("u")
        self.assertEqual(Grammar("s <- [#:;]").parser(b":").rule("s"), 1)
        for bad in ("s <- [#;", "s <- [a] #: UNKNOWN", "s <- [a\nb]"):
            with self.assertRaises(ValueError):
                Grammar(bad)

    def test_id_exchange_rejected(self):
        import json
        from generate_selmao import render, LOCK
        lock = json.loads(LOCK.read_text(encoding="utf-8"))
        lock["ids"]["A"], lock["ids"]["BAI"] = lock["ids"]["BAI"], lock["ids"]["A"]
        source = (ROOT / "grammar/lojban.peg").read_text(encoding="utf-8")
        with self.assertRaisesRegex(ValueError, "numeric ABI changed"):
            render(source, lock)

    def test_two_letter_gate_before_isolated_vowel(self):
        grammar = Grammar((ROOT / "grammar/lojban.peg").read_text(encoding="utf-8"))
        for gate in (b"sa", b"si", b"su", b"bu"):
            rule = gate.decode().upper()
            for vowel in b"aeiouAEIOU":
                for boundary in (b"", b" ", b".", b"?", b"!", b"\t", b"\r", b"\n"):
                    word = gate + bytes([vowel]) + boundary
                    parser = grammar.parser(word)
                    pos = len(gate)
                    self.assertEqual(parser.rule("nucleus", pos), pos + 1, word)
                    self.assertEqual(parser.rule("pause", pos), -1, word)
                    self.assertEqual(parser.rule("post_word", pos), -1, word)
                    self.assertEqual(parser.rule(rule), -1, word)
            # A following 'i' at the start of a longer run can permit post_word.
            word = gate + b"iy"
            self.assertEqual(grammar.parser(word).rule(rule), 2, word)

    def test_repository_grammar(self):
        g = Grammar((ROOT / "grammar/lojban.peg").read_text(encoding="utf-8"))
        self.assertEqual(len(g.rules), 475)
        self.assertEqual(len(lexical_rules(g)), 121)
        self.assertEqual(len(lexical_words(g)), 602)
        for word, rule in [(b"mi", "KOhA"), (b"BAhE", "BAhE"), (b"broda", "GOhA"), (b"zo", "ZO")]:
            self.assertEqual(g.parser(word).rule(rule), len(word))
        self.assertEqual(g.parser(b"mi ").rule("KOhA"), 2)
        self.assertEqual(g.parser(b"mi").rule("ZO"), -1)

if __name__ == "__main__":
    unittest.main()
