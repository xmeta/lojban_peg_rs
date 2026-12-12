#!/usr/bin/env python3
"""Recognition registry and local candidate manifest fail-closed tests."""
import copy
import json
from pathlib import Path
import tempfile
import unittest

from current_recognition_status import (ROOT, ARCHIVE, EVIDENCE, BOUNDARY_FILE,
                                        BOUNDARY_SHA, status, load_evidence, load_boundaries)
from verify_hosted_recognition_practical import HASHES as HOSTED_HASHES
from build_recognition_candidates import (DRIVERS, EXPECTED_SMOKE, PROFILES, filename,
                                         recipe, verify_files, verify_metadata)
from bench_direct_recognition import blob, sha


class Tests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.s=status()
        rev=cls.s["head"]
        target="x86_64-unknown-linux-gnu"
        cls.m={"schema":1,"revision":rev,"target":target,"toolchain":"host: "+target,
               "cargo":"fixture","status":"HOLD","official_release":False,
               "source_sha256":cls.s["production_sha256"],"evidence":cls.s["evidence"],
               "drivers":{p:sha(blob(rev,p)) for p in DRIVERS},"artifacts":{}}
        for n,(feature,cap) in PROFILES.items():
            raw=n.encode()
            cls.m["artifacts"][n]={"filename":filename(n,target),"sha256":sha(raw),"bytes":len(raw),
                                  "features":feature,"memo_bytes":cap,"capability":"recognition-only",
                                  "build":recipe(n,target),"smoke":EXPECTED_SMOKE}

    def test_status(self):
        self.assertEqual(len(self.s["candidates"]),13)
        self.assertEqual({n for n,v in self.s["candidates"].items() if v["state"]=="REJECTED"},
                         {"recognition-6k","recognition-3k","recognition-1536","recognition-768",
                          "recognition-zero","recognition-1536-skip"})
        self.assertEqual({n for n,v in self.s["candidates"].items() if v["local_pilot_allowed"]},set(PROFILES))
        self.assertFalse(self.s["official_release_allowed"])
        self.assertFalse(self.s["formal_admission"])
        self.assertEqual(self.s["confirmed_frontier"],[])
        self.assertIsNone(self.s["selected_default"])

    def test_scoped_evidence_does_not_admit(self):
        boundary = self.s["local_boundary_observations"]
        replica = self.s["hosted_practical_observations"]
        self.assertEqual(boundary["status"], "REPORTED_LOCAL_FINITE_TESTS")
        self.assertFalse(boundary["independent_acceptance"])
        self.assertEqual(set(boundary["results"]), {"12k", "bitmap", "epoch"})
        self.assertEqual(self.s["evidence"]["boundaries"]["sha256"], BOUNDARY_SHA)
        self.assertEqual(self.s["evidence"]["hosted-practical"]["sha256"], HOSTED_HASHES["artifact.zip"])
        self.assertTrue(replica["different_reported_cpu"])
        self.assertEqual(replica["formal_admission"], "HOLD")
        self.assertFalse(replica["independent_review"])
        self.assertEqual(replica["confirmed_frontier"], [])
        self.assertIn("cross_host_performance_acceptance_beyond_scoped_practical_screen",
                      self.s["missing_admission_evidence"])
        self.assertFalse(self.s["formal_admission"])
        self.assertIsNone(self.s["owner_guard"])

    def test_boundary_tamper(self):
        with tempfile.TemporaryDirectory() as tmp:
            (Path(tmp)/BOUNDARY_FILE).write_bytes(b"{}")
            with self.assertRaisesRegex(ValueError, "fixed boundary evidence hash"):
                load_boundaries(Path(tmp), self.s["production_sha256"])

    def test_boundary_wrong_source(self):
        with self.assertRaisesRegex(ValueError, "boundary evidence source or scope"):
            load_boundaries(ARCHIVE, {})

    def test_bad_evidence(self):
        with tempfile.TemporaryDirectory() as tmp:
            name=next(iter(EVIDENCE.values()))[0]
            (Path(tmp)/name).write_bytes(b"bad")
            with self.assertRaisesRegex(ValueError,"fixed evidence hash"):
                load_evidence(Path(tmp))

    def reject(self, mutate):
        m=copy.deepcopy(self.m)
        mutate(m)
        with self.assertRaises(ValueError):
            verify_metadata(m,self.s)

    def test_metadata(self):
        verify_metadata(self.m,self.s)

    def test_release_refused(self):
        self.reject(lambda m:m.update(official_release=True))

    def test_status_refused(self):
        self.reject(lambda m:m.update(status="ACCEPTED"))

    def test_missing_candidate(self):
        self.reject(lambda m:m["artifacts"].pop("recognition-12k"))

    def test_bad_features(self):
        self.reject(lambda m:m["artifacts"]["recognition-key-bitmap"].update(features="memo-3k"))

    def test_bad_name(self):
        self.reject(lambda m:m["artifacts"]["recognition-12k"].update(filename="../lojban-parse"))

    def test_bad_source(self):
        self.reject(lambda m:m["source_sha256"].pop("Cargo.toml"))

    def test_wrong_revision(self):
        self.reject(lambda m:m.update(revision="0"*40))

    def test_bad_ast(self):
        self.reject(lambda m:m["artifacts"]["recognition-12k"]["smoke"]["ast"].update(exit=0))

    def test_files(self):
        with tempfile.TemporaryDirectory() as tmp:
            folder=Path(tmp)
            (folder/"manifest.json").write_text(json.dumps(self.m))
            for n,a in self.m["artifacts"].items():
                p=folder/a["filename"]
                p.write_bytes(n.encode())
                p.chmod(0o755)
            verify_files(self.m,folder,self.s)
            p=folder/self.m["artifacts"]["recognition-12k"]["filename"]
            p.write_bytes(b"tampered")
            with self.assertRaisesRegex(ValueError,"bad artifact digest"):
                verify_files(self.m,folder,self.s)

    def test_unexpected_file(self):
        with tempfile.TemporaryDirectory() as tmp:
            with self.assertRaisesRegex(ValueError,"unexpected output"):
                verify_files(self.m,Path(tmp),self.s)


if __name__=="__main__":
    unittest.main()
