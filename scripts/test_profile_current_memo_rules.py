#!/usr/bin/env python3
import copy
import unittest
from profile_current_memo_rules import inventory, production_sources, summary

class Tests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.sources=production_sources("HEAD")
        cls.mapped=inventory(cls.sources)

    def test_current_inventory(self):
        self.assertEqual(len(self.mapped),251)
        self.assertEqual(sum(v["kind"]=="grammar-macro" for v in self.mapped.values()),136)
        self.assertEqual(sum(v["kind"]=="selmao-clause-dynamic" for v in self.mapped.values()),113)
        self.assertEqual(sum(v["kind"]=="phonology-direct" for v in self.mapped.values()),2)
        for n in (17,219,250):
            self.assertTrue(self.mapped[n]["eligible"])

    def reject(self,path,old,new):
        s=dict(self.sources)
        self.assertIn(old,s[path])
        s[path]=s[path].replace(old,new,1)
        with self.assertRaises(ValueError):
            inventory(s)

    def test_unknown_macro_operand(self):
        self.reject("src/grammar.rs","memo_lookup!(self, pos, 193)",
                    "memo_lookup!(self, pos, dynamic_id)")

    def test_duplicate_macro_id(self):
        self.reject("src/grammar.rs","memo_lookup!(self, pos, 284)",
                    "memo_lookup!(self, pos, 193)")

    def test_changed_macro_expansion(self):
        self.reject("src/grammar.rs","$self.memo_get(idx, key)",
                    "$self.memo_get_pure(idx, key)")

    def test_changed_dynamic_forwarding(self):
        self.reject("src/phonology.rs","self.eval_selmao_clause_slow(s, pos, selmao_id, ast_id, memo_rid)",
                    "self.eval_selmao_clause_slow(s, pos, selmao_id, ast_id, ast_id)")

    def test_unknown_observed_id(self):
        counts=[[0,0,0] for _ in range(1024)]
        unknown=next(i for i in range(1024) if i not in self.mapped)
        counts[unknown]=[1,0,1]
        with self.assertRaises(ValueError):
            summary({"measurements":[{"counts":counts,"mode":"parse"}]},self.mapped)

    def test_callback_is_counted(self):
        self.assertIn("r_consonant",self.mapped[219]["calls"])

if __name__=="__main__":
    unittest.main()
