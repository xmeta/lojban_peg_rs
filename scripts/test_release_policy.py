"""Negative controls for the release policy, with no network or publication."""
import os
import pathlib
import tempfile
import unittest
from unittest.mock import patch

from release_policy import (check_tag_target, exact_files, expected_groups, manifest,
                            reject_existing_release, tag_commit, validate_tag, publish)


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
        names = set().union(*expected_groups(tag).values())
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
        self.assertEqual(len(set().union(*groups.values())), 8)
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


if __name__ == "__main__":
    unittest.main()
