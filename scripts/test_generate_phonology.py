"""Independent PEG cross-check for the generated phonology tables."""
import unittest
from generate_phonology import derive, GRAMMAR, render, OUTPUT
from peg_oracle import Grammar

class PhonologyTables(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.source = GRAMMAR.read_text(encoding="utf-8")
        cls.grammar = Grammar(cls.source)
        cls.tables = derive(cls.source)

    def test_all_byte_flags(self):
        for b, value in enumerate(self.tables["CHAR_FLAGS"]):
            parser = self.grammar.parser(bytes([b]))
            expected = 0
            for bit, name in ((1, "voiced"), (2, "unvoiced"), (4, "syllabic"),
                              (8, "vowel"), (16, "y"), (64, "space_char"),
                              (128, "stressed")):
                if parser.rule(name) == 1:
                    expected |= bit
            # h includes lookahead; append a nucleus to expose membership.
            if self.grammar.parser(bytes([b, ord("a")])).rule("h") == 1:
                expected |= 32
            self.assertEqual(value, expected, f"byte={b}")

    def test_all_case_sensitive_consonant_pairs(self):
        consonants = [b for b, flags in enumerate(self.tables["CHAR_FLAGS"]) if flags & 7]
        self.assertEqual(len(consonants), 34)
        for a in consonants:
            for b in consonants:
                parser = self.grammar.parser(bytes([a, b]))
                for table, rule in (("FORBIDDEN_PAIR_MASK", "forbidden_pair"),
                                    ("INITIAL_PAIR_MASK", "initial_pair")):
                    actual = bool(self.tables[table][a & 31] & (1 << (b & 31)))
                    self.assertEqual(actual, parser.rule(rule) == 2,
                                     f"{rule}: {bytes([a,b])!r}")

    def test_reject_unsupported_lowering(self):
        source = self.source
        mutations = [
            (" ) !consonant", " ) &consonant"),
            ("y               <- comma* [yY] !(!y nucleus)", "y               <- comma* [yY]"),
            # The Rust recognizers skip the commas before every letter (#81).
            ("a               <- comma* [aA]", "a               <- [aA]"),
            ("k <- comma* [kK]", "k <- [kK]"),
            ("h               <- comma* ['hH] &nucleus", "h               <- comma? ['hH] &nucleus"),
            ("onset           <- h / glide / initial / !consonant !glide",
             "onset           <- h / glide / initial"),
            ("forbidden_triple <- n d j / n d z / n t c / n t s",
             "forbidden_triple <- n d j"),
        ]
        for old, new in mutations:
            self.assertIn(old, source)
            with self.assertRaises(ValueError):
                derive(source.replace(old, new, 1))

    def test_generated_file(self):
        self.assertEqual(render(self.source), OUTPUT.read_text(encoding="utf-8"))

if __name__ == "__main__":
    unittest.main()
