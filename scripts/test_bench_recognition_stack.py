import copy
import gzip
import json
import unittest
from bench_recognition_stack import ROOT, DRIVERS, MODES, geometry, runner_source
from bench_memo_blocks import rows

class Tests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        p=ROOT/"benchmarks/memo-layouts-20261209"
        cls.refs=rows(json.loads(gzip.decompress((p/"exact-dcae4b1/timing.json.gz").read_bytes())))
        cls.d=json.loads(gzip.decompress((p/"post-pr62/recognition-stack-76afad8.json.gz").read_bytes()))
    def test_matched(self):
        raw=(ROOT/DRIVERS[1]).read_bytes()
        a=runner_source(raw,"baseline","parse")
        self.assertEqual(a,runner_source(raw,"separate_full","parse"))
        self.assertEqual(a,runner_source(raw,"recognition","parse").replace(b"RecognitionParser as LojbanParser",b"LojbanParser"))
        self.assertNotIn(b"parse_bytes_ast",a)
        with self.assertRaises(ValueError):runner_source(raw,"recognition","ast")
    def test_positive(self):
        r=geometry(self.d,self.refs)
        self.assertEqual(r,self.d["summary"])
        self.assertEqual(r["successful_parser_calls"],420)
        self.assertEqual(r["configs"]["recognition"]["parse"]["max_successful_guarded_capacity_bytes"],16384)
        self.assertEqual(r["formal_admission"],"hold")
    def mutate(self,fn):
        d=copy.deepcopy(self.d)
        fn(d)
        with self.assertRaises(ValueError):geometry(d,self.refs)
    def test_missing_mode(self):
        self.mutate(lambda d:d["configs"]["baseline"].pop("ast"))
    def test_missing_row(self):
        self.mutate(lambda d:d["configs"]["recognition"]["parse"]["measurements"].pop())
    def test_bad_calibration(self):
        self.mutate(lambda d:d["configs"]["recognition"]["parse"]["calibration"][0].update(undersized_exit=0))
    def test_bad_lower(self):
        self.mutate(lambda d:d["configs"]["recognition"]["parse"]["measurements"][0].update(lower=1))
    def test_bad_capacity(self):
        self.mutate(lambda d:d["configs"]["recognition"]["parse"]["measurements"][0].update(capacity=1))
    def test_bad_semantic(self):
        self.mutate(lambda d:d["configs"]["recognition"]["parse"]["measurements"][0]["broad"][0]["semantic"].update(end=999))
    def test_bad_page(self):
        self.mutate(lambda d:d.update(page_bytes=4097))
if __name__=="__main__":unittest.main()
