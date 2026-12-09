import copy
import json
import unittest
from unittest.mock import patch

from run import NAMES, PROFILE, report
from verify_artifact import digest, verify


class ArtifactTests(unittest.TestCase):
    def test_complete_and_corrupt_artifacts(self):
        revision = "a" * 40
        run_id = "42"
        case = {"id": "simple", "text": "mi klama", "expected": "accept"}
        files = {
            "pins.json": json.dumps({"toolchain": "1.100.0",
                                     "jbotci": {"revision": "b" * 40},
                                     "gencmu": {"revision": "c" * 40}}).encode(),
            "corpus.json": json.dumps({"cases": [case]}).encode(),
            "common.rs": b"common", "run.py": b"runner",
            "peg.rs": b"peg", "jbotci.rs": b"jbotci", "gencmu.rs": b"gencmu",
        }
        pins = json.loads(files["pins.json"])
        libs = {"peg": {"lojban_peg_rs"}, "jbotci": {"jbotci_syntax", "jbotci_morphology"},
                "gencmu": {"gencmu"}}
        raw = {
            "schema": 1,
            "environment": {"github_run_id": run_id, "samples": 40, "replicates": 3,
                            "warmups": 3, "memory_mib": 2048, "timeout_seconds_per_process": 15,
                            "seed": 51, "profile": PROFILE,
                            "rustc": "rustc 1.100.0 (fixture)"},
            "implementations": {
                name: {"revision": revision if name == "peg" else pins[name]["revision"],
                       "adapter_sha256": digest(files[name + ".rs"]),
                       "binary_sha256": "d" * 64, "lock_sha256": "e" * 64,
                       "binary_bytes": 10, "license_sha256": "f" * 64,
                       "library_sha256": {lib: "1" * 64 for lib in libs[name]}}
                for name in NAMES},
            "cases": [dict(case, bytes=8, sha256=digest(b"mi klama"),
                           runs={name: [{"status": "accept", "init_ns": 1,
                                         "samples_ns": [10] * 40, "elapsed_ns": 1000,
                                         "exit_code": 0, "peak_rss_kib": 10, "replica": i}
                                        for i in range(3)] for name in NAMES})],
        }
        for key, name in {"corpus_sha256": "corpus.json", "pins_sha256": "pins.json",
                          "common_sha256": "common.rs", "runner_sha256": "run.py"}.items():
            raw[key] = digest(files[name])

        def read_blob(rev, path):
            self.assertEqual(rev, revision)
            return files[path]

        verify(raw, revision, run_id, read_blob)
        raw['environment']['utc'] = 'fixture'
        with patch('verify_artifact.git_blob', read_blob):
            self.assertIn('| simple |', report(raw))
        mutations = [
            lambda x: x["environment"].update(github_run_id="43"),
            lambda x: x["environment"].update(samples=1),
            lambda x: x.update(corpus_sha256="0" * 64),
            lambda x: x["implementations"]["peg"].update(revision="b" * 40),
            lambda x: x["implementations"]["jbotci"].update(library_sha256={}),
            lambda x: x["cases"][0].update(expected="reject"),
            lambda x: x["cases"][0]["runs"]["peg"].pop(),
            lambda x: x["cases"][0]["runs"]["peg"][1].update(replica=0),
            lambda x: x["cases"][0]["runs"]["peg"][0].update(samples_ns=[10]),
            lambda x: x["cases"][0]["runs"]["peg"][0].update(elapsed_ns=1),
            lambda x: x["cases"][0]["runs"]["peg"][0].update(status="reject"),
            lambda x: x["cases"][0]["runs"]["peg"][1].update(status="reject"),
            lambda x: x["cases"][0]["runs"]["peg"][0].update(status="timeout"),
            lambda x: x["cases"][0]["runs"]["peg"][0].update(exit_code=1),
        ]
        for index, mutate in enumerate(mutations):
            with self.subTest(index=index):
                corrupt = copy.deepcopy(raw)
                mutate(corrupt)
                with self.assertRaises(ValueError):
                    verify(corrupt, revision, run_id, read_blob)
                if index != 0 and index != 1:
                    with patch('verify_artifact.git_blob', read_blob), self.assertRaises((ValueError, AssertionError)):
                        report(corrupt)


if __name__ == "__main__":
    unittest.main()
