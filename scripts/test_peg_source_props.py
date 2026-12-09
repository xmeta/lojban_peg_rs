"""Property tests for PEG preprocessing (regression for #6: punctuation inside byte classes).

Random rule sources put arbitrary printable bytes, including `;`, `#`, `]` (escaped) and `\\`,
inside byte classes and random comments outside them. The class must survive verbatim, the
comment must disappear, and the independent PEG interpreter must accept exactly the class bytes.
"""
import random
import unittest

from generate_phonology import byte_class, definitions
from peg_oracle import Grammar
from peg_source import preprocess

PRINTABLE = [chr(c) for c in range(0x20, 0x7F)]
CASES = 400


def random_class(rng):
    members, text = set(), []
    for _ in range(rng.randint(1, 6)):
        c = rng.choice(PRINTABLE)
        if c in "]\\^-":
            continue  # ranges/negation/escapes are covered by the fixed tests
        members.add(ord(c))
        text.append(c)
    if not text:
        text, members = ["a"], {ord("a")}
    return "[" + "".join(text) + "]", members


class PreprocessProperties(unittest.TestCase):
    def test_classes_survive_and_comments_vanish(self):
        rng = random.Random(0x6EED)
        for case in range(CASES):
            cls, members = random_class(rng)
            comment = "".join(rng.choice(PRINTABLE) for _ in range(rng.randint(0, 12)))
            comment = comment.replace("#:", "#")  # annotations have their own tests
            sep = rng.choice([" ;", "\n"])
            source = f"s <- {cls}{sep} t <- [b] # {comment}\n"
            with self.subTest(case=case, source=source):
                clean, annotations = preprocess(source)
                self.assertEqual(annotations, {})
                self.assertIn(cls, clean)
                self.assertNotIn("#", clean.replace(cls, ""))
                self.assertEqual(byte_class(definitions(source)["s"]), members)
                g = Grammar(source)
                for b in range(0x20, 0x7F):
                    expected = 1 if b in members else -1
                    self.assertEqual(g.parser(bytes([b])).rule("s"), expected, chr(b))


if __name__ == "__main__":
    unittest.main()
