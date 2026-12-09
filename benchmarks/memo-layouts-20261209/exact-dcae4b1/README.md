# Three-way v2 measurement and provenance replay

Measured revision: `dcae4b113ab5ef2a8d1abf9976753e628c799b86`.
Timing ran 2026-12-09 11:23:48–11:31:34 UTC on AMD Ryzen 7 3700X / WSL2 / CPU 2. See raw provenance for tools, build recipe, hashed session binding, source/lockfile hashes, time range, and binary hashes. All 11 recorded source hashes were checked against the measured revision. Separate Native and Wasm targets, six balanced layout orders, three warmup batches and ten measured batches per round. V2 corpus uses full-input CMEVLA `djan`; all registered word positives/negatives met their expectations. No semantic caveats.

56 case-mode rows, 20,160 measured batch samples, 2,016 individual layout/target/round semantic summaries plus 112 pilot summaries verified against the common row summary. This is per-process output evidence, not per-invocation AST recording. See the earlier immutable v1 evidence for the different corpus and exploratory baseline. The results are not statistically verified confidence intervals.

| Cost | Default | SoA | Packed |
|---|---:|---:|---:|
| Native object bytes | 165280 | 157080 | 157080 |
| Observed maximum process RSS bytes | 2719744 | 2686976 | 2723840 |
| Wasm linear bytes | 1507328 | 1507328 | 1507328 |
| Native parse time ratio | 1 | 1.003965 | 0.997599 |
| Native AST time ratio | 1 | 1.020022 | 1.020015 |
| Wasm parse time ratio | 1 | 1.027637 | 1.014211 |
| Wasm AST time ratio | 1 | 1.029950 | 1.005179 |
| Wasm module bytes | 826209 | 818720 | 817010 |

Both compact layouts reduce memo bytes by 25% and Native object bytes by 4.96%; neither reduces Wasm linear memory. Packed worst-case point ratios were 1.276236 (Native parse), 1.290274 (Native AST), 1.119242 (Wasm parse), 1.129706 (Wasm AST). RSS includes the harness and is noisy. All three remain on the exploratory point-estimate projection frontier. This does not establish formal nondominance or justify adopting an option. **HOLD** remains the formal decision.

## Timing raw evidence

- timing.json.gz SHA256: `1c234510ced33aa7e5f2151dbb48a29612737f4ff7e4287540c0dbd5b8467287`; uncompressed SHA256: `fc4fa36177fae2d0cd9e71101c391644680af5c52db0a51ffcc8297f2ee4aef8`.
- timing-summary.json SHA256: `4031abc12cd82a0ec98f690e131d0bcc0e027ddf5298b7be6fe4e70e854cd6f4`.

Recompute: `python3 scripts/summarize_memo_frontier.py benchmarks/memo-layouts-20261209/exact-dcae4b1/timing.json.gz --output /tmp/v2-summary.json`.

The parser CI at this measured revision also ran the independent oracle for both compact layouts, each with 3,000 inputs x 7 rules, 1,999 AST comparisons, zero skipped/unsupported/differences and all three negative controls detected (PR run 48290864656 jobs 148257663109/148257663323). This is an independent reference interpreter, not a formal equivalence proof.

## Remaining uncertainty

The six within-block balanced orders are not independent repetitions of the entire block. The new development-only `pareto_median_bounds.py` implements exact binomial order-statistic intervals with Bonferroni family-wise coverage for a future fixed, independent and identically distributed block experiment; it refuses insufficient independent samples. For example, a family of 224 per-case timing ratios (56 rows x 2 targets x 2 candidates vs default) needs at least 14 independent blocks for even the widest distribution-free two-sided 95% simultaneous median intervals. This is a prospective method, not a confidence interval for these data. Stack high-water, Wasm instruction counts, simultaneous uncertainty, individual-call tails, resource limits and #62 reconciliation are still outstanding. The 5% guard remains a proposal.


## Native retired instruction evidence

Counter measurement ran 2026-12-09 11:31:34–11:33:27 UTC, immediately following timing, at the same measured source revision and boot/host binding. The independent replayer verified the complete environment/provenance record, all 11 Git source hashes, the timing raw SHA256, calibration, sample validity, same corpus/batches, balanced orders, per-run semantics and aggregate ratios. The counter harness is a separate binary, counting user-mode hardware retired instructions including the identical loop/check overhead. All three calibration pairs scaled about 10x; no multiplexed, inactive or zero counters were accepted. This is not an instruction count for the Wasm VM or a measurement of elapsed time.

| Native mode | Default | SoA | Packed |
|---|---:|---:|---:|
| Parse geometric mean instruction ratio | 1 | 1.000880 | 0.995312 |
| AST geometric mean instruction ratio | 1 | 0.999138 | 0.995352 |
| Parse worst per-case median ratio | 1 | 1.076920 | 1.000404 |
| AST worst per-case median ratio | 1 | 1.074763 | 1.000000 |

56 rows, 10,080 counter batch samples, 1,008 per-run semantic summaries independently replayed by the aggregation program (not independent reviewer approval). Packed reduces observed Native instruction ratios by roughly 0.47%, but that does not establish time improvement. No simultaneous uncertainty bounds or formal selection.

- instructions.json.gz SHA256: `a8191571dc41dd372a138badab441c525397ce60c7b5c67763020feb7add32cb`; uncompressed SHA256: `114ebe9a1adc0cdd1fba76a818f88a4475e3ba3f04cb2793d31263b6e337fab1`.
- instructions-summary.json SHA256: `280cc7dabd54bb36526fb478dabbcd47954192e8be362aab59d025aad670fa4b`.

Recompute: `python3 scripts/summarize_memo_instructions.py benchmarks/memo-layouts-20261209/exact-dcae4b1/timing.json.gz benchmarks/memo-layouts-20261209/exact-dcae4b1/instructions.json.gz --output /tmp/v2-instructions-summary.json`.

The new evidence and replay scripts are a subsequent commit; the measured source/driver revision is unchanged. CI replays both raw archives and compares the committed summaries; it does not reproduce hardware timing or counter measurements on GitHub runners.
