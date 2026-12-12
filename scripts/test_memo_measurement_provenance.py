import copy
import unittest

from memo_measurement_provenance import BUILD, FILES, require_same, validate_provenance


def fixture():
    return {"schema": 2, "nonce": "a"*32, "host_binding": "b"*64,
            "platform": "Linux-test", "architecture": "x86_64", "cpu_model": "test CPU",
            "cpu": 0, "cpu_flags_sha256": "c"*64, "rust": "rustc test",
            "cargo": "cargo test", "node": "node test", "python": "3.test",
            "build": copy.deepcopy(BUILD),
            "cargo_config_sha256": {"config": None, "config.toml": None},
            "files": dict.fromkeys(FILES, "d"*64)}


class ProvenanceTests(unittest.TestCase):
    def test_identical(self):
        require_same(fixture(), fixture())

    def test_host_and_boot(self):
        a = fixture()
        b = fixture()
        b["host_binding"] = "e"*64
        with self.assertRaises(ValueError):
            require_same(a, b)

    def test_cpu_platform_arch_toolchain(self):
        for key in ("platform", "architecture", "cpu_model", "rust", "cargo", "node", "python"):
            with self.subTest(key=key), self.assertRaises(ValueError):
                b = fixture()
                b[key] += " other"
                require_same(fixture(), b)

    def test_cpu_and_flags(self):
        for key, value in (("cpu", 1), ("cpu_flags_sha256", "e"*64)):
            with self.subTest(key=key), self.assertRaises(ValueError):
                b = fixture()
                b[key] = value
                require_same(fixture(), b)

    def test_each_file(self):
        for name in FILES:
            with self.subTest(name=name), self.assertRaises(ValueError):
                b = fixture()
                b["files"][name] = "e"*64
                require_same(fixture(), b)

    def test_build_config(self):
        b = fixture()
        b["cargo_config_sha256"]["config"] = "e"*64
        with self.assertRaises(ValueError):
            require_same(fixture(), b)

    def test_flags(self):
        b = fixture()
        b["build"]["cargo"].append("--features")
        with self.assertRaises(ValueError):
            validate_provenance(b)

    def test_missing_field(self):
        for name in fixture():
            with self.subTest(name=name), self.assertRaises(ValueError):
                b = fixture()
                del b[name]
                validate_provenance(b)

    def test_nonce(self):
        b = fixture()
        b["nonce"] = "f"*32
        with self.assertRaises(ValueError):
            require_same(fixture(), b)


if __name__ == "__main__":
    unittest.main()
