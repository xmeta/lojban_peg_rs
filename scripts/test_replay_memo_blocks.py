import copy
import hashlib
import json
import unittest

from bench_memo_blocks import BUILD, SOURCES, LAYOUTS, summarize
from replay_memo_blocks import replay
from test_bench_memo_blocks import synthetic


def fixture():
    r,t=synthetic()
    t["binaries"]={n:{"wasm_sha256":"c"*64} for n in LAYOUTS}
    raw=json.dumps(t).encode()
    r.update(schema=1,build=BUILD,revision="a"*40,timing_raw_sha256=hashlib.sha256(raw).hexdigest(),
             provenance=copy.deepcopy(t["provenance"]),same_timing_environment=True,
             sources=dict.fromkeys(SOURCES,"d"*64),
             binaries={n:{"wasm_sha256":"c"*64,"native_sha256":"e"*64} for n in LAYOUTS},
             started_at="2026-12-09T00:01:00+00:00",finished_at="2026-12-09T00:02:00+00:00")
    for b in r["blocks"]:
        b.update(started_at="2026-12-09T00:01:00+00:00",finished_at="2026-12-09T00:01:00+00:00")
    r["summary"]=summarize(r,t)
    return r,raw


class Tests(unittest.TestCase):
    def test_replay(self):
        r,t=fixture()
        self.assertEqual(replay(r,t,verify_git=False)["formal_admission"],"hold")

    def test_environment(self):
        r,t=fixture()
        r["provenance"]["host_binding"]="f"*64
        with self.assertRaises(ValueError):
            replay(r,t,verify_git=False)

    def test_binary(self):
        r,t=fixture()
        r["binaries"]["packed"]["wasm_sha256"]="f"*64
        with self.assertRaises(ValueError):
            replay(r,t,verify_git=False)

    def test_timestamps(self):
        r,t=fixture()
        r["blocks"][1]["started_at"]="2026-12-09T00:00:00+00:00"
        with self.assertRaises(ValueError):
            replay(r,t,verify_git=False)

    def test_summary_tamper(self):
        r,t=fixture()
        r["summary"]["formal_admission"]="approve"
        with self.assertRaises(ValueError):
            replay(r,t,verify_git=False)


if __name__=="__main__":
    unittest.main()
