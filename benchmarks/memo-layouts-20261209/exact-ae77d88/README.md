# Three-way same-host measurement, 2026-12-09

Measured source and benchmark revision: `ae77d883ac8604187668846db9d8674c1e16d020`.
AMD Ryzen 7 3700X, WSL2, CPU 2, rustc 1.100.1, Node v22.22.2. All variants built offline with the same release profile; six balanced permutations, 3 warmup batches, 10 measured batches each. 28 inputs, 56 mode/input rows, 20,160 batch samples (not individual-call p99). The runner compared full end/error/max_pos/truncation/AST outputs against the default for all layouts, targets and rounds and completed with exit 0. No independent oracle claim or independent timing reproduction.

| Cost | Default | SoA | Packed |
|---|---:|---:|---:|
| Memo bytes | 32768 | 24576 | 24576 |
| Native parser object bytes | 165280 | 157080 | 157080 |
| Observed maximum process RSS bytes | 2785280 | 2752512 | 2768896 |
| Wasm linear bytes | 1507328 | 1507328 | 1507328 |
| Native parse time ratio | 1 | 1.015273 | 0.992030 |
| Native AST time ratio | 1 | 1.001017 | 1.000254 |
| Wasm parse time ratio | 1 | 1.024906 | 0.995131 |
| Wasm AST time ratio | 1 | 1.034551 | 1.006013 |
| Wasm module bytes | 826209 | 818720 | 817010 |

Worst per-case median-ratio point estimates for packed: Native parse 1.197516, Native AST 1.193019, Wasm parse 1.047944, Wasm AST 1.104818. Native parser object reduction 8,200 bytes (4.96%), not 25% total memory. RSS includes the entire harness and is noisy. Both compact layouts use the same Wasm linear memory. All three are on the **exploratory projection** frontier with these point estimates; formal admission remains HOLD. No automatic switching, no claim of universal speedup. Simultaneous statistical bounds, full independent semantic verification, Native/Wasm stack and instruction data, and reconciliation with #62 remain outstanding.

Corpus caveat: rule 5 (CMEVLA) input `djan.` was intended as a valid full-input word but is not fully accepted by any variant. The exact raw v1 corpus and all results are preserved, including these two rows; do not silently relabel or drop them. This is a corpus flaw, not evidence of a parser regression. Existing source tests use `djan`; a separate packed counter smoke test accepted that input in AST mode. A revised preregistered corpus with a correct full-input CMEVLA positive is necessary for final admission. The nested case reports recursion-limit error 2 in both modes for all layouts and targets.

## Raw evidence

- `raw.json.gz`: gzip SHA256 `64fd226222cf168ba743b464e6baecea69e1bb63f5204c1131bd4d3b6dd64fe7`; uncompressed SHA256 `bd830ac7824b3f29052254d8ff9beca44ffcaede8ab186213d54f3e2e34a5022`.
- `summary.json`: recomputed from all samples with checks of corpus, row count, balanced order, median, ratio, memo capacity and semantic summary consistency. It generates an incomplete formal manifest (no invented bounds) and a HOLD decision.

Recompute: `python3 scripts/summarize_memo_frontier.py benchmarks/memo-layouts-20261209/exact-ae77d88/raw.json.gz --output /tmp/memo-summary.json`.

## Development-only instruction counter smoke

On the same host, Linux perf_event_open for user-mode retired instructions was available without sudo. An isolated archive of the exact parser revision was built with packed and the new development-only native_instructions.rs harness, Rust stable Release. The harness checks that the counter is active, positive and not multiplexed (time_running == time_enabled). Calibration of a 10,000 and 100,000 iteration black-box loop gave 60,041 and 600,040 instructions. Five measured batches of 4,096 ordinary sentence parses gave 30,535,718 / 30,535,718 / 30,535,720 / 30,535,718 / 30,535,719 retired user-mode instructions; all enabled/running deltas matched. Five batches of 4,096 CMEVLA AST parses of djan gave 1,605,668 / 1,605,668 / 1,605,668 / 1,605,668 / 1,605,669, consumed all four bytes and produced AST [32,0,33,4]. This establishes smoke feasibility, not a comparative instruction-count result; separate benchmark binary, includes identical loop/check overhead. No full three-way instruction measurement, Wasm counter or stack measurement yet. The first attempt to reuse an old incompatible compiler rlib was rejected; the successful smoke used a fresh isolated build.

The full experimental Native instruction driver is `scripts/bench_memo_instructions.py` (syntax checked, not yet run end-to-end). It builds all three layouts at the measured source SHA with a separately recorded harness SHA, validates the timing report, calibrates each binary, uses the same inputs/batches/CPU and six balanced orders, checks semantic output and retains raw counters. This must be run and independently reviewed before its results can influence admission.
