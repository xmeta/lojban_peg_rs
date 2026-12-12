import subprocess
import tempfile
import unittest
from pathlib import Path

from wasm_resource_probe import assemble, export_bytes, instrument, sections, uleb


def fixture(code):
    # One () -> i32 function, stack global initially 64.
    body = b"\0" + code + b"\x0b"
    parts = [(1, b"\x01\x60\x00\x01\x7f"), (3, b"\x01\x00"),
             (6, b"\x01\x7f\x01\x41\xc0\x00\x0b"),
             (7, export_bytes({"run": (0, 0)})),
             (10, b"\x01" + uleb(len(body)) + body)]
    original = assemble(parts)
    parts[3] = (7, export_bytes({"run": (0, 0), "__stack_pointer": (3, 0)}))
    return original, assemble(parts)


class ProbeTests(unittest.TestCase):
    def check_execution(self, code, expected, count, minimum):
        a, b = fixture(code)
        probe, top = instrument(a, b)
        self.assertEqual(top, 64)
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            (root / "a.wasm").write_bytes(a)
            (root / "b.wasm").write_bytes(probe)
            js = """
const fs=require('fs'), assert=require('node:assert/strict');
(async()=>{
 const a=(await WebAssembly.instantiate(fs.readFileSync(process.argv[1]))).instance.exports;
 const b=(await WebAssembly.instantiate(fs.readFileSync(process.argv[2]))).instance.exports;
 assert.equal(a.run(), Number(process.argv[3]));
 for(let i=0;i<2;i++){
  b.probe_count.value=0n; b.probe_min_sp.value=64;
  assert.equal(b.run(), Number(process.argv[3]));
  assert.equal(b.probe_count.value, BigInt(process.argv[4]));
  assert.equal(b.probe_min_sp.value, Number(process.argv[5]));
  assert.equal(b.probe_sp.value,64);
 }
})().catch(e=>{console.error(e);process.exitCode=1;});
"""
            subprocess.run(["node", "-e", js, str(root/"a.wasm"), str(root/"b.wasm"),
                            str(expected), str(count), str(minimum)], check=True)

    def test_stack_and_count(self):
        self.check_execution(bytes.fromhex("230041106b240041c00024004107"), 7, 7, 48)

    def test_taken_and_skipped_branch(self):
        # i32.const 1, if (result i32), i32.const 7, else i32.const 9, end.
        self.check_execution(bytes.fromhex("4101047f41070541090b"), 7, 3, 64)
        self.check_execution(bytes.fromhex("4100047f41070541090b"), 9, 3, 64)

    def test_branch_skips_opcode(self):
        # block (result i32), const 3, br 0, unreachable, end
        self.check_execution(bytes.fromhex("027f41030c00000b"), 3, 3, 64)

    def test_witness_difference(self):
        a, _ = fixture(bytes.fromhex("4107"))
        _, b = fixture(bytes.fromhex("4108"))
        with self.assertRaises(ValueError):
            instrument(a, b)

    def test_missing_stack_identity(self):
        a, _ = fixture(bytes.fromhex("4107"))
        with self.assertRaises(ValueError):
            instrument(a, a)

    def test_unknown_opcode(self):
        a, b = fixture(bytes.fromhex("fd004107"))
        with self.assertRaises(ValueError):
            instrument(a, b)

    def test_truncated_module(self):
        a, b = fixture(bytes.fromhex("4107"))
        with self.assertRaises(ValueError):
            instrument(a[:-1], b)

    def test_unexpected_imports(self):
        a, b = fixture(bytes.fromhex("4107"))
        pa, pb = sections(a), sections(b)
        pa.insert(1, (2, b"\0"))
        pb.insert(1, (2, b"\0"))
        with self.assertRaises(ValueError):
            instrument(assemble(pa), assemble(pb))


if __name__ == "__main__":
    unittest.main()
