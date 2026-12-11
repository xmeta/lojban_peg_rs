import copy
import json
import subprocess
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch
from build_experimental_variants import (ROOT, PATHS, PROFILES, TARGETS, DRIVERS, recognition_cli,
    host_target, filename, build_recipe, source_inputs, transform, command)
from verify_experimental_variants import verify_metadata, verify_files, sha

class Tests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.m=json.loads((ROOT/"benchmarks/memo-layouts-20261209/post-pr62/variant-pilot-f684705.json").read_bytes())
    def test_metadata(self):
        self.assertEqual(verify_metadata(self.m),self.m)
    def test_fixed_schema2_linux_manifest(self):
        m=json.loads((ROOT/"benchmarks/memo-layouts-20261209/post-pr62/variant-pilot-e9d9d8c.json").read_bytes())
        self.assertEqual(m["revision"],"e9d9d8c33550c810ff32c5c85814b9453be71a1f")
        self.assertEqual(m["target"],"x86_64-unknown-linux-gnu")
        self.assertEqual(verify_metadata(m),m)
    def test_recognition_cli(self):
        src=recognition_cli(subprocess.check_output(["git","show","HEAD:src/main.rs"],cwd=ROOT))
        self.assertNotIn(b"parse_bytes_ast",src)
        self.assertIn(b"AST unsupported",src)
        self.assertIn(b"process::exit(2)",src)
    def reject(self,fn):
        m=copy.deepcopy(self.m);fn(m)
        with self.assertRaises(ValueError):verify_metadata(m)
    def test_publication_rejected(self):
        self.reject(lambda m:m.update(official_release=True))
    def test_approved_status_rejected(self):
        self.reject(lambda m:m.update(status="APPROVED"))
    def test_missing_profile(self):
        self.reject(lambda m:m["artifacts"].pop("recognition"))
    def test_wrong_feature(self):
        self.reject(lambda m:m["artifacts"]["compact"].update(features=""))
    def test_bad_source(self):
        self.reject(lambda m:m["artifacts"]["recognition"]["source_sha256"].update({"src/main.rs":"0"*64}))
    def test_wrong_ast_exit(self):
        self.reject(lambda m:m["artifacts"]["recognition"]["smoke"]["ast"].update(exit=0))
    def test_inconsistent_output(self):
        self.reject(lambda m:m["artifacts"]["recognition"]["smoke"]["valid"].update(stdout="VALID wrong"))
    def v2(self,target):
        # Synthetic metadata based on an actual fixed Git revision. No claim
        # that cross-platform fixture binaries were built or run.
        rev=command("git","rev-parse","HEAD")
        def blob(k):return subprocess.check_output(["git","show",rev+":"+k],cwd=ROOT)
        m=copy.deepcopy(self.m)
        m.update(schema=2,revision=rev,target=target,platform=TARGETS[target],
                 toolchain="rustc fixture\nhost: "+target,
                 drivers={k:sha(blob(k)) for k in DRIVERS})
        original=source_inputs(rev,blob)
        for n,(features,light,_) in PROFILES.items():
            src=dict(original)
            if light:
                src.update(transform({k:original[k] for k in PATHS}))
                src["src/main.rs"]=recognition_cli(original["src/main.rs"])
            m["artifacts"][n].update(filename=filename(n,target),build=build_recipe(features,target),
                source_sha256={k:sha(v) for k,v in src.items()})
        return m
    def test_all_target_metadata(self):
        for target in TARGETS:
            with self.subTest(target=target):
                m=self.v2(target)
                self.assertEqual(verify_metadata(m),m)
                self.assertEqual(m["artifacts"]["standard"]["filename"].endswith(".exe"),
                                 target.endswith("-msvc"))
    def test_target_rejects_mismatch(self):
        m=self.v2("x86_64-pc-windows-msvc")
        m["platform"]="linux-x86_64"
        with self.assertRaises(ValueError):verify_metadata(m)
        m["platform"]="windows-x86_64"
        m["target"]="x86_64-unknown-linux-gnu"
        with self.assertRaises(ValueError):verify_metadata(m)
    def test_target_rejects_bad_host(self):
        for raw in ("", "host: wasm32-unknown-unknown", "host: x86_64-unknown-linux-gnu\nhost: x86_64-unknown-linux-gnu"):
            with self.assertRaises(ValueError):host_target(raw)
    def test_wrong_target_recipe(self):
        m=self.v2("x86_64-pc-windows-msvc")
        m["artifacts"]["compact"]["build"]=build_recipe(PROFILES["compact"][0],"x86_64-unknown-linux-gnu")
        with self.assertRaises(ValueError):verify_metadata(m)
    def test_wrong_extension(self):
        m=self.v2("x86_64-pc-windows-msvc")
        m["artifacts"]["recognition"]["filename"]=m["artifacts"]["recognition"]["filename"][:-4]
        with self.assertRaises(ValueError):verify_metadata(m)
    def test_missing_cargo_input(self):
        m=self.v2("x86_64-unknown-linux-gnu")
        del m["artifacts"]["standard"]["source_sha256"]["Cargo.lock"]
        with self.assertRaises(ValueError):verify_metadata(m)
    def test_transitive_driver_hash(self):
        m=self.v2("x86_64-unknown-linux-gnu")
        m["drivers"]["scripts/bench_parser.py"]="0"*64
        with self.assertRaises(ValueError):verify_metadata(m)
    def test_foreign_smoke_rejected(self):
        m=self.v2("x86_64-pc-windows-msvc")
        with tempfile.TemporaryDirectory() as tmp:
            folder=Path(tmp)
            (folder/"manifest.json").write_text("{}")
            for n,a in m["artifacts"].items():
                (folder/a["filename"]).write_bytes(n.encode())
            with patch("verify_experimental_variants.command",return_value="host: x86_64-unknown-linux-gnu"):
                with self.assertRaisesRegex(ValueError,"matching native host"):
                    verify_files(m,folder,run_smoke=True)
    def test_live_smoke_mismatch(self):
        target=host_target(command("rustc","+stable","-vV"))
        m=self.v2(target)
        with tempfile.TemporaryDirectory() as tmp:
            folder=Path(tmp)
            (folder/"manifest.json").write_text("{}")
            for n,a in m["artifacts"].items():
                data=n.encode()
                a.update(bytes=len(data),sha256=sha(data))
                p=folder/a["filename"];p.write_bytes(data);p.chmod(0o755)
            with patch("verify_experimental_variants.smoke",return_value={}):
                with self.assertRaisesRegex(ValueError,"smoke mismatch"):
                    verify_files(m,folder,run_smoke=True)
    def test_files(self):
        m=copy.deepcopy(self.m)
        with tempfile.TemporaryDirectory() as tmp:
            folder=Path(tmp)
            (folder/"manifest.json").write_text("{}")
            # Synthetic byte fixtures: test file verification, not a compiler run.
            for n,a in m["artifacts"].items():
                data=n.encode();a.update(bytes=len(data),sha256=sha(data))
                p=folder/a["filename"];p.write_bytes(data);p.chmod(0o755)
            self.assertEqual(verify_files(m,folder),m)
            p.write_bytes(b"tampered")
            with self.assertRaises(ValueError):verify_files(m,folder)
if __name__=="__main__":unittest.main()
