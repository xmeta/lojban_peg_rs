"""Compare production suffix-DP timings and diagnostic work against pre-PR main.

No timing thresholds: compare checksum, and report medians and work separately.
Requires Rust and the pinned Git object. Does not modify the working tree.
"""
import pathlib
import subprocess
import tempfile

ROOT = pathlib.Path(__file__).resolve().parents[1]
BASE = "356b8cae58bb263846c3eee55918b40e3cee4205"
HARNESS = r'''
#![allow(dead_code)]
mod tables;
mod vy_cache;
use std::{hint::black_box, time::Instant};
use vy_cache::VyRunCache;
use tables::{CHAR_FLAGS, F_VY};

fn sample(input: &[u8], queries: &[usize]) -> (u64, u128, u64, u64) {
    let mut cache = VyRunCache::new();
    let mut checksum = 0u64;
    let start = Instant::now();
    for &pos in queries {
        let (v, y, fd, d, n, g) = black_box(cache.eval(black_box(input), black_box(pos)));
        let value = v as u64 | ((y as u64) << 1) | ((fd as u64) << 2)
            | ((d as u64) << 3) | ((n as u64) << 4) | ((g as u64) << 6);
        checksum = checksum.wrapping_mul(31).wrapping_add(value);
    }
    let ns = start.elapsed().as_nanos();
    black_box(checksum);
    #[cfg(feature = "audit-work")]
    { (checksum, ns, cache.work, cache.builds) }
    #[cfg(not(feature = "audit-work"))]
    { (checksum, ns, 0, 0) }
}

fn run(name: &str, input: &[u8], queries: &[usize]) {
    let expected = sample(input, queries); // warmup
    let mut times = [0u128; 5];
    for time in &mut times {
        let result = sample(input, queries);
        assert_eq!((result.0, result.2, result.3), (expected.0, expected.2, expected.3));
        *time = result.1;
    }
    times.sort_unstable();
    println!("{name},{},{},{},{},{},{}", input.len(), queries.len(), expected.0,
             times[2], expected.2, expected.3);
}

fn main() {
    let short = b"mi klama le zarci .i do tavla mi ".repeat(512);
    let queries: Vec<_> = (0..short.len()).filter(|&i| CHAR_FLAGS[short[i] as usize] & F_VY != 0).collect();
    run("short_words", &short, &queries);

    let single: Vec<_> = (0..65536).map(|i| b"aiy"[i % 3]).collect();
    let queries: Vec<_> = (0..single.len()).collect();
    run("single_sequential", &single, &queries);

    let mut input: Vec<_> = (0..32767).map(|i| b"aiy"[i % 3]).collect();
    input.push(b' ');
    input.extend((0..32767).map(|i| b"yya"[i % 3]));
    let queries: Vec<_> = (0..1024).map(|i| if i % 2 == 0 { i % 127 } else { 32768 + i % 127 }).collect();
    run("two_run_alternating", &input, &queries);

    let mut input = vec![b'k'; 262144];
    input[12345..12409].fill(b'y');
    run("sparse_single", &input, &[12345; 1024]);

    let mut input = Vec::new();
    for i in 0..4 {
        input.extend((0..262143).map(|j| b"aiy"[(i+j) % 3]));
        input.push(b' ');
    }
    let queries: Vec<_> = (0..64).map(|i| (i % 4) * 262144 + i * 127).collect();
    run("native_wide_four_runs", &input, &queries);

    // Two tiny runs embedded in mostly non-vowel bytes: no promotion
    // should occur for a few queries. Heavy revisits must eventually buy.
    let mut sparse = vec![b'k'; 262144];
    sparse[0..32].fill(b'y');
    sparse[64..96].fill(b'a');
    for pos in (2048..sparse.len()-3).step_by(2048) {
        sparse[pos..pos+3].copy_from_slice(b"aiy");
    }
    run("sparse_two_few_queries", &sparse, &[0, 64]);
    let revisit: Vec<_> = (0..16384).map(|i| if i % 2 == 0 { 0 } else { 64 }).collect();
    run("sparse_two_many_revisits", &sparse, &revisit);

    // Warm with two dense runs so that promotion is exercised, then
    // query many short runs on distinct blocks. Compare both the isolated
    // incremental work (unit test) and the overall workload here.
    let mut mixed = vec![b'k'; 262144];
    mixed[0..65536].fill(b'y');
    mixed[65537..131073].fill(b'a');
    for pos in (132096..mixed.len()-3).step_by(1024) {
        mixed[pos..pos+3].copy_from_slice(b"aiy");
    }
    let mut queries = vec![0, 65537, 0];
    queries.extend((132096..mixed.len()-3).step_by(1024));
    run("promoted_short_misses", &mixed, &queries);

    // Disjoint long runs visited once in increasing order.
    let mut seq = vec![b'k'; 262144];
    let queries: Vec<_> = (0..256).map(|i| i * 1024).collect();
    for &pos in &queries {
        seq[pos..pos+64].fill(b'y');
    }
    run("sequential_many_runs", &seq, &queries);
}
'''

def call(args):
    return subprocess.run(args, cwd=ROOT, check=True, capture_output=True, text=True).stdout

def run_version(directory, old, diagnostic):
    directory.mkdir()
    for filename in ("tables.rs", "vy_cache.rs") + (() if old else ("selmao_generated.rs", "phonology_generated.rs", "first_generated.rs")):
        source = call(["git", "show", f"{BASE}:src/{filename}"]) if old else (ROOT / "src" / filename).read_text(encoding="utf-8")
        (directory / filename).write_text(source, encoding="utf-8")
    (directory / "main.rs").write_text(HARNESS, encoding="utf-8")
    exe = directory / ("bench.exe" if __import__("os").name == "nt" else "bench")
    args = ["rustc", "--edition=2021", "-C", "opt-level=3", "-C", "codegen-units=1",
            str(directory / "main.rs"), "-o", str(exe)]
    if diagnostic:
        args += ["--cfg", 'feature="audit-work"']
    call(args)
    result = {}
    for line in call([str(exe)]).splitlines():
        name, *values = line.split(",")
        result[name] = tuple(map(int, values))
    return result

def main():
    with tempfile.TemporaryDirectory() as tmp:
        tmp = pathlib.Path(tmp)
        old = run_version(tmp / "old", True, False)
        new = run_version(tmp / "new", False, False)
        old_work = run_version(tmp / "old-work", True, True)
        new_work = run_version(tmp / "new-work", False, True)
    assert old.keys() == new.keys() == old_work.keys() == new_work.keys()
    print("case,n,queries,old_median_ns,new_median_ns,speedup,old_work,new_work,old_builds,new_builds")
    for name, (n, q, checksum, old_ns, _, _) in old.items():
        nn, nq, nc, new_ns, _, _ = new[name]
        assert (n, q, checksum) == (nn, nq, nc) == old_work[name][:3] == new_work[name][:3], name
        ow, ob = old_work[name][-2:]
        nw, nb = new_work[name][-2:]
        print(f"{name},{n},{q},{old_ns},{new_ns},{old_ns/max(1,new_ns):.2f},{ow},{nw},{ob},{nb}")
    # This is a work-count assertion, not a timing threshold.
    for name in ("two_run_alternating", "native_wide_four_runs", "sparse_two_many_revisits"):
        assert new_work[name][-1] < old_work[name][-1], name
        assert new_work[name][-2] < old_work[name][-2], name
    for name in ("sparse_single", "sparse_two_few_queries", "sequential_many_runs"):
        assert new_work[name][-2:] == old_work[name][-2:], name
    print("Cache benchmark: baseline/current checksums match; work checks passed")

if __name__ == "__main__":
    main()
