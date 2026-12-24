"""Negative controls for the release policy, with no network or publication."""
import hashlib
import json
import os
import pathlib
import re
import tarfile
import tempfile
import unittest
import zipfile
from unittest.mock import patch

from release_policy import (RUST_TOOLCHAIN, buildinfo_name, byte_difference, check_tag_target, exact_files, expected_groups,
                            manifest, merge_buildinfo, rebuild_targets, reject_existing_release,
                            release_names, released_bytes, sha256, tag_commit, validate_tag, publish, write_archive)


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

    def test_workflow_rebuild_pairs(self):
        """The pairs release.yml passes to buildinfo come from two builds."""
        import release_policy
        workflow = (pathlib.Path(__file__).resolve().parents[1] /
                    ".github/workflows/release.yml").read_text(encoding="utf-8")
        calls = re.findall(r"release_policy\.py buildinfo (\S+) \S+ \\\n((?:.*\\\n)*.*)\n", workflow)
        self.assertEqual([group.strip('"') for group, _ in calls], ["wasm-artifacts", "cli-$TARGET"])
        for (group, rest), count in zip(calls, (2, 1)):
            paths = [p.strip('"') for p in rest.replace("\\\n", " ").split()]
            self.assertEqual(len(paths), 2 * count, group)
            for artifact, rebuilt in zip(paths[::2], paths[1::2]):
                with self.subTest(rebuilt=rebuilt):
                    release_policy.check_rebuild_paths(artifact, rebuilt)
        builds = re.findall(r'cargo \+"\$RUST_TOOLCHAIN" build .*--target-dir (\S+)', workflow)
        self.assertEqual(builds, [release_policy.REBUILD_DIR] * 3)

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

    @staticmethod
    def binary(root, group):
        path = root / f"bin-{group}"
        path.write_bytes(b"binary for " + group.encode())
        return path

    @staticmethod
    def write_record(incoming, group, record):
        (incoming / group / buildinfo_name(group)).write_text(json.dumps(record), encoding="utf-8")

    def test_build_records_are_checked_against_artifacts(self):
        tag, sha = "v1.1.0", "a" * 40
        groups = expected_groups(tag)
        with tempfile.TemporaryDirectory() as temp:
            root = pathlib.Path(temp)
            incoming = root / "incoming"
            for name in ("LICENSE", "THIRD_PARTY_NOTICES.md"):
                (root / name).write_bytes(b"notice " + name.encode())
            records = {}
            for group, names in groups.items():
                (incoming / group).mkdir(parents=True)
                files = {}
                targets = rebuild_targets(tag, group)
                for name in names - {buildinfo_name(group)}:
                    path = incoming / group / name
                    if targets.get(name):
                        member = targets[name]
                        write_archive(path, member.split("/")[0],
                                      {member.split("/")[1]: self.binary(root, group)},
                                      executable=member.split("/")[1], epoch=315532800)
                    else:
                        path.write_bytes((root / name).read_bytes() if (root / name).exists()
                                         else b"artifact " + name.encode())
                    files[name] = sha256(path)
                rebuilds = []
                for name, member in targets.items():
                    first = hashlib.sha256(released_bytes(incoming / group / name, member)).hexdigest()
                    rebuilds.append({"released": name, "member": member, "sha256": first,
                                     "rebuilt_sha256": first, "identical": True,
                                     "difference": None})
                records[group] = {"group": group, "tag": tag, "sha": sha, "files": files,
                                  "tools": {"rustc": f"rustc {RUST_TOOLCHAIN}\nrelease: {RUST_TOOLCHAIN}"},
                                  "same_runner_rebuild": rebuilds}
                self.write_record(incoming, group, records[group])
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
                (root / "LICENSE").write_bytes(b"notice LICENSE")
                merge_buildinfo(tag, sha, incoming, groups)
                # Negative controls for the rebuild record of each kind of group.
                other = "0" * 64
                for group in ("wasm-artifacts", "cli-x86_64-unknown-linux-gnu",
                              "cli-x86_64-pc-windows-msvc"):
                    good = records[group]
                    entry = good["same_runner_rebuild"][0]
                    bad_records = {
                        "empty": dict(good, same_runner_rebuild=[]),
                        "missing": dict(good, same_runner_rebuild=good["same_runner_rebuild"][1:])
                                   if len(good["same_runner_rebuild"]) > 1 else
                                   dict(good, same_runner_rebuild=[dict(entry, released="other")]),
                        "duplicated": dict(good, same_runner_rebuild=good["same_runner_rebuild"] + [entry]),
                        "unrelated hash": dict(good, same_runner_rebuild=[dict(entry, sha256=other)] +
                                                good["same_runner_rebuild"][1:]),
                        "identical flipped": dict(good, same_runner_rebuild=[dict(entry, identical=False)] +
                                                   good["same_runner_rebuild"][1:]),
                        "different but identical": dict(good, same_runner_rebuild=[
                            dict(entry, rebuilt_sha256=other)] + good["same_runner_rebuild"][1:]),
                        "malformed rebuilt hash": dict(good, same_runner_rebuild=[
                            dict(entry, rebuilt_sha256="xyz")] + good["same_runner_rebuild"][1:]),
                        "wrong member": dict(good, same_runner_rebuild=[dict(entry, member="x/y")] +
                                             good["same_runner_rebuild"][1:]),
                        "wrong toolchain": dict(good, tools={"rustc": "release: 1.0.0"}),
                        "no tools": {k: v for k, v in good.items() if k != "tools"},
                        "tools not an object": dict(good, tools="release: " + RUST_TOOLCHAIN),
                        "rebuilds not a list": dict(good, same_runner_rebuild="x"),
                        "rebuild not an object": dict(good, same_runner_rebuild=[None] +
                                                      good["same_runner_rebuild"][1:]),
                        "released not a string": dict(good, same_runner_rebuild=[dict(entry, released=1)] +
                                                      good["same_runner_rebuild"][1:]),
                        "extra non-object": dict(good, same_runner_rebuild=good["same_runner_rebuild"] + [None]),
                    }
                    for label, bad in bad_records.items():
                        with self.subTest(group=group, control=label):
                            self.write_record(incoming, group, bad)
                            with self.assertRaises(ValueError):
                                merge_buildinfo(tag, sha, incoming, groups)
                    self.write_record(incoming, group, good)
                    merge_buildinfo(tag, sha, incoming, groups)
                # A rebuild that differs is recorded as such and still accepted.
                group = "wasm-artifacts"
                entry = records[group]["same_runner_rebuild"][0]
                self.write_record(incoming, group, dict(records[group], same_runner_rebuild=[
                    dict(entry, rebuilt_sha256=other, identical=False,
                         difference=byte_difference(b"a", b"b"))] +
                    records[group]["same_runner_rebuild"][1:]))
                merge_buildinfo(tag, sha, incoming, groups)
                # The difference must be recorded exactly when the hashes differ.
                absent = {k: v for k, v in entry.items() if k != "difference"}
                for bad in (dict(entry, rebuilt_sha256=other, identical=False), absent,
                            dict(entry, difference=byte_difference(b"a", b"b"))):
                    self.write_record(incoming, group, dict(records[group], same_runner_rebuild=[bad] +
                                                            records[group]["same_runner_rebuild"][1:]))
                    with self.assertRaisesRegex(ValueError, "difference is not recorded"):
                        merge_buildinfo(tag, sha, incoming, groups)
                self.write_record(incoming, group, records[group])
                group = "cli-x86_64-unknown-linux-gnu"
                artifact = next(iter(groups[group] - {buildinfo_name(group)}))
                (incoming / group / artifact).write_bytes(b"tampered")
                with self.assertRaisesRegex(ValueError, "hashes differ"):
                    merge_buildinfo(tag, sha, incoming, groups)
            finally:
                os.chdir(cwd)

    def test_byte_difference(self):
        import release_policy
        self.assertIsNone(byte_difference(b"same", b"same"))
        gap = release_policy.DIFF_GAP
        first = bytes(100)
        second = bytearray(first)
        second[3] = 1
        second[4 + gap] = 2  # `gap` equal bytes after the first difference: same range
        second[6 + 2 * gap] = 3  # one more than that: a new range
        found = byte_difference(first, bytes(second))
        self.assertEqual((found["sizes"], found["differing_bytes"], found["range_count"]), ([100, 100], 3, 2))
        self.assertEqual([(r["offset"], r["length"]) for r in found["ranges"]],
                         [(3, gap + 2), (6 + 2 * gap, 1)])
        self.assertEqual(found["ranges"][1], {"offset": 6 + 2 * gap, "length": 1, "first": "00", "rebuilt": "03"})
        # A longer build with the same start differs even with no differing common byte.
        self.assertEqual(byte_difference(b"ab", b"abc"),
                         {"sizes": [2, 3], "differing_bytes": 0, "range_count": 0, "ranges": []})
        # The listing is bounded, the counts are not.
        step = gap + 2
        many = bytearray(step * 100)
        many[::step] = b"\x01" * 100
        found = byte_difference(bytes(len(many)), bytes(many))
        self.assertEqual((found["range_count"], len(found["ranges"])), (100, release_policy.DIFF_RANGES))
        found = byte_difference(bytes(1000), b"\x01" * 1000)
        self.assertEqual((found["ranges"][0]["length"], len(found["ranges"][0]["first"])),
                         (1000, 2 * release_policy.DIFF_BYTES))

    def test_buildinfo_binds_rebuild_pairs_to_released_files(self):
        import release_policy
        tag, sha = "v1.1.0", "a" * 40
        env = {"TAG": tag, "BUILD_SHA": sha, "RUST_TOOLCHAIN": RUST_TOOLCHAIN}
        rustc = f"rustc {RUST_TOOLCHAIN}\nrelease: {RUST_TOOLCHAIN}"
        with tempfile.TemporaryDirectory() as temp, patch.dict(os.environ, env), \
                patch.object(release_policy, "checkout_sha", return_value=sha), \
                patch.object(release_policy, "package_version", return_value="1.1.0"), \
                patch.object(release_policy, "command_output", return_value=rustc):
            root = pathlib.Path(temp)
            for group in ("wasm-artifacts", "cli-x86_64-pc-windows-msvc"):
                out = root / group
                out.mkdir()
                for build in ("target", "target-rebuild"):
                    (root / build).mkdir(exist_ok=True)
                pairs = []
                targets = rebuild_targets(tag, group)
                for name in expected_groups(tag)[group] - {buildinfo_name(group)}:
                    built = root / "target" / name
                    built.write_bytes(b"built " + name.encode())
                    rebuilt = root / "target-rebuild" / name
                    rebuilt.write_bytes(built.read_bytes())
                    if name in targets and targets[name]:
                        stem, exe = targets[name].split("/")
                        write_archive(out / name, stem, {exe: built}, executable=exe, epoch=315532800)
                    else:
                        (out / name).write_bytes(built.read_bytes())
                    if name in targets:
                        pairs.append((built, rebuilt))
                release_policy.buildinfo(group, out, list(reversed(pairs)))
                info = json.loads((out / buildinfo_name(group)).read_text(encoding="utf-8"))
                release_policy.check_rebuilds(tag, group, info, out)
                self.assertTrue(all(r["identical"] for r in info["same_runner_rebuild"]))
                (out / buildinfo_name(group)).unlink()
                # A rebuild that differs is recorded with the place of the difference.
                same = pairs[0][1].read_bytes()
                pairs[0][1].write_bytes(b"B" + same[1:])
                release_policy.buildinfo(group, out, pairs)
                info = json.loads((out / buildinfo_name(group)).read_text(encoding="utf-8"))
                release_policy.check_rebuilds(tag, group, info, out)
                self.assertEqual(info["same_runner_rebuild"][0]["difference"]["ranges"],
                                 [{"offset": 0, "length": 1, "first": b"b".hex(), "rebuilt": b"B".hex()}])
                pairs[0][1].write_bytes(same)
                (out / buildinfo_name(group)).unlink()
                with self.assertRaisesRegex(ValueError, "one rebuild pair"):
                    release_policy.buildinfo(group, out, pairs[1:] if len(pairs) > 1 else [])
                stray = [root / build / f"stray-{group}" for build in ("target", "target-rebuild")]
                for path in stray:
                    path.write_bytes(b"not released")
                with self.assertRaisesRegex(ValueError, "not a released build"):
                    release_policy.buildinfo(group, out, [stray] + pairs[1:])
                built, rebuilt = pairs[0]
                copy = root / f"copy-{group}"
                copy.write_bytes(built.read_bytes())
                for bad in ((built, built), (rebuilt, rebuilt), (rebuilt, built), (built, copy),
                            (built, stray[1])):
                    with self.subTest(group=group, pair=bad), \
                            self.assertRaisesRegex(ValueError, "counterpart"):
                        release_policy.buildinfo(group, out, [bad] + pairs[1:])


if __name__ == "__main__":
    unittest.main()
