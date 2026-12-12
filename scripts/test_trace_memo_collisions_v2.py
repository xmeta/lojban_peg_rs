#!/usr/bin/env python3
import copy
import unittest
from trace_memo_collisions_v2 import decode,validate_frame,aggregate,ROOT,instrument,harness,CAPACITY
from trace_memo_collisions import bucket
def fixture():
    k=(1<<32)|1024|17
    idx=bucket(k,1024,"original")
    events=[["Q",idx,k,1,0,0,0],["S",idx,k,-1],["Q",idx,k,1,0,1,-1]]
    ref={"case":"test","rule":0,"mode":"parse","input_hex":"61"}
    frame={"row":0,"rule":0,"mode":"parse","input_hex":"61","events":events,
           "seq":[0,1,2],"counts":[3,2,1,1]}
    return frame,ref
class Tests(unittest.TestCase):
    def test_positive(self):
        f,r=fixture()
        self.assertEqual(validate_frame(f,r,0,[3,2,1,1],1024,{17}),f["events"])
    def test_empty_trace(self):
        f,r=fixture();f["events"]=[];f["seq"]=[]
        with self.assertRaises(ValueError):validate_frame(f,r,0,[3,2,1,1],1024,{17})
    def test_truncated_tail_store(self):
        f,r=fixture();f["events"].append(f["events"][1]);f["seq"].append(3)
        f["counts"]=[4,2,1,2]
        f["events"].pop();f["seq"].pop()
        with self.assertRaises(ValueError):validate_frame(f,r,0,[4,2,1,2],1024,{17})
    def test_missing_middle(self):
        f,r=fixture();f["events"].pop(1);f["seq"].pop(1)
        with self.assertRaises(ValueError):validate_frame(f,r,0,[3,2,1,1],1024,{17})
    def test_sequence_reordered_duplicate(self):
        for seq in ([0,2,1],[0,1,1],[0,1,True]):
            f,r=fixture();f["seq"]=seq
            with self.assertRaises(ValueError):validate_frame(f,r,0,[3,2,1,1],1024,{17})
    def test_row_mixing(self):
        for k,v in (("row",1),("rule",2),("mode","ast"),("input_hex","62")):
            f,r=fixture();f[k]=v
            with self.assertRaises(ValueError):validate_frame(f,r,0,[3,2,1,1],1024,{17})
    def test_counter_disagreement(self):
        f,r=fixture()
        with self.assertRaises(ValueError):validate_frame(f,r,0,[3,2,0,1],1024,{17})
        f["counts"]=[3,2,0,1]
        with self.assertRaises(ValueError):validate_frame(f,r,0,[3,2,0,1],1024,{17})
    def test_corpus_empty(self):
        f,r=fixture();f["events"]=[];f["seq"]=[];f["counts"]=[0]*4
        rec={**r,"frame":f,"stdout_row":0,"stdout_counts":[0]*4,"semantic":{}}
        d={"complete":True,"layouts":{n:{"measurements":[rec]} for n in CAPACITY}}
        with self.assertRaisesRegex(ValueError,"empty corpus"):aggregate(d,[r],{17})
    def test_zero_event_row(self):
        f,r=fixture();f["events"]=[];f["seq"]=[];f["counts"]=[0]*4
        self.assertEqual(validate_frame(f,r,0,[0]*4,1024,{17}),[])
    def test_decoder(self):
        self.assertEqual(decode(b"ROW 0 0 parse \nEND 0 0 0 0 0\n")[0]["input_hex"],"")
        for raw in (b"ROW 0 0 parse 61\n",b"END 0 0 0 0 0\n",b"ROW 0 0 parse 61\nEND 1 0 0 0 0\n",
                    b"ROW 0 0 parse 61\nROW 1 0 parse 61\n",b"S 0 1 2 3\n"):
            with self.assertRaises(ValueError):decode(raw)
    def test_instrumentation(self):
        s=instrument((ROOT/"src/lib.rs").read_bytes(),"half_selective")
        self.assertEqual(s.count(b"self.trace_queries.set"),2)
        self.assertEqual(s.count(b"self.trace_hits.set"),2)
        self.assertEqual(s.count(b"self.trace_stores.set"),1)
        self.assertIn('std::eprintln!("END ',harness())
if __name__=="__main__":unittest.main()
