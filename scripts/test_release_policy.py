"""Negative controls for the release policy, with no network or publication."""
import json
import os
import pathlib
import re
import tarfile
import tempfile
import unittest
import zipfile
from unittest.mock import patch

from release_policy import (RUST_TOOLCHAIN, buildinfo_name, check_tag_target, exact_files, expected_groups,
                            manifest, merge_buildinfo, reject_existing_release, release_names,
                            sha256, tag_commit, validate_tag, publish, write_archive)


class ReleasePolicyTests(unittest.TestCase):
    def test_tag(self):
        self.assertEqual(validate_tag("v1.1.0", "1.1.0"), "v1.1.0")
        for tag in ("v1.1.1", "v01.1.0", "v1.1.0\n", "v1.1.0;echo x",
                    "v1.1.0'$(echo x)", "-v1.1.0", "v1.1.0/extra"):
            with self.subTest(tag=tag), self.assertRaises(ValueError):
                validate_tag(tag, "1.1.0")

    def test_target_mismatch(self):
        check_tag_target("a", "a")
        check_tag_target(None, "a", allow_missing=True)
        for actual in ("b", None):
            with self.assertRaises(ValueError):
                check_tag_target(actual, "a")

    def test_annotated_and_missing_tag(self):
        with patch("release_policy.api", side_effect=[
            [{"ref": "refs/tags/v1.1.0", "object": {"type": "tag", "sha": "t"}}],
            {"object": {"type": "commit", "sha": "a"}},
        ]):
            self.assertEqual(tag_commit("v1.1.0"), "a")
        with patch("release_policy.api", return_value=[]):
            self.assertIsNone(tag_commit("v1.1.0"))
        with patch("release_policy.api", side_effect=RuntimeError("API failure")):
            with self.assertRaises(RuntimeError):
                tag_commit("v1.1.0")

    def test_existing_release_never_overwritten(self):
        reject_existing_release([{"tag_name": "v1.0.0"}], "v1.1.0")
        for draft in (True, False):
            with self.assertRaises(ValueError):
                reject_existing_release([{"tag_name": "v1.1.0", "draft": draft}], "v1.1.0")

    def test_publish_fails_closed_before_release_creation(self):
        tag = "v1.1.0"
        sha = "a" * 40
        names = release_names(tag)
        with tempfile.TemporaryDirectory() as temp:
            root = pathlib.Path(temp)
            dist = root / "dist"
            dist.mkdir()
            for name in names:
                (dist / name).write_bytes(b"fixture")
            (dist / "SHA256SUMS.txt").write_text(manifest(dist, names), encoding="ascii")
            with patch("release_policy.Path", side_effect=lambda p: root / p), \
                 patch("release_policy.checkout_sha", return_value=sha), \
                 patch("release_policy.package_version", return_value="1.1.0"), \
                 patch.dict(os.environ, {"BUILD_SHA": sha, "TAG": tag, "EVENT": "push"}), \
                 patch("release_policy.subprocess.run") as command:
                with patch("release_policy.api", return_value=[[{"tag_name": tag}]]), \
                     patch("release_policy.tag_commit", return_value=sha):
                    with self.assertRaisesRegex(ValueError, "already exists"):
                        publish()
                with patch("release_policy.api", return_value=[[]]), \
                     patch("release_policy.tag_commit", return_value="b" * 40):
                    with self.assertRaisesRegex(ValueError, "does not point"):
                        publish()
                (dist / next(iter(names))).write_bytes(b"tampered")
                with self.assertRaisesRegex(ValueError, "checksum manifest mismatch"):
                    publish()
                command.assert_not_called()

    def test_exact_artifact_set_and_checksum(self):
        groups = expected_groups("v1.1.0")
        self.assertEqual(len(groups), 5)
        self.assertEqual(len(set().union(*groups.values())), 13)
        self.assertTrue(all(buildinfo_name(g) in names for g, names in groups.items()))
        released = release_names("v1.1.0")
        self.assertEqual(len(released), 9)
        self.assertIn("BUILD_INFO.json", released)
        self.assertFalse(any(n.startswith("buildinfo-") for n in released))
        self.assertLessEqual({"LICENSE", "THIRD_PARTY_NOTICES.md"}, groups["wasm-artifacts"])
        with tempfile.TemporaryDirectory() as temp:
            root = pathlib.Path(temp)
            (root / "a").write_bytes(b"abc")
            exact_files(root, {"a"})
            self.assertEqual(manifest(root, {"a"}),
                             "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad  a\n")
            with self.assertRaises(ValueError):
                exact_files(root, {"a", "b"})
            (root / "extra").write_bytes(b"x")
            with self.assertRaises(ValueError):
                exact_files(root, {"a"})


    def test_workflow_pins(self):
        workflow = (pathlib.Path(__file__).resolve().parents[1] /
                    ".github/workflows/release.yml").read_text(encoding="utf-8")
        self.assertIn(f"RUST_TOOLCHAIN: '{RUST_TOOLCHAIN}'", workflow)
        self.assertNotIn("+stable", workflow)
        uses = re.findall(r"uses:\s*(\S+)", workflow)
        self.assertTrue(uses)
        for use in uses:
            with self.subTest(use=use):
                self.assertRegex(use, r"^[\w.-]+/[\w.-]+@[0-9a-f]{40}$")

    def test_archives_do_not_depend_on_file_times(self):
        epoch = 1_700_000_000
        with tempfile.TemporaryDirectory() as temp:
            root = pathlib.Path(temp)
            paths = {"tool": root / "tool", "README.md": root / "README.md"}
            for path in paths.values():
                path.write_bytes(b"content of " + path.name.encode())
            for suffix in (".tar.gz", ".zip"):
                outputs = []
                for mtime in (1_000_000_000, 1_600_000_000):
                    for path in paths.values():
                        os.utime(path, (mtime, mtime))
                    archive = root / f"a{mtime}{suffix}"
                    write_archive(archive, "stem", paths, executable="tool", epoch=epoch)
                    outputs.append(archive.read_bytes())
                self.assertEqual(outputs[0], outputs[1], suffix)
            with tarfile.open(root / "a1000000000.tar.gz") as t:
                members = {m.name: m for m in t.getmembers()}
                self.assertEqual(set(members), {"stem/tool", "stem/README.md"})
                self.assertTrue(all(m.mtime == epoch and m.uid == 0 and m.uname == ""
                                    for m in members.values()))
                self.assertEqual(members["stem/tool"].mode, 0o755)
                self.assertEqual(members["stem/README.md"].mode, 0o644)
            with zipfile.ZipFile(root / "a1000000000.zip") as z:
                self.assertEqual(z.read("stem/tool"), b"content of tool")

    def test_build_records_are_checked_against_artifacts(self):
        tag, sha = "v1.1.0", "a" * 40
        groups = expected_groups(tag)
        with tempfile.TemporaryDirectory() as temp:
            root = pathlib.Path(temp)
            incoming = root / "incoming"
            for name in ("LICENSE", "THIRD_PARTY_NOTICES.md"):
                (root / name).write_bytes(b"notice " + name.encode())
            for group, names in groups.items():
                (incoming / group).mkdir(parents=True)
                files = {}
                for name in names - {buildinfo_name(group)}:
                    path = incoming / group / name
                    path.write_bytes((root / name).read_bytes() if (root / name).exists()
                                     else b"artifact " + name.encode())
                    files[name] = sha256(path)
                (incoming / group / buildinfo_name(group)).write_text(json.dumps(
                    {"group": group, "tag": tag, "sha": sha, "files": files}), encoding="utf-8")
            cwd = os.getcwd()
            os.chdir(root)
            try:
                (root / "Cargo.lock").write_bytes(b"lock")
                (root / "Cargo.toml").write_bytes(b"[profile.release]\nlto = true\n")
                info = merge_buildinfo(tag, sha, incoming, groups)
                self.assertEqual(set(info["jobs"]), set(groups))
                self.assertEqual(info["build"]["profiles"], {"release": {"lto": True}})
                with self.assertRaisesRegex(ValueError, "does not match the release"):
                    merge_buildinfo(tag, "b" * 40, incoming, groups)
                (root / "LICENSE").write_bytes(b"changed")
                with self.assertRaisesRegex(ValueError, "license notices differ"):
                    merge_buildinfo(tag, sha, incoming, groups)
                group = "cli-x86_64-unknown-linux-gnu"
                artifact = next(iter(groups[group] - {buildinfo_name(group)}))
                (incoming / group / artifact).write_bytes(b"tampered")
                with self.assertRaisesRegex(ValueError, "hashes differ"):
                    merge_buildinfo(tag, sha, incoming, groups)
            finally:
                os.chdir(cwd)


if __name__ == "__main__":
    unittest.main()
