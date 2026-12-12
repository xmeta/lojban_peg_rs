import subprocess
import tempfile
import unittest
from pathlib import Path

from test_wasm_resource_probe import fixture
from wasm_resource_probe import assemble, sections
from wasm_stack_access_probe import instrument_access


def with_memory(code):
    original, witness = fixture(code)
    def add_memory(data):
        items = sections(data)
        items.insert(2, (5, b"\x01\x00\x01"))
        return assemble(items)
    return add_memory(original), add_memory(witness)


class AccessTests(unittest.TestCase):
    def execute(self, code, result, count, min_sp, min_access):
        original, witness = with_memory(bytes.fromhex(code))
        probe, top = instrument_access(original, witness)
        self.assertEqual(top, 64)
        with tempfile.TemporaryDirectory() as root:
            a, b = Path(root)/"a.wasm", Path(root)/"b.wasm"
            a.write_bytes(original)
            b.write_bytes(probe)
            js = """
const fs=require("fs"), a=require("node:assert/strict");
(async()=>{
 const x=(await WebAssembly.instantiate(fs.readFileSync(process.argv[1]))).instance.exports;
 const y=(await WebAssembly.instantiate(fs.readFileSync(process.argv[2]))).instance.exports;
 for(let i=0;i<2;i++){
  y.probe_count.value=0n; y.probe_min_sp.value=64; y.probe_min_access.value=64;
  a.equal(x.run(),Number(process.argv[3]));a.equal(y.run(),Number(process.argv[3]));
  a.equal(y.probe_count.value,BigInt(process.argv[4]));
  a.equal(y.probe_min_sp.value,Number(process.argv[5]));
  a.equal(y.probe_min_access.value,Number(process.argv[6]));
  a.equal(y.probe_sp.value,64);
 }
})().catch(e=>{console.error(e);process.exitCode=1});
"""
            subprocess.run(["node","-e",js,str(a),str(b),str(result),str(count),
                            str(min_sp),str(min_access)],check=True)

    def test_red_zone_without_sp_update(self):
        # global.get SP; subtract 16; store 7; return 7
        self.execute("230041106b41073602004107",7,6,64,48)

    def test_load_offset_and_store_value(self):
        # write i32 at 32+4 and read same
        self.execute("412041073602044120280204",7,5,64,36)

    def test_i64_store_and_load(self):
        self.execute("412042073703004120290300a7",7,6,64,32)

    def test_f32_and_f64_store(self):
        self.execute("4120430000803f380200412844000000000000f03f3903004107",7,7,64,32)

    def test_bulk_copy_source_lower_than_dest(self):
        # fill source 16; copy 16 -> 48; read dest
        self.execute("411041074101fc0b00413041104101fc0a000041302d0000",7,10,64,16)

    def test_zero_length_bulk_no_access(self):
        self.execute("410041004100fc0b004107",7,5,64,64)

    def test_witness_mismatch(self):
        a,_=with_memory(bytes.fromhex("4107"))
        _,b=with_memory(bytes.fromhex("4108"))
        with self.assertRaises(ValueError):
            instrument_access(a,b)


if __name__=="__main__":
    unittest.main()
