#!/usr/bin/env python3
import unittest
from trace_memo_collisions import bucket, replay_trace, decode_trace, instrument, harness, ROOT

def key(pos,rid=17):return (pos<<32)|1024|rid
def q(k,hit=0,val=0,pure=1,ast=0):
    return ["Q",bucket(k,1024,"original"),k,pure,ast,hit,val]
def s(k,v):
    return ["S",bucket(k,1024,"original"),k,v]

class Tests(unittest.TestCase):
    def test_exact_trace_classes(self):
        a,b,c=key(0),key(1024),key(1)
        events=[q(a),s(a,3),q(a,1,3),q(a,pure=0,ast=1),q(b),s(b,-1),
                q(a,pure=1,ast=1),q(a,pure=0,ast=1),q(c)]
        r=replay_trace(events,1024,{17})
        self.assertEqual(r["counts"],{"queries":7,"no_prior_store":3,"stores":2,"hit":1,
            "ast_reject":1,"different_key_overwrites":1,"evicted_reusable":1,"evicted_ast_ineligible":1})
        self.assertEqual(r["overwrite_pairs"],[[17,17,1]])
        self.assertEqual(r["rules"]["17"],r["counts"])
    def test_counterfactual_is_not_observed_execution(self):
        a,b=key(0),key(1024)
        ev=[s(a,3),s(b,5),q(a)]
        actual=replay_trace(ev,1024,{17})
        alternative=replay_trace(ev,1024,{17},"fold_position",False)
        self.assertEqual(actual["counts"]["evicted_reusable"],1)
        self.assertEqual(alternative["counts"]["hit"],1)
        with self.assertRaises(ValueError):replay_trace(ev,1024,{17},"fold_position",True)
    def test_same_key_update(self):
        a=key(0)
        r=replay_trace([s(a,-1),s(a,7),q(a,1,7)],1024,{17})
        self.assertNotIn("different_key_overwrites",r["counts"])
    def test_wrong_return(self):
        a=key(0)
        for event in (q(a,1,6),q(a),q(a,1,7,pure=0,ast=1)):
            with self.assertRaises(ValueError):replay_trace([s(a,7),event],1024,{17})
    def test_bad_fields(self):
        a=key(0)
        for event in (["Q",999999,a,1,0,0,0],q(key(1,99)),["S",0,0,7],
                      ["Q",bucket(a,1024,"original"),a,2,0,0,0],q(a,0,7)):
            with self.assertRaises(ValueError):replay_trace([event],1024,{17})
    def test_decoder(self):
        self.assertEqual(decode_trace(b"ROW\nS 7 8 9\nROW\n"),[[["S",7,8,9]],[]])
        with self.assertRaises(ValueError):decode_trace(b"S 7 8 9\n")
    def test_instrumentation_anchors(self):
        original=(ROOT/"src/lib.rs").read_bytes()
        for n in ("half_selective","quarter_selective","eighth_selective"):
            result=instrument(original,n)
            self.assertEqual(result.count(b'std::eprintln!("Q '),2)
            self.assertEqual(result.count(b'std::eprintln!("S '),1)
        with self.assertRaises(ValueError):instrument(original.replace(b"pub(crate) fn memo_set",b"pub(crate) fn wrong_set"),"half_selective")
        self.assertIn('std::eprintln!("ROW")',harness())

if __name__=="__main__":unittest.main()
