# Local half-cache deterministic instruction screen

Measured revision `e31b91a1b55993d28edc30f10abba97bcbf22542`, UTC 2026-12-11 04:08:35–04:11:41. Fresh isolated clone after the earlier temporary workspace disappeared. Exact archive builds on Linux x86_64 WSL2, Rust 1.100.1, Node 22.22.2, CPU 2; recorded before/after provenance equal. 56 case/mode rows, three samples per layout, 672 Native retired-user-instruction samples and 672 Wasm resource calls. All semantic summaries match the fixed historical corpus. No multiplexed counter samples; both calibration counts 60041/600040 in each layout. The first default calibration has a much longer enabled time; these counters do not establish elapsed-time improvements. All four original Wasm binary SHA-256 hashes equal the same-revision hosted push measurement.

| Metric | Default | Packed | Half | Half + selective |
|---|---:|---:|---:|---:|
| Memo bytes |32768|24576|12288|12288|
| Wasm file bytes |826209|817010|804483|804309|
| Wasm linear bytes |1507328|1507328|1507328|1507328|
| Observed combined Wasm stack region bytes |16096|16096|16096|16096|
| Native parse instructions / default |1|.995312455|.995618164|.994915336|
| Native AST instructions / default |1|.995351821|.995584797|.994884302|
| Wasm parse opcodes / default |1|.993474339|.993780464|.992373689|
| Wasm AST opcodes / default |1|.993681908|.993872849|.992470659|

Ratios are equal-case geometric means of median per-row counts. Native counter includes common loop/check overhead; Wasm opcodes are unweighted. Half+selective vs default worst ratios 1.000403291 (saiy), 1, 1, 1. Vs packed aggregate ratios .999601011/.999530297/.998892121/.998781049; worst 1.004821112/1.004816283/1.002386092/1.002382370 (word-valid start rule 1). Vs half aggregate .999294079/.999296398/.998584421/.998589165; worst 1.000000238/1.000000235/1.000278242/1.000276829. These small worst-case increases are retained, not rounded away for admission.

The selected layout is promising on fixed memo footprint and deterministic work only. No full seven-layout frontier, elapsed-time, peak process memory, Native stack, engine stack, timer-resolved tails or simultaneous uncertainty claims. #62 remains unmerged; post-integration comparison required. HOLD/default unchanged, no independent approval yet.

Reproduce at measured revision:
```sh
CARGO_NET_OFFLINE=true CARGO_BUILD_JOBS=2 python3 scripts/bench_half_memo.py --revision HEAD --timing benchmarks/memo-layouts-20261209/exact-dcae4b1/timing.json.gz --report /tmp/half-screen.json
```
Replay at evidence revision:
```sh
python3 scripts/replay_half_memo.py benchmarks/memo-layouts-20261209/half-e31b91a/raw.json.gz benchmarks/memo-layouts-20261209/exact-dcae4b1/timing.json.gz
```
Compressed SHA256: `f47a7c05b719962185c7e2b6b3d03e25b0f561b14ac0ffbf55202e11d8afbf9e`.
Uncompressed SHA256: `c8a40e80d25af606c3312acd23ecfaf9c889db2b42fbaf7a74fc0a5e8cc84ce3`.
