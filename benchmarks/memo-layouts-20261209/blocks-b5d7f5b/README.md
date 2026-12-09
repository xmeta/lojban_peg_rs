# Fresh-process block timing experiment

Measured revision: `b5d7f5bb254a81027f54863fbacbe125f62e0034`, UTC 2026-12-09 16:41:34–16:45:48. Full provenance matches the earlier v2 timing environment, including salted host/boot and CPU 2. Original Wasm hashes match all three v2 binaries. The separate Native block harness has its own binary hashes. Production source/grammar/Cargo files are unchanged.

24 prospectively fixed blocks, six layout orders each four times, two target orders each twelve times, seed 20261210. Every block launches fresh processes per layout/target with the same 56-row sequence and fixed batch sizes (prior baseline pilot divided by four, minimum 8). Per row: three warmup batches, seven measured batches, 64 individually timed calls. 56,448 batch samples and 516,096 individual observations, 8,064 process-row semantic summaries checked against the historical corpus. No semantic differences. All 336 pairwise case/mode/target comparisons are included in the planned family.

First attempt at f2dc794 stopped on an invalid-sample check before completing the first block; no complete raw record was generated. Before rerun, the driver was changed to retain nonnegative individual observations verbatim, reject zero batch times and invalid values, and report unresolved ratios when a quantile is zero. No retry/removal of individual zero observations. The successful rerun contains 48,455 zero individual observations (default Native/Wasm 13,803/2,434; SoA 13,699/2,414; packed 13,404/2,701). Zero is not proof of zero cost. Individual p50 ratios for Native are unresolved; p95/p99 ratios are descriptive with clock/loop overhead. All batch measurements are positive.

## Conditional time ratios (current default = 1)

| Mode | SoA point | Packed point | Packed conditional bounds |
|---|---:|---:|---:|
| Native parse | 1.004011 | 0.993122 | [0.852562, 1.218996] |
| Native AST | 1.005703 | 0.997053 | [0.866924, 1.199451] |
| Wasm parse | 1.041767 | 0.990595 | [0.797304, 1.191621] |
| Wasm AST | 0.998078 | 0.965092 | [0.771431, 1.151480] |

Equal-case geometric mean of paired block median ratios. Exact binomial order-statistic bounds with Bonferroni across 336 ratios, conditional on i.i.d. blocks (24 blocks, third and 22nd order statistics). Monotone propagation to geometric means and worst-case ratios. Fresh processes and balanced order do not establish independence or identical distributions; **simultaneous_bounds_verified=false**. All packed aggregate intervals include 1. No confirmed uniform speedup. Packed worst per-case median point ratios 1.032666/1.041244/1.095747/1.065533 in Native parse/AST/Wasm parse/AST; conditional upper bounds 1.608238/1.618429/1.823390/1.343878. Proposed 5% guard is not owner-approved; even as a proposal the evidence cannot establish it. No change to acceptance criteria. HOLD.

## Reproduction

At measured revision:
```sh
CARGO_NET_OFFLINE=true CARGO_BUILD_JOBS=2 python3 scripts/bench_memo_blocks.py --revision HEAD --timing benchmarks/memo-layouts-20261209/exact-dcae4b1/timing.json.gz --report /tmp/memo-blocks-v2.json
```
At evidence revision:
```sh
python3 scripts/replay_memo_blocks.py benchmarks/memo-layouts-20261209/blocks-b5d7f5b/raw.json.gz benchmarks/memo-layouts-20261209/exact-dcae4b1/timing.json.gz
```
The replayer verifies Git source inventory, original binary identity records, environment match, schedule, timestamps, full corpus/semantics/samples and stored aggregation. It does not reproduce the timing hardware observations or certify statistical assumptions. No independent reviewer approval yet.

Compressed SHA256: `ba47061bc485159475eecec801700461ea579332c6fd537059c9e562a4477df5`.
Uncompressed SHA256: `6ab0841ba049f6f6cf0d46844d48e4e9552c2d9c6dff1164345335027d58622a`.
