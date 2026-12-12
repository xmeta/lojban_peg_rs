# Post-PR #62 seven-layout measurement plan

All seven registered layouts are opt-in except the 32 KiB default. The historical
reports remain immutable; their corpus and semantic reference are reused, not
their measurement values. The new screen uses one exact source revision,
Linux/x86_64 retired-user-instruction counters, original Wasm opcode probes,
native parser object sizes, and GNU time whole-process maximum RSS. The RSS
maximum is an observed maximum across distinct workload processes, not a
confidence bound or parser-exclusive peak. No elapsed time is inferred from
hardware counter enabled time.

The follow-on timing plan uses 28 blocks in two randomized strata of 14. Each
stratum contains seven rotations of the Williams order and their reversals.
Every layout occurs twice at every position and every directed adjacent pair
occurs twice within layout sequences. The Native/Wasm target order is balanced
within strata. This mitigates order effects but does not establish i.i.d.
blocks; simultaneous median intervals remain conditional and individual-call
tails remain descriptive, with zero-resolution observations retained.
The all-pair family is 21 layout pairs x 56 case/mode rows x 2 targets = 2,352
comparisons. No post-hoc reduction of this family or selective stopping.

The timing driver requires the complete screen and verifies source equivalence
and the original Wasm binary hashes. Native timing binaries use a distinct
harness. No formal frontier or default change follows from this screen or the
conditional timing intervals alone; total memory, stack scope, latency tails,
uncertainty and owner-approved admission constraints remain separate gates.

Reproduction (at the exact respective measurement revision, with Rust stable,
Wasm target, Node, GNU time and perf_event access available):
```sh
p=benchmarks/memo-layouts-20261209
CARGO_NET_OFFLINE=true CARGO_BUILD_JOBS=2 python3 scripts/bench_all_memo.py --revision HEAD --timing "$p/exact-dcae4b1/timing.json.gz" --report /tmp/all-memo.json
gzip -n -9 -c /tmp/all-memo.json > /tmp/all-memo.json.gz
python3 scripts/replay_all_memo.py /tmp/all-memo.json.gz "$p/exact-dcae4b1/timing.json.gz"
CARGO_NET_OFFLINE=true CARGO_BUILD_JOBS=2 python3 scripts/bench_all_memo_blocks.py --revision HEAD --timing "$p/exact-dcae4b1/timing.json.gz" --screen /tmp/all-memo.json.gz --report /tmp/all-blocks.json
gzip -n -9 -c /tmp/all-blocks.json > /tmp/all-blocks.json.gz
python3 scripts/replay_all_memo_blocks.py /tmp/all-blocks.json.gz "$p/exact-dcae4b1/timing.json.gz" /tmp/all-memo.json.gz
```

## Completed post-integration screen

Measured revision: `f367083f8ef62346ccb89c15ae651776b91ab09b`. UTC 2026-12-11T04:47:19.763895+00:00 to 2026-12-11T04:54:51.299554+00:00. All 56 reference rows matched across seven layouts; 1,176 Native counter samples, 1,176 Wasm resource calls and 392 Native process RSS observations. Before/after provenance matched.

| Layout | Memo B | Native object B | Observed peak RSS B | Wasm file B | Native parse / AST ratio | Wasm parse / AST ratio |
|---|---:|---:|---:|---:|---:|---:|
| default | 32768 | 165280 | 2699264 | 779703 | 1.000000000 / 1.000000000 | 1.000000000 / 1.000000000 |
| soa | 24576 | 157080 | 2699264 | 771659 | 1.000734803 / 0.998919359 | 1.028160016 / 1.024463076 |
| packed | 24576 | 157080 | 2633728 | 770475 | 0.995210355 / 0.995451556 | 0.993499193 / 0.993696576 |
| tag | 16384 | 148896 | 2666496 | 772391 | 1.161228296 / 1.155236715 | 1.107489643 / 1.105578654 |
| tag2 | 16384 | 148904 | 2666496 | 772501 | 1.145047479 / 1.139345315 | 1.131109146 / 1.128055097 |
| half | 12288 | 144792 | 2699264 | 757885 | 0.995514976 / 0.995577028 | 0.993807477 / 0.993858519 |
| half_selective | 12288 | 144792 | 2678784 | 757713 | 0.994696048 / 0.994760068 | 0.992428927 / 0.992483607 |

All layouts have Wasm linear memory 1,507,328 B and observed combined Wasm stack region 15,856 B. Half+selective and Packed have worst per-row median count ratio 1.0 in all four target/mode groups against Default. The descriptive nine-metric vector (memo capacity, Native object, Wasm file, linear memory, observed Wasm stack and four aggregate count ratios) favors Half+selective over all six alternatives. This excludes RSS, elapsed time and unmeasured resources; Packed has lower observed maximum RSS. This is not a formal frontier.

Raw SHA-256: `9899c80bfb047083e1254da7a6f7cf6c9c675edca880385a17fab8361580dbe7`. Compressed SHA-256: `7d8094ba36c330604454da2a96a5918efd4855a73510f6c696a1efdd9617cf69`. Local replay reproduced the entire summary. Default remains 32 KiB; HOLD.

## Native guarded-stack experiment

The seven-layout extension of the existing alternate-stack probe verifies the
same semantic corpus, fixed source revision, registered feature set, linked
screen digest and source equivalence. Two paint values, a known assembly
calibration and a deliberately undersized guard control are required for each
layout. Both broad probes and every guarded capacity attempt are retained.
Write extent is a lower bound, not an exact stack-pointer high-water mark;
successful guarded capacity is not a proof of universal safe stack size.
The parser object is outside this alternate stack. This is separate evidence,
not a substitute for RSS uncertainty, engine stack or elapsed time.

Run only after the timing experiment finishes, to avoid competing workloads:
```sh
p=benchmarks/memo-layouts-20261209
CARGO_NET_OFFLINE=true CARGO_BUILD_JOBS=2 python3 scripts/bench_all_native_stack.py --revision HEAD --timing "$p/exact-dcae4b1/timing.json.gz" --screen "$p/post-pr62/screen-f367083.json.gz" --report /tmp/all-native-stack.json
gzip -n -9 -c /tmp/all-native-stack.json > /tmp/all-native-stack.json.gz
python3 scripts/replay_all_native_stack.py /tmp/all-native-stack.json.gz "$p/exact-dcae4b1/timing.json.gz" "$p/post-pr62/screen-f367083.json.gz"
```

## Completed paired-block timing experiment

Measured revision: `af2b7e21911a5c2e1a1e9a350ddae17854420447`. UTC 2026-12-11T07:23:13.372360+00:00 to 2026-12-11T07:34:46.669941+00:00. Source-equivalent to the screen; all original Wasm hashes matched. 28 blocks, 2,352 comparisons, 153,664 batch observations and 1,404,928 individual-call observations. Zero-duration observations: 0. The complete replay matched the stored summary.

Each entry is [conditional lower, point, conditional upper], candidate / Default, equal-case geometric mean of paired per-case median ratios. These are not independent-host observations. The order-statistic intervals have conditional 95% family-wise coverage if the i.i.d. block assumption holds. The assumption is not established.

| Layout | Native parse | Native AST | Wasm parse | Wasm AST |
|---|---|---|---|---|
| soa | 0.794300 / 0.979935 / 1.217589 | 0.801138 / 0.983159 / 1.201630 | 0.735129 / 1.011614 / 1.308456 | 0.776714 / 1.000738 / 1.279170 |
| packed | 0.811555 / 0.987749 / 1.193487 | 0.829945 / 0.991966 / 1.208311 | 0.719897 / 0.985132 / 1.276650 | 0.742032 / 0.983502 / 1.271148 |
| tag | 0.875441 / 1.064312 / 1.279634 | 0.880382 / 1.070017 / 1.297544 | 0.805126 / 1.080271 / 1.395633 | 0.820564 / 1.080471 / 1.343990 |
| tag2 | 0.880908 / 1.074872 / 1.293903 | 0.879025 / 1.064982 / 1.280161 | 0.786861 / 1.049614 / 1.306311 | 0.795594 / 1.046896 / 1.279474 |
| half | 0.831677 / 1.002036 / 1.256160 | 0.833916 / 0.999455 / 1.221071 | 0.716754 / 0.970492 / 1.248149 | 0.747404 / 0.964596 / 1.222796 |
| half_selective | 0.807114 / 0.980816 / 1.227632 | 0.815394 / 0.987674 / 1.218843 | 0.718523 / 0.977537 / 1.249934 | 0.720266 / 0.968300 / 1.224550 |

Half+selective improves all four aggregate point estimates versus Default, but every aggregate interval crosses 1.0. Its worst per-case point ratios are 1.048503 / 1.068732 / 1.081629 / 1.056105 respectively; all four upper bounds exceed the proposed 1.05 guard. Neither a guaranteed speedup nor a confirmed guard violation follows. Individual p50/p95/p99 and all 21 pairwise comparisons remain in the raw report; tail ratios are descriptive, not confidence bounds.

Raw SHA-256: `df1df72a6760d7c0f598de2cef180a7ddd47a73ec93b01e98b61e5faac9c468a`. Compressed SHA-256: `881b395eba2187f10724589ae79c29bb03dbdd4fb4242fec2f9b95cc9a71f735`. Formal admission HOLD; no default change.

## Completed seven-layout Native guarded-stack experiment

Measured revision: `f5421b1ed81f45be03a39e0e1d7bef96d590ec81`. UTC 2026-12-11T07:35:21.191891+00:00 to 2026-12-11T07:37:46.739055+00:00. Linked screen revision `f367083f8ef62346ccb89c15ae651776b91ab09b`. Replay verified source inventory, source equivalence, linked evidence digests, 392 case-mode-layout rows, 1,176 successful parser calls, zero failed parser guard trials, and two paint/calibration controls per layout (14 successful calibrations and 14 expected undersized guard faults). All 11 replay tests passed.

| Layout | Maximum observed write extent (lower bound, B) | Maximum successful guarded capacity (B) |
|---|---:|---:|
| default | 25368 | 28672 |
| soa | 26792 | 28672 |
| packed | 25368 | 28672 |
| tag | 27000 | 28672 |
| tag2 | 27928 | 28672 |
| half | 25368 | 28672 |
| half_selective | 25368 | 28672 |

Both parse and AST report these maxima. No observed stack-write reduction for Half+selective vs Default; the parser object resides outside the alternate stack. Painted extent is only a lower bound on write extent, not exact stack-pointer high-water; successful capacity is specific to the observed corpus and harness. Neither establishes a universal stack bound or engine stack usage.

Raw SHA-256: `2bf9c87b2d03bfec3ed22272122c522ce3534815c97b5a3d9df85d19591197c7`. Compressed SHA-256: `607909e55b56dbc7ababe788e72187e34e0a180fee4ce99242016038a1162c30`. Formal admission HOLD: conditional timing bounds, RSS uncertainty, engine stack scope, owner-approved guard and independent review remain open. No product default change.

## Post-hoc variation diagnostics (not admission evidence)

Replayed the fixed 28-block timing archive and 392-process screen, then computed
equal-case log costs per block/layout/target/mode. Within each 14-block stratum
all seven layout positions and all directed first-order transitions occur twice;
target ordering is balanced 7/7. The analysis removes additive block and layout
effects before grouping residuals by layout position or predecessor. This is
descriptive, not an identified causal carryover model or a test of independence.

| Target/mode | Adjusted position max/min | Common second/first stratum | Common lag-1 correlation | Half+selective first / second stratum ratio |
|---|---:|---:|---:|---:|
| Native parse | 1.016929 | 1.012483 | .350865 | .992669 / .969318 |
| Native AST | 1.016809 | 1.012293 | .241189 | .986720 / .987469 |
| Wasm parse | 1.024030 | 1.003065 | .344827 | .975990 / .948722 |
| Wasm AST | 1.023946 | 1.012584 | .451033 | .974776 / .941316 |

The stratum ratios use geometric means of paired block-level equal-case log
costs, not the earlier median-of-block-ratios estimator. Position variability
is comparable to the candidate's observed timing advantage. Positive serial
correlations and drift are descriptive warnings, not proof of dependence.
Do not retrofit an IID certificate or a narrower interval to these data.

Native RSS remains a single whole-process observation per workload/layout.
Half+selective has 30 lower, 4 equal, 22 higher matched rows vs Default;
median difference -4096 B, range -200704 to +159744 B, maximum 2678784 B
vs Default 2699264 B. Packed has maximum 2633728 B. Cross-workload variation
does not estimate within-workload repeatability. A future prospective
randomized fresh-process RSS experiment needs repeated observations within
each row, blocked layouts, explicit process and parser-object scopes, and
a predeclared upper-tail decision rule. No owner guard has been approved.

Fixed report: `variation-af2b7e2.json`, SHA-256 `d046369a04759702566739e4833b2e2750df823172faa6b51d578891482b0576`.
Replay via `scripts/analyze_all_memo_variation.py` and
`scripts/verify_memo_variation.py`; six tests cover injected effects,
schedule corruption, incomplete/nonfinite data and replay mismatch. Formal
HOLD; no default switch.

## Post-integration memo-rule profile

Measured revision `acadea9b600a613364147f63d6a59c76204931ab`, packed layout,
with selective-memo-rafsi disabled. The isolated instrumented parser recorded
56 parse/AST semantic summaries identical to the fixed timing corpus. All
251 resolved IDs (136 grammar macro calls, 113 dynamic selmao forwarding
callers, 2 direct phonology keys) are accounted for; 177 IDs were observed
and no observed ID was unmapped. The total 76,656 queries / 1,470 returned
hits / 75,186 store attempts equal the historical totals but are a separate
post-integration measurement. The conservative syntactic filter includes
callback references and optional macro operands; it is not a Rust parser
or transitive purity proof. Exact memo macro bodies and known forwarding
shapes are checked; test/Kani modules are excluded explicitly.

| Rule | ID | Queries | Hits | Store attempts |
|---|---:|---:|---:|---:|
| r_stressed_CCV_rafsi | 250 | 38 | 0 | 38 |
| r_CCV_rafsi | 17 | 32 | 0 | 32 |
| r_r_hyphen | 219 | 2 | 0 | 2 |

These three candidates remain justified for exploratory selective-memo tests
on this corpus, not for arbitrary inputs. The 72 queries are only 0.094% of
all queries; do not infer an aggregate speedup from zero observed hits.
Instrumentation changes the parser object and is not a timing/space benchmark.
The 7 tests include unknown macro operands, duplicate IDs, changed macro
expansion, changed dynamic forwarding and unknown observed IDs. Callback
references are counted. Historical archives and scripts remain unchanged.

Raw SHA-256 `14bd5b40b1c0327a047f05fccc9685c74f8ff85164afaa3e7612313b8c73d408`.
Compressed SHA-256 `e2e711d5f88b327ca4d7194c94049829fb9cba8b789fc13e6e87595e27019258`. Fixed replay and CI tests:
```sh
p=benchmarks/memo-layouts-20261209
python3 scripts/test_profile_current_memo_rules.py
python3 scripts/profile_current_memo_rules.py --replay --timing "$p/exact-dcae4b1/timing.json.gz" --report "$p/post-pr62/profile-acadea9.json.gz"
```
No production change, no adopted default, formal HOLD pending independent
review and remaining resource/statistical gates.

## Preregistered repeated Native RSS experiment

Measurement revision `4cb580d9604bf263e18e3d7f7dab3c3cf24832a3`.
All seven layouts, 56 fixed corpus/mode rows and 14 fresh-process blocks
(5,488 workload processes, eight parser calls each, 43,904 parser calls).
The layout order is the first fixed 14-block balanced schedule from the
existing paired-block experiment. Each layout executes all 56 rows per
block; each row starts a fresh process. The entire fixed schedule is
required; no early stopping or post-hoc exclusion.

The dedicated development-only Native runner checks consumed position on
each call and records final diagnostics/AST, object size, and memo capacity.
GNU time reports whole-process maximum RSS, including startup, input,
stack, parser and output serialization. It is not parser-exclusive memory,
and its absolute RSS values cannot be directly compared with the earlier
instruction-counter harness. Each layout has before/after calibration:
fresh baseline versus touching an 8 MiB allocation, requiring at least
4 MiB observed RSS increase. Calibration failure rejects the run.
The 28 calibration processes are separate from the 5,488 workload processes.

For each block and layout take the maximum over the 56 rows. The primary
comparison family is all 21 unordered layout pairs, with one ratio of
paired block maxima per block (not 56 independent samples). Report the
median and simultaneous distribution-free 95% median bounds, conditional
on independent identically distributed blocks. That assumption has not
been established; the bounds cannot establish a formal frontier.
Report within-row repeated RSS ranges and matched differences
descriptively. No universal peak bound, owner-approved regression
threshold, or admission claim is implied. Incomplete or unverified
records remain HOLD. All fixed source, corpus, geometry, semantics,
calibration, block order and aggregate checks must pass.

Run from the exact measurement revision:
```sh
p=benchmarks/memo-layouts-20261209
CARGO_NET_OFFLINE=true CARGO_BUILD_JOBS=2 python3 scripts/bench_all_memo_rss.py --revision HEAD --timing "$p/exact-dcae4b1/timing.json.gz" --screen "$p/post-pr62/screen-f367083.json.gz" --report /tmp/memo-rss.json
```

The protocol and eight synthetic positive/negative controls are present
in the PR; this section is not a report of completed measurements.

## Completed repeated Native RSS experiment

Measured revision `4cb580d9604bf263e18e3d7f7dab3c3cf24832a3`. UTC 2026-12-11T09:24:45.715235+00:00 to 2026-12-11T09:29:20.043523+00:00. All 14 fixed blocks, 5,488 fresh workload processes, 43,904 parser calls and 28 separate calibration processes completed. All final semantic summaries matched the fixed reference; the measured object/memo geometry, source provenance, before/after checks and replay passed. Minimum observed calibration increment 8,212,480 B.

| Layout | Max RSS KiB | Median block max KiB | Median matched row delta KiB | Median within-row range KiB | Conditional paired block-max ratio [lower, median, upper] |
|---|---:|---:|---:|---:|---|
| default | 2644 | 2620 | 0 | 172 | baseline |
| soa | 2644 | 2614 | 0 | 178 | 0.978593 / 0.996949 / 1.007680 |
| packed | 2620 | 2616 | 0 | 176 | 0.990783 / 0.997712 / 1.006144 |
| tag | 2640 | 2632 | 18 | 176 | 0.998473 / 1.001522 / 1.013825 |
| tag2 | 2636 | 2626 | 12 | 176 | 0.987897 / 1.001522 / 1.004580 |
| half | 2624 | 2608 | -4 | 168 | 0.980031 / 0.995413 / 1.003063 |
| half_selective | 2624 | 2612 | 0 | 172 | 0.980183 / 0.996949 / 1.006144 |

Each non-baseline paired interval includes 1.0; none establishes a reduction or increase even under the conditional IID assumption. Within-row process variation (median range 168–178 KiB) is much larger than the 20 KiB memo reduction. Half and Half+selective have smaller observed maxima than Default, but these maxima are finite observations, not confidence bounds. RSS is whole-process and harness-specific. No formal admission or default switch.

Raw SHA-256: `534613cd6db7a7d91239f85d261296fbe4fdceb3741f60ae60f492d68a66db5c`. Compressed SHA-256: `051e952b68da1c34239740ebfa8a1d79c7cf47c1dcad133ed135c63e8ab2810c`. Fixed replay:

```sh
p=benchmarks/memo-layouts-20261209
python3 scripts/bench_all_memo_rss.py --replay --timing "$p/exact-dcae4b1/timing.json.gz" --screen "$p/post-pr62/screen-f367083.json.gz" --report "$p/post-pr62/rss-4cb580d.json.gz"
```

## Preregistered retained parser pool memory experiment

Measurement revision `10fe134f8d0fe6393f6ea1cb170ec14a9c8d06a6`.
All seven layouts, 14 balanced blocks, 98 fresh processes. Each process
keeps boxed parsers simultaneously alive and snapshots Linux
`/proc/self/smaps_rollup` at counts 0, 64, 256 and 1,024. The 56 fixed
parse/AST rows are assigned cyclically, each retained parser is revisited
after the final snapshot and its semantic output is checked against the
reference. The experiment requires 100,352 retained instances to pass
these checks. Initialization, allocation and reuse are not timed.

Primary metric: within-process anonymous resident memory increment from
0 to 1,024 parsers. Total RSS and PSS increments are separately reported.
Each instance's compiled object size and memo capacity must match the
fixed screen; the final anonymous increment must be at least 80% of the
retained object bytes (visibility sanity check, not a calibrated allocator
model or an owner-approved acceptance threshold). The full pool remains
live at the snapshots; no raw addresses or smaps contents are recorded.
All 21 pairwise block ratios receive conditional simultaneous median
bounds. No independence claim, no universal peak-RSS claim, no
parser-exclusive attribution and no substitute for the single-parser
resource gate. This is a separate multi-instance workload, not proof
that such a pool is typical of editor usage.

```sh
p=benchmarks/memo-layouts-20261209
CARGO_NET_OFFLINE=true CARGO_BUILD_JOBS=2 python3 scripts/bench_memo_pool_rss.py --revision HEAD --timing "$p/exact-dcae4b1/timing.json.gz" --screen "$p/post-pr62/screen-f367083.json.gz" --report /tmp/memo-pool.json
```

Eight synthetic tests are included. This protocol is not a completed
measurement report or an admission decision.

## Completed retained parser pool memory experiment

Measured revision `10fe134f8d0fe6393f6ea1cb170ec14a9c8d06a6`. UTC 2026-12-11T09:37:03.392580+00:00 to 2026-12-11T09:41:55.155998+00:00. All 14 fixed blocks, 98 processes and 100,352 retained/reused parser semantic checks completed. Geometry, source provenance, fixed schedule and replay passed.

| Layout | Object B | Median anonymous increment MiB (1024) | Median B/parser (64 / 256 / 1024) | Conditional paired anonymous increment ratio vs Default |
|---|---:|---:|---|---|
| default | 165280 | 164.023438 | 168320 / 168032 / 167960 | baseline |
| soa | 157080 | 156.019531 | 160064 / 159824 / 159764 | 0.951202667 / 0.951202667 / 0.951226482 |
| packed | 157080 | 156.023438 | 160128 / 159840 / 159768 | 0.951226482 / 0.951226482 / 0.951226482 |
| tag | 148896 | 148.027344 | 152000 / 151664 / 151580 | 0.902452965 / 0.902476780 / 0.902476780 |
| tag2 | 148904 | 148.027344 | 152000 / 151664 / 151580 | 0.902452965 / 0.902476780 / 0.902476780 |
| half | 144792 | 144.023438 | 147840 / 147552 / 147480 | 0.878066206 / 0.878066206 / 0.878066206 |
| half_selective | 144792 | 144.023438 | 147840 / 147552 / 147480 | 0.878066206 / 0.878066206 / 0.878066206 |

At 1,024 retained parsers the median anonymous increments of Default and both Half layouts were 171,991,040 B and 151,019,520 B, respectively: exactly 20,971,520 B (20 MiB) difference, a 12.1934% reduction. Per-parser median increments differ by 20,480 B, near the compiled object difference of 20,488 B. Both Half variants have identical paired anonymous increment ratios in this measurement. Their conditional intervals exclude 1, but the IID assumption is not independently established; repeated equal page-quantized observations do not imply zero true uncertainty. This pool experiment is separate from the single-parser peak-RSS experiment and does not establish a universal memory advantage, engine stack use, or a formal frontier. No production/default change.

Raw SHA-256: `d63fd1f37d18a1d63ed001c7192751d944c65f846a62debb1373cac517820c1e`. Compressed SHA-256: `57469b9fc66246dfd9dbf6481dafaafa2c8eae66e6a5a269b490704c95670032`. Fixed replay:

```sh
p=benchmarks/memo-layouts-20261209
python3 scripts/bench_memo_pool_rss.py --replay --timing "$p/exact-dcae4b1/timing.json.gz" --screen "$p/post-pr62/screen-f367083.json.gz" --report "$p/post-pr62/pool-10fe134.json.gz"
```

## Fixed post-integration hosted evidence

Exact push workflow [48756775639](https://github.com/xmeta/lojban_peg_rs/actions/runs/48756775639),
HEAD `f52787adf690987384786f7f95212429a6c9abd2`, SUCCESS.
The original artifact ZIPs (IDs 16506657423, 16507186660) match the SHA-256
digests returned by GitHub's artifact API. Both members have been extracted,
deterministically gzipped, and independently replayed using the existing
replayers; the manifest records the identities and raw/compressed hashes.
The limit replay covers 2,406 rows per layout, all seven layouts,
33,684 fresh/reused calls, zero differences. The hosted four-layout Wasm
screen is separately scoped (Native counter NOT_MEASURED); it does not
replace the local seven-layout screen. CI now checks ZIP/gzip identity and
replays both archives. This is retained CI evidence, not a new independent
execution or admission.

## Isolated smaller packed-cache screen

Measurement revision `db6151055c3028f8890e99b4fc3801f5d1430d60`.
Compare Default, Half+Selective (1024 slots), Quarter+Selective (512 slots,
6 KiB), Eighth+Selective (256 slots, 3 KiB). The latter two are temporary
git archive copies with exactly one literal changed in the half-cache
capacity branch of src/lib.rs; the original and each patched blob are
hashed. All full keys and result values, generation and AST policy remain
unchanged. No production Cargo feature, default or seven-layout registry
changes. Screen uses the same 56 fixed rows, Native retired instruction
counts and Wasm dynamic opcode counts, three runs per row per target,
full semantic comparison, plus descriptive Native process RSS, object
size, Wasm file/linear memory and linear stack region. No elapsed-time,
full limit/reuse, Native guard-stack, pool or independent acceptance
claims for the two prototypes. They are discovery candidates only and
must enter a new registered comparison before formal adoption.

```sh
CARGO_NET_OFFLINE=true CARGO_BUILD_JOBS=2 python3 scripts/bench_smaller_memo.py --revision HEAD --timing benchmarks/memo-layouts-20261209/exact-dcae4b1/timing.json.gz --report /tmp/smaller-memo.json
```

Execute the measurement command at its exact preregistered revision.
Seven regression controls cover source patch shape and aggregation.

## Completed isolated smaller-cache screen

Exact revision `db6151055c3028f8890e99b4fc3801f5d1430d60`. UTC 2026-12-11T10:09:58.336805+00:00 to 2026-12-11T10:13:14.693211+00:00. All four fixed layouts, 224 Native RSS processes, 672 Native count samples and 672 Wasm measured calls completed, with semantic checks and fixed replay passing. Each cell below for compute metrics is equal-case geometric mean / worst-case ratio relative to Default (lower is better).

| Layout | Memo B | Object B | Wasm B | Native parse | Native AST | Wasm parse | Wasm AST |
|---|---:|---:|---:|---:|---:|---:|---:|
| default | 32768 | 165280 | 779703 | 1.000000000 / 1.000000000 | 1.000000000 / 1.000000000 | 1.000000000 / 1.000000000 | 1.000000000 / 1.000000000 |
| half_selective | 12288 | 144792 | 757713 | 0.994696130 / 1.000000000 | 0.994760249 / 1.000000000 | 0.992428927 / 1.000000000 | 0.992483607 / 1.000000000 |
| quarter_selective | 6144 | 138648 | 751160 | 0.997754377 / 1.054182920 | 0.998331162 / 1.054128732 | 0.995192504 / 1.039401844 | 0.995884889 / 1.039339794 |
| eighth_selective | 3072 | 135576 | 748071 | 1.002356260 / 1.058604818 | 1.006119282 / 1.126752089 | 1.000181832 / 1.046437586 | 1.004291859 / 1.145566673 |

Worst observed prototype rows:

| Prototype | Target/mode | Worst case | Rule ID | Ratio to Default |
|---|---|---|---:|---:|
| quarter_selective | native/parse | word-valid | 2 | 1.054182920 |
| quarter_selective | native/ast | word-valid | 2 | 1.054128732 |
| quarter_selective | wasm/parse | word-valid | 2 | 1.039401844 |
| quarter_selective | wasm/ast | word-valid | 2 | 1.039339794 |
| eighth_selective | native/parse | word-valid | 2 | 1.058604818 |
| eighth_selective | native/ast | saiy | 0 | 1.126752089 |
| eighth_selective | wasm/parse | saiy | 0 | 1.046437586 |
| eighth_selective | wasm/ast | saiy | 0 | 1.145566673 |

Quarter and Eighth have smaller object and Wasm file sizes, but both increase all four geometric-mean count ratios relative to Half+Selective. Quarter's worst Native ratios exceed 1.05 versus Default; Eighth's worst Native AST and Wasm AST ratios exceed 1.12. Neither is a drop-in nonregressing replacement on this corpus. This is a tradeoff, not a proof of Pareto dominance or permanent exclusion; 1.05 is historical/proposed, not owner-approved. Wasm linear memory 1,507,328 B and observed combined linear stack region 15,856 B remain unchanged for all four. Single-run RSS maxima do not establish residency improvement. No timing, full limit/reuse audit, Native guarded stack, pool or formal admission evidence for prototypes. They remain isolated discovery candidates, not registered production features. Half+Selective remains the priority existing candidate; no change to Default.

Raw SHA-256: `48d7d39229e63eca294e9338984d4006d2fdd70706bbe4261bf01ef84c69d9c0`. Compressed SHA-256: `1487fa7c1778b81c1679a5f28ec21a5e355609697b78ad805ff475b3fb6bdc50`. Fixed replay:

```sh
p=benchmarks/memo-layouts-20261209
python3 scripts/bench_smaller_memo.py --replay --timing "$p/exact-dcae4b1/timing.json.gz" --report "$p/post-pr62/smaller-db61510.json.gz"
```

## Hash structure and dynamic collision investigation

The full 251-ID production inventory at `f69da939b243e0e8829dacd9218aab761ef689cf`
was used in a synthetic structural enumeration (not a parser workload).
The original XOR of odd multipliers, folded position product,
folded whole XOR, and modular addition were compared. Original/add
have exact same-rule aliasing at a distance of N slots: the lower
bits of the 32-bit product depend only on the lower bits of the position.
The folded variants remove those aliases in the sampled range but can
introduce adjacent-position collisions; mixing the whole XOR also
introduces same-position rule conflicts. The packed layouts retain full
keys, so index collisions are evictions/misses, not false key matches.
Do not apply these variants to compact tags without re-proving their
exact reconstruction contract.

| Slots | Original | Fold position | Fold whole XOR | Add |
|---:|---:|---:|---:|---:|
| 1024 | 1641.5 | 1742.371094 | 1903.722656 | 1462 |
| 512 | 3385 | 3479.359375 | 3795.765625 | 3463 |
| 256 | 7098 | 7112.613281 | 7651.738281 | 7227 |

Average number of unordered colliding key pairs over 256 synthetic
eight-position windows at offsets 0,32,...,8160; all 251 IDs appear
once at each position. These results match a separately implemented JS
enumeration of the same source IDs. The Python enumeration and SHA-256
check are in CI. This does not estimate actual hit rate or runtime.

Dynamic trace protocol fixed at `fe173626d6226dd36a448d2f782703a957835b9d`:
native full-key packed 12/6/3 KiB variants only; fresh parser for each
of the 56 reference rows. Record the original lookup index, full
generation/position/rule key, pure flag, actual AST mode, hit and value;
record stores with value. Reconstruct every observed lookup using a
direct-mapped exact-key replay, distinguishing no prior store,
same-key AST rejection, evicted reusable and evicted AST-ineligible
keys. Different-key overwrites are classified by evicted/storing rule ID.
All final semantics must match the fixed reference. Counterfactual
hashes replay the unchanged event sequence only, not the parser's
alternate dynamic execution. Changes in hit outcomes change downstream
calls, so fixed-trace results cannot establish actual performance.
Instrumentation is for Native only; no timing/RSS claims.
Seven positive/negative synthetic tests are included.

```sh
CARGO_NET_OFFLINE=true CARGO_BUILD_JOBS=2 python3 scripts/trace_memo_collisions.py --revision HEAD --timing benchmarks/memo-layouts-20261209/exact-dcae4b1/timing.json.gz --report /tmp/memo-trace.json
```

Run from the exact preregistered trace revision. No production code,
layout registry, or default change; all remain HOLD.

## Completed dynamic collision trace

Revision `fe173626d6226dd36a448d2f782703a957835b9d`. All 168 fresh-parser reference rows matched final semantics, and all 229,979 observed queries and 225,486 stores (455,465 total events) were replayed on exact-key direct maps. The original-hash lookup results and returned values were checked against the trace.

| Layout | Queries | Stores | Hits | No prior store | Same-key AST rejection | Evicted reusable | Evicted AST-ineligible | Different-key overwrites |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| half_selective | 76588 | 75118 | 1470 | 50942 | 1328 | 13 | 22835 | 65551 |
| quarter_selective | 76651 | 75145 | 1506 | 50942 | 738 | 38 | 23427 | 68275 |
| eighth_selective | 76740 | 75223 | 1517 | 50942 | 378 | 109 | 23794 | 70439 |

Most overwrites do not correspond to a later reusable lookup. Reusable evicted keys rise from 13 to 38 to 109; many prior successful values are ineligible under AST-mode lookup policy. These are event counts, not proof that all command-count regressions are caused by those evictions.

Fixed-trace hit counts (not alternate executions):

| Layout | Original | Fold position | Fold whole XOR | Add |
|---|---:|---:|---:|---:|
| half_selective | 1470 | 1457 | 1466 | 1470 |
| quarter_selective | 1506 | 1485 | 1487 | 1505 |
| eighth_selective | 1517 | 1532 | 1491 | 1551 |

No fixed-trace alternative improves the 12 KiB total hit count. At 6 KiB all alternatives reduce hits; at 3 KiB addition increases hits by 34 on the unchanged event stream. Neither the hit count nor the synthetic collision-pair reduction establishes lower actual compute cost. Full alternate execution and Native/Wasm instruction measurements are required before any hash adoption. The counts cannot be pooled as independent measurements; this is one finite corpus per configuration.

Raw SHA-256: `eb904e87007247f66e4bbbd9deceb5ff638255908665cc33605eb103df3f7288`. Compressed SHA-256: `03608418f4b1f3d0356aac69eb443c9691c648814d395d79f733c3e176256849`. Replay:

```sh
p=benchmarks/memo-layouts-20261209
python3 scripts/trace_memo_collisions.py --replay --timing "$p/exact-dcae4b1/timing.json.gz" --report "$p/post-pr62/trace-fe17362.json.gz"
```

## Framed dynamic collision trace v2 and hosted manifest verification

The independent review of 5648934 identified a P2 completeness gap: the
legacy v1 replay can accept a newly generated empty trace or undetected
terminal-store truncation if the summary is recomputed. The fixed v1
archive is unchanged and remains digest-bound historical evidence; it is
not a general-purpose completeness validator.

V2 separately instruments the packed lookup bodies and actual store
path with query/hit/store counters, and the logging wrappers with an
event sequence. ROW/END frames bind each row to its input identity and
terminal counters; stdout repeats the row ID and counters along with
semantics. The verifier checks exact sequence, count, identity, replayed
lookup results and returned values. All-empty corpus, missing tail/middle,
duplicate/reordered sequence, wrong row, missing frame and counter
mismatch are negative controls. Legitimate zero-event rows remain
allowed with explicit terminal records. These redundancy checks do
not attest against a producer that consistently forges every field;
v2 remains instrumented finite-corpus evidence, not independent
execution or admission.

Exact measurement revision `2fd2fdf24c497dc85947e6ca56816af9f2ccca10`.
All 168 rows, 455,465 events, 229,979 queries, 4,493 hits and
225,486 stores match the redundant method counters and replay; 24 rows
have explicit zero-event frames. Local comparison to the preserved v1
archive found every event, final semantic summary and aggregate identical.
The all-empty mutation of the actual v2 report with terminal counts
preserved was rejected. Eleven framing tests and three manifest tests
passed. Raw SHA-256 `3917b91ddefa629213716ddcb77ecdf844c00c9d353ed80ad55862ac6de4f42a`, gzip SHA-256 `a70b7844bc1a4520efada559eee802322a912c72f400917bf4c1c2e328ba152b`.

```sh
p=benchmarks/memo-layouts-20261209
python3 scripts/trace_memo_collisions_v2.py --replay --timing "$p/exact-dcae4b1/timing.json.gz" --report "$p/post-pr62/trace-v2-2fd2fdf.json.gz"
python3 scripts/verify_hosted_memo_manifest.py "$p/post-pr62/hosted-f52787a"
```

The P3 manifest issue is addressed by checking the fixed run/revision,
artifact IDs, event/conclusion, member names, all ZIP/raw/gzip digests,
ZIP member bytes and embedded report revisions against the preserved
manifest and exact expected values. CI verifies the manifest as well as
the previous digest and replay checks. The original manifest and
archive bytes were not changed.

Implementation-side validation complete; independent re-review and
exact new HEAD CI are still required. No production code/default change
and no formal admission.

## Isolated AST-success store policy experiment

Exact preregistered measurement revision `68beff18a2c2a6e68cd03dc8347b93e06789143f`.
Four packed full-key configurations: 12 KiB and 6 KiB, each with
unchanged store policy and a conditional store suppression prototype.
The prototype returns from memo_set only if ast_mode is true,
the result is nonnegative, and the key belongs to one of 110
explicit non-pure grammar-macro IDs resolved from the source inventory.
Pure, dynamic selmao and direct phonology IDs are excluded.
The fixed ID inventory is checked at the measurement revision.
Both variants only change isolated git archive copies; all keys,
lookup policies, note_max_pos calls and production sources remain intact.
A non-pure rule's successful cache entry cannot be reused while AST mode
is active, but it may be useful in later lookahead with AST temporarily
disabled. Thus this is a hypothesis, not a proof that suppressing writes
preserves performance or all diagnostics under resource limits.
The branch and membership-test overhead are included in actual builds;
no trace instrumentation in the measured binaries.

Same 56 reference rows, three Native counter batches and three Wasm
calls per row and configuration; semantic checks, source/binary
identity, calibrated Native counters, Wasm file/linear memory and
observed stack region, descriptive Native RSS. No elapsed-time,
full limit/reuse, native guard-stack, pool or admission claims.
Ten regression controls check inventory, exact patch, layout,
capacity, counter and semantic validation. No new registered
production features.

```sh
CARGO_NET_OFFLINE=true CARGO_BUILD_JOBS=2 python3 scripts/bench_ast_memo_store.py --revision HEAD --timing benchmarks/memo-layouts-20261209/exact-dcae4b1/timing.json.gz --report /tmp/ast-store.json
```

Run from the exact preregistered revision.

## Completed AST-success store policy screen

Exact revision `68beff18a2c2a6e68cd03dc8347b93e06789143f`, UTC 2026-12-11T13:06:48.171552+00:00 to 2026-12-11T13:10:48.947654+00:00. All four layouts, 224 fixed case/mode rows, 672 Native counter samples and 672 Wasm measured calls completed with semantic comparisons and fixed replay passing. Each compute cell is the equal-case geometric mean / worst-case ratio to the unchanged policy at the same capacity.

| Layout | Memo B | Object B | Wasm B | Native parse | Native AST | Wasm parse | Wasm AST |
|---|---:|---:|---:|---:|---:|---:|---:|
| half_selective | 12288 | 144792 | 757713 | 1.000000000 / 1.000000000 | 1.000000000 / 1.000000000 | 1.000000000 / 1.000000000 | 1.000000000 / 1.000000000 |
| half_ast_skip | 12288 | 144792 | 767256 | 1.029435210 / 1.152442335 | 1.031318705 / 1.138507059 | 1.019172208 / 1.074074074 | 1.021708076 / 1.078224289 |
| quarter_selective | 6144 | 138648 | 751160 | 1.000000000 / 1.000000000 | 1.000000000 / 1.000000000 | 1.000000000 / 1.000000000 | 1.000000000 / 1.000000000 |
| quarter_ast_skip | 6144 | 138648 | 760702 | 1.029406640 / 1.152442335 | 1.031287946 / 1.138507059 | 1.019182296 / 1.074074074 | 1.021679453 / 1.077275658 |

Worst observed rows:

| Prototype | Target/mode | Worst case | Rule ID | Ratio to same capacity control |
|---|---|---|---:|---:|
| half_ast_skip | native/parse | word-invalid | 5 | 1.152442335 |
| half_ast_skip | native/ast | word-invalid | 5 | 1.138507059 |
| half_ast_skip | wasm/parse | word-invalid | 5 | 1.074074074 |
| half_ast_skip | wasm/ast | erase | 0 | 1.078224289 |
| quarter_ast_skip | native/parse | word-invalid | 5 | 1.152442335 |
| quarter_ast_skip | native/ast | word-invalid | 5 | 1.138507059 |
| quarter_ast_skip | wasm/parse | word-invalid | 5 | 1.074074074 |
| quarter_ast_skip | wasm/ast | erase | 0 | 1.077275658 |

Both suppression prototypes increase all four mean instruction-count ratios by roughly 1.9–3.2% and the worst Native parse ratio by 15.24%. The 12 KiB prototype increases the Wasm file by 9,543 B, the 6 KiB prototype by 9,542 B; object size, Wasm linear memory and observed combined stack region are unchanged. Single fresh-process RSS maxima are descriptive only. The measured variants are not nonregressing replacements. Because parse-only mode also regresses even though no AST-success stores are intentionally suppressed there, the cost of the new dispatch/check and compiler code-generation changes is a plausible contributor, not a proven decomposition. The experiment does not count actual suppressed writes or identify causal per-rule savings; targeted specialization or a cheaper layout may behave differently. No production change, formal dominance, adoption, or permanent exclusion. Full limit/reuse and timing evidence for these isolated prototypes is absent.

Raw SHA-256: `cc5bd6577e7abe08c75747c0e2739b3faa3a6c9445ddb1984eb1555ff23d3880`. Compressed SHA-256: `3fd4c61a8a93f4f04d195c1777a21e8ec85c8a2139842a53b46b831489ee1b64`. Replay:

```sh
p=benchmarks/memo-layouts-20261209
python3 scripts/bench_ast_memo_store.py --replay --timing "$p/exact-dcae4b1/timing.json.gz" --report "$p/post-pr62/ast-store-68beff1.json.gz"
```

## Isolated Native recognition-only core feasibility experiment

Exact preregistered revision `cacda2d266e752360aadb3cec323cac870c3d920`.
The three compared configurations all use 12 KiB Half+Selective memo
storage. Baseline is unmodified. Generic full and recognition use the
same temporary git archive transformation of lib.rs, grammar.rs and
phonology.rs: ParserCore<const N: usize> stores [u32; N], with the full
AST-capacity LojbanParser alias and zero-capacity RecognitionParser
alias. The AST parse entry point is specialized to the full-capacity
type, recognition has no such method. Zero capacity disables AST helper
recording/checkpoint restoration; the existing full-capacity bounds,
byte/event representation, max position and limit contracts are kept
for full mode. No allocator, dependency, native unsafe or production
source change. Public generic-core exposure is exploratory, not an
accepted API; a production implementation may use sealed/private
internals and public wrappers.

Native fixed screen: baseline/full generic 56 case/mode rows each;
recognition 28 parse-only rows; three calibrated instruction counter
samples per row plus descriptive process RSS. The existing 2,406-row
limit corpus (nine recursion limits, seven starts, input-length classes
and fresh/reused instances) is applied to each full type; recognition
executes the 1,203 parse-only rows. Compare all semantics and diagnostics
to the contemporaneous unmodified control; require the full object size
to match and recognition to remove exactly 131,072 B. Nine regression
tests use preserved reference fixtures, including negative geometry,
missing row, semantic and counter controls.

The recognition harness omits the AST call branch; measured instruction
differences include that harness change. No elapsed-time, repeated RSS,
pool, guarded stack or Wasm execution/ABI claims. In particular no
Wasm recognition-only ABI is proposed; the original production Wasm
source remains unchanged. These are separate discovery configurations
outside the seven-layout memo registry. No adoption or default change.

```sh
CARGO_NET_OFFLINE=true CARGO_BUILD_JOBS=2 python3 scripts/bench_recognition_core.py --revision HEAD --timing benchmarks/memo-layouts-20261209/exact-dcae4b1/timing.json.gz --report /tmp/recognition-core.json
```

Execute at the exact preregistered revision.

## Completed Native recognition core screen

Revision `cacda2d266e752360aadb3cec323cac870c3d920`, UTC 2026-12-11T13:16:30.815533+00:00 to 2026-12-11T13:19:29.593979+00:00. All 140 fixed case/mode rows, 420 Native counter samples and 12,030 limit/fresh/reused calls completed, zero semantic differences. Baseline's 4,812 limit outputs independently compared by the implementation-side driver to the preserved hosted f52787a Half+Selective archive and matched.

| Configuration | Parser B | Memo B | Native parse mean / worst | Native AST mean / worst | Limit calls | Observed process peak RSS B |
|---|---:|---:|---|---|---:|---:|
| baseline | 144792 | 12288 | baseline | baseline | 4812 | 2666496 |
| generic_full | 144792 | 12288 | 1.000087678 / 1.001545407 | 1.000087570 / 1.001543916 | 4812 | 2691072 |
| recognition | 13720 | 12288 | 0.903535705 / 0.968379981 | not supported | 2406 | 2490368 |

Recognition removes exactly 131,072 B (128 KiB) from the same-capacity full parser, reducing its object size by 90.5240%. All 28 Native parse point ratios are below one, geometric mean 0.903535705, worst 0.968379981. The recognition runner omits the AST branch, unlike the full runners; thus the comparison includes a harness specialization and cannot attribute the whole gain to the core. Generic full changes mean counts slightly (+0.0088% parse/AST), maximum +0.155% approximately. RSS maxima are descriptive, not a repeated peak-RSS confidence bound.

The generic build emitted Rust future-incompatible warning const_evaluatable_unchecked on the cache initializer using Self::CACHE_SLOTS. It must be corrected (e.g. use a non-generic constant), then the exact corrected implementation rebuilt and remeasured. No compile-fail API test, Wasm build/ABI test, elapsed time, guarded stack or full public API compatibility claim. The generic core is publicly exposed in this isolated prototype only; production sealing/wrappers remain unresolved. Separate discovery use case, no formal Pareto/admission assertion.

Raw SHA-256: `3a055f6054e29a20dffae85bd5d623e8360a706245dca91961efe6fc5c8f1d5f`. Compressed SHA-256: `d53f9ed76f4ed4731e430959bd450bfdfe7d045f0ecd123800d4751637e595db`. Replay:

```sh
p=benchmarks/memo-layouts-20261209
python3 scripts/bench_recognition_core.py --replay --timing "$p/exact-dcae4b1/timing.json.gz" --report "$p/post-pr62/recognition-cacda2d.json.gz"
```

## Corrected recognition-core experiment v2

Exact measurement revision `65e0978521dbcbbbeb640585d167e0b9c65a2e42`.
Keep the previous v1 evidence immutable. Move the cache array capacity
to a non-generic module constant, retaining the associated CACHE_SLOTS
API; the field type and initializer use the same constant. Compare all
three 12 KiB configurations using the identical Native parse-only
counter harness, differing only in the imported parser type alias.
The full baseline/generic types retain all 2,406 limit rows each and
the recognition type the 1,203 parse-only limit rows, fresh and reused.

For baseline and corrected full AST type, build no_std Wasm modules
and stack-pointer witnesses, run the existing Wasm ABI/atomic AST
regression suite, compare export names/kinds, and measure the 56 fixed
rows with the existing instrumented opcode and linear stack probe.
No new recognition-only Wasm ABI is proposed or measured. Export
names/kinds and behavioral tests do not prove all function signatures
or every ABI behavior identical. No new production source or feature.

Nine new regression controls test exact constant replacement, matched
harness, Wasm row/semantic/stack/export integrity, missing cases and
aggregation. The separate external Rust compile check exercises
selected existing constructors and public methods, plus an expected
E0599 for calling parse_bytes_ast on RecognitionParser. It is not a
comprehensive downstream source/semver compatibility proof; the generic
core is still publicly exposed in the isolated prototype.

```sh
CARGO_NET_OFFLINE=true CARGO_BUILD_JOBS=2 python3 scripts/bench_recognition_core_v2.py --revision HEAD --timing benchmarks/memo-layouts-20261209/exact-dcae4b1/timing.json.gz --report /tmp/recognition-v2.json
python3 scripts/check_recognition_core_api.py 65e0978521dbcbbbeb640585d167e0b9c65a2e42
```

Native/Wasm measurement at exact preregistered revision; API checker
can run after measurement using the exact source revision.

## Completed corrected recognition-core v2 screen

Revision `65e0978521dbcbbbeb640585d167e0b9c65a2e42`, UTC 2026-12-11T13:52:07.056172+00:00 to 2026-12-11T13:54:08.488536+00:00. All 84 Native parse rows, 252 counter samples, 12,030 Native limit/reuse calls and 336 Wasm measured calls completed with zero semantic differences. Baseline limit outputs match all 4,812 preserved hosted outputs. No const_evaluatable_unchecked warning was observed in the corrected builds.

| Native configuration | Parser B | Parse mean / worst | Observed peak process RSS B |
|---|---:|---|---:|
| baseline | 144792 | 1 / 1 | 2674688 |
| generic_full | 144792 | 1.004111980 / 1.028562131 | 2695168 |
| recognition | 13720 | 0.913019415 / 0.995935524 | 2502656 |

| Wasm configuration | File B | Parse mean / worst | AST mean / worst |
|---|---:|---|---|
| baseline | 757713 | 1 / 1 | 1 / 1 |
| generic_full | 758463 | 1.014321641 / 1.232026144 | 1.014514593 / 1.198324022 |

Native recognition retains the 128 KiB object reduction and all 28 same-harness parse ratios below one (geomean reduction 8.698%, worst reduction 0.406%). Generic full increases Native mean count by 0.411%, Wasm means by about 1.43–1.45% and worst Wasm gismu word-valid parse by 23.20%, AST by 19.83%. Wasm file +750 B; linear memory 1,507,328 B and observed combined linear stack region 15,856 B unchanged. Export name/kind equality and both existing Wasm ABI/atomic AST suites passed, but do not establish comprehensive ABI equivalence. The generic-full replacement is not a nonregressing drop-in on this screen; a separate Native-only recognition type that leaves the original full implementation unchanged is a more promising design to investigate. No actual recognition Wasm, timing, repeated RSS, Native/engine stack, or formal admission evidence.

External API positive cargo check passed and negative compile check produced E0599 for parse_bytes_ast on the recognition type. The fixed API record's source hashes match the measured corrected core. Selected source compatibility only, not arbitrary downstream API compatibility; generic type remains exposed. Nine regression controls passed.

Raw SHA-256: `9fec35a6eb4a62d937d2ab9652a15b0039b39fed6434a6d02ff1235416ee2d67`. Gzip SHA-256: `589459e25c1f4de8a50c39f304c7dd46e38f320d4ccef939c7268f280dd71f60`. API report SHA-256: `439e7cea4db710dfd034f20196b791666584601fdabdccb7155718b2a750763c`. Replay:

```sh
p=benchmarks/memo-layouts-20261209
python3 scripts/bench_recognition_core_v2.py --replay --timing "$p/exact-dcae4b1/timing.json.gz" --report "$p/post-pr62/recognition-v2-65e0978.json.gz"
python3 scripts/check_recognition_core_api.py 65e0978521dbcbbbeb640585d167e0b9c65a2e42
```

## Separate concrete Native recognition core v3

Exact measurement revision `d753399b1bcf0fc2dfeb0b18dd4f813b6c74e804`.
V2 full generic Wasm regressions motivate a different isolated design.
Append only a Native-gated module declaration/reexport to the original
lib.rs. Keep all original implementation bytes, grammar.rs, phonology.rs
and Wasm source unchanged. Derive the additional concrete RecognitionParser
and its grammar/phonology implementations deterministically from the exact
source snapshot in temporary git archive copies. No handwritten second
grammar, arbitrary-capacity generic type, AST parse entrypoint, allocator
or dependency. This generator is exploratory, not a production build
system or a claim of maintainable integration. The generated grammar
still compiles a second implementation when both types are used.

Compare baseline, separate full type and concrete recognition type using
the same 12 KiB memo layout and matched Native parse-only harness
(only imported type differs). Run 28 fixed parse rows per configuration,
three counter samples each, plus 2,406/2,406/1,203 Native limit rows
respectively, each fresh/reused. Full Wasm comparison uses the same
56 rows x 3, ABI regression suites, export names/kinds, file/linear
memory and instrumented stack-region observation. Compare actual Wasm
binary hashes; do not infer identity solely from source preservation.
Nine regression controls include source prefix preservation, deterministic
generation, no generic/AST entry, and missing/invalid measurement controls.
Selected external Rust API compile checks are repeated for the concrete type.
No elapsed-time, repeated RSS, Native stack, recognition-only Wasm or
formal admission. No production/default/registry changes.

```sh
CARGO_NET_OFFLINE=true CARGO_BUILD_JOBS=2 python3 scripts/bench_recognition_core_v3.py --revision HEAD --timing benchmarks/memo-layouts-20261209/exact-dcae4b1/timing.json.gz --report /tmp/recognition-v3.json
CARGO_NET_OFFLINE=true CARGO_BUILD_JOBS=2 python3 scripts/check_recognition_core_api_v3.py d753399b1bcf0fc2dfeb0b18dd4f813b6c74e804
```

Measure at the exact preregistered revision.

## Completed separate concrete recognition-core v3 screen

Revision `d753399b1bcf0fc2dfeb0b18dd4f813b6c74e804`, UTC 2026-12-11T14:00:06.833899+00:00 to 2026-12-11T14:01:48.052645+00:00. All 84 Native parse rows, 252 counter samples, 12,030 Native limit/reuse calls and 336 Wasm measured calls completed with zero semantic differences. Baseline limit outputs match all 4,812 preserved hosted outputs. Both external API controls passed (positive compilation and expected E0599).

| Native configuration | Parser B | Parse mean / worst | Observed peak process RSS B |
|---|---:|---|---:|
| baseline | 144792 | 1 / 1 | 2654208 |
| separate_full | 144792 | 1.000000028 / 1.000000219 | 2633728 |
| recognition | 13720 | 0.908304367 / 0.986808578 | 2469888 |

Both full Wasm binaries have SHA-256 `b88c5fda109756f9d3059f508b7e634b39e12b72dda4c7d9dcc6c58484d079ae`, identical 757,713 B, 1,507,328 B linear memory, 15,856 B observed combined stack region, all per-row opcode ratios 1.0 and both ABI suites passing. This is exact identity for this build, not a universal codegen promise. Native full ratios are near one, not a proof of zero regression; recognition has 128 KiB smaller object and 9.17% lower geometric mean instruction count, worst ratio 0.986809. No elapsed-time, RSS bounds, Native guarded stack, engine stack, or recognition-only Wasm evidence. The generated source approach still duplicates compiled implementation when both types are used; binary size impact in that use case and production generator design need separate evaluation. No new production feature, default, or formal admission.

Raw SHA-256: `8c9374461562f1078a21d97c29fb7d5faf125e5e57a6588f1d319732b5dbfc1e`. Gzip SHA-256: `31ad55f8659e8535edb9b3add3287dde839554d403d1a7528c706f808b3278ed`. API report SHA-256: `ea8a43d0ec84938e6161fc46d14438507f3cba12fd219c340caafad9e7e78ae9`. Replay:

```sh
p=benchmarks/memo-layouts-20261209
python3 scripts/bench_recognition_core_v3.py --replay --timing "$p/exact-dcae4b1/timing.json.gz" --report "$p/post-pr62/recognition-v3-d753399.json.gz"
python3 scripts/check_recognition_core_api_v3.py d753399b1bcf0fc2dfeb0b18dd4f813b6c74e804
```

## Concrete recognition v3 retained-pool and dual-linkage experiment

Exact preregistered revision `376ce60c1227a3cc4c102756bfc9488aa6599db3`.
Compare unmodified baseline, separated full type, and recognition type,
all 12 KiB memo. Parse-only pool harness is matched except type import.
All six permutations repeated twice (12 blocks, 36 fresh processes),
each holding 0/64/256/1024 boxed instances simultaneously; 28 fixed parse
rows assigned cyclically and all 1024 retained parsers revisited with
semantic checks. Read Linux smaps_rollup RSS, Anonymous, and PSS.
Report descriptive within-process increment medians and paired ranges,
not confidence bounds; independence is not established. Object-residency
sanity check, exact semantics and balanced ordering required.

Measure actual stripped release executable file sizes for the matched
parse-only pool examples and the two-mode CLI example. The latter keeps
two boxed objects live and executes all 56 parse/AST rows; full-only
control uses LojbanParser for both and mixed binary uses RecognitionParser
for parse, LojbanParser for AST. Compare complete linked executable sizes,
not individual function sizes or universal downstream binary sizes.
All temporary sources generated from exact archived v3 transformation.
Nine synthetic regression controls cover matched harness, block plan,
object and resident geometry, semantic and output checks. No timing,
stack or formal Pareto/admission claim.

```sh
CARGO_NET_OFFLINE=true CARGO_BUILD_JOBS=2 python3 scripts/bench_recognition_resources.py --revision HEAD --timing benchmarks/memo-layouts-20261209/exact-dcae4b1/timing.json.gz --report /tmp/recognition-resources.json
```

Execute at the exact preregistered revision.

## Completed concrete recognition resource screen

Exact measurement revision `376ce60c1227a3cc4c102756bfc9488aa6599db3`, UTC 2026-12-11T14:11:36.424967+00:00 to 2026-12-11T14:12:58.982056+00:00. All 12 balanced blocks, 36 pool processes, 36,864 retained-parser reuse outputs and 168 dual-mode semantic checks passed. All nine regression controls and fixed replay passed.

| Configuration | Object B | Median anonymous increment B (1024) | Median B/parser | Pool executable B | Dual executable B |
|---|---:|---:|---:|---:|---:|
| baseline | 144792 | 151019520 | 147480 | 771424 | 759584 |
| separate_full | 144792 | 151019520 | 147480 | 771424 | 759584 |
| recognition | 13720 | 14049280 | 13720 | 710944 | 1131952 |

Recognition-only pool reduces the median within-process anonymous increment by 136,970,240 B (130.625 MiB, 90.697%) at 1,024 live objects. The paired observed ratio range is [0.093002441, 0.093029563]; identical or near-identical page-quantized observations are not zero true uncertainty or a confidence bound. No claim of single-process peak RSS or parser-exclusive heap. The parse-only pool example executable is 60,480 B smaller (-7.84%); the dual-mode executable is 372,368 B larger (+49.02%). Both control executable sizes are unchanged. This exposes the cost of duplicated compiled grammar in a combined-use binary, not a universal size penalty. The dual workload uses two boxed parser instances in all configurations; no mixed pool residency, timing, guarded stack or code-sharing benefit is established. Scope is Linux/x86_64, exact toolchain, 12 KiB memo layout, finite fixed workload; no production changes or formal adoption.

Raw SHA-256: `60e661e6b19c716bd514b07f531bf485fccdf5345fa7e15a714d2cb248cd14e6`. Gzip SHA-256: `47414480f5df1561eb72ddf7f456f5556ef38de05e483798015d0ce973feaef5`. Replay:

```sh
p=benchmarks/memo-layouts-20261209
python3 scripts/bench_recognition_resources.py --replay --timing "$p/exact-dcae4b1/timing.json.gz" --report "$p/post-pr62/recognition-resources-376ce60.json.gz"
```

## Concrete recognition v3 prospective Native timing screen

Exact measurement revision `1fa13066658fd7d89d4667cd99a6199e609a9efe`.
All three 12 KiB configurations use matched parse-only runners; the
baseline and separate full control also use matched AST-only runners.
The recognition-only type is not asked to record AST. Separate fresh
processes, each reuse one parser over the fixed 28 rows in that mode.
Twenty-four blocks in four seeded shuffled strata of six, each with
all six parse permutations, three of each AST order, and three of each
mode order. Five processes per block. Reference batch lengths retained.
Each row has three warmup batches, seven measured batches and 64
individual observations. Timing includes loop/check overhead and
excludes construction and IO. All final semantic outputs validated.

The fixed comparison family has 112 paired case ratios (three parse
pairs and one AST pair, each over 28 cases). Per block use the ratio of
median batch times per call; form conditional 95% family-wise
order-statistic median intervals and propagate monotonically to
equal-case geometric mean and worst case. IID blocks are not established;
balanced ordering and repeated runs on one host are not independent
replication. No formal nonregression margin or adoption. Individual
nearest-rank quantiles are descriptive; zero observations are retained
and unresolved ratios not fabricated. Nine regression controls cover
schedule, matched runners, missing/invalid observations and semantics.

```sh
CARGO_NET_OFFLINE=true CARGO_BUILD_JOBS=2 python3 scripts/bench_recognition_timing.py --revision HEAD --timing benchmarks/memo-layouts-20261209/exact-dcae4b1/timing.json.gz --report /tmp/recognition-timing.json
```

Execute at the exact preregistered revision.

## Completed concrete recognition v3 timing screen

Exact measurement revision `1fa13066658fd7d89d4667cd99a6199e609a9efe`, UTC 2026-12-11T14:19:20.414967+00:00 to 2026-12-11T14:21:07.285152+00:00. All 24 blocks, 120 fresh processes, 23,520 batch and 215,040 individual observations completed; all 3,360 case/process final semantics match reference. Zero individual-duration observations: 0. Nine regression controls and fixed replay passed.

| Mode | Pair | Geometric mean [lower, point, upper] | Worst case [lower, point, upper] | Worst point row |
|---|---|---|---|---|
| parse | separate_full_vs_baseline | 0.929760709, 0.978498128, 1.022224259 | 0.993138825, 1.098347999, 1.182723876 | word-invalid, rule 2 |
| parse | recognition_vs_baseline | 0.843199404, 0.888395508, 0.931066788 | 0.944199457, 1.001059481, 1.093255572 | word-valid, rule 5 |
| parse | recognition_vs_separate_full | 0.866372303, 0.908365196, 0.949270197 | 1.003734798, 1.107874200, 1.168727860 | word-invalid, rule 5 |
| ast | separate_full_vs_baseline | 0.946280325, 0.991107012, 1.038305343 | 1.088715552, 1.146801264, 1.228726354 | word-invalid, rule 5 |

Values are ratios of paired per-block median batch times, with conditional 95% simultaneous median intervals over the fixed 112 case family. IID blocks are NOT verified, so neither the intervals nor the equal-case aggregate establish formal performance admission. Recognition versus baseline has a geometric mean point ratio of 0.888395508 (11.16% less elapsed time), but worst point 1.001059481 and upper worst 1.093255572. Against the separated full control the mean point is 0.908365196, worst point 1.107874200. The unchanged full implementation still shows timing variation: neither full control comparison establishes nonregression. Individual-call tails include timer/loop costs and are descriptive, including recognition-vs-baseline worst p99 point ratio 2.684355659. The 28 fixed rows are equally weighted, not a measured workload distribution. No owner-approved guard, independent measurement, construction latency, native guarded stack or engine stack guarantee. No production change, adoption or permanent exclusion.

Raw SHA-256: `e119e41ecab5bbe9143f7d233991274bf405a406d2ad1ca3818036ddfc503218`. Gzip SHA-256: `0a7b9d9d664a4d047ff685f1677926e1595366075cf1b71e35847a5e332143f5`. Replay:

```sh
p=benchmarks/memo-layouts-20261209
python3 scripts/bench_recognition_timing.py --replay --timing "$p/exact-dcae4b1/timing.json.gz" --report "$p/post-pr62/recognition-timing-1fa1306.json.gz"
```

## Concrete recognition v3 guarded Native stack

Exact measurement revision `76afad8e393855f8fb6daa24fd88351f182a920d`.
Matched parse-only and AST-only runners derived from the existing Linux x86_64
SysV alternate-stack harness. Baseline/full each 28 parse + 28 AST rows;
recognition 28 parse rows. Parser object and constructor outside measured
stack; two fresh broad 4 MiB painted probes per row, then successful
page-rounded guarded capacity (doubling on a recorded SIGSEGV, if any).
Paint detects changed bytes only, not read extent or exact minimum SP.
Ten known 8200-byte positive calibrations and ten expected undersized
SIGSEGV controls passed. All 140 rows, 420 successful parser calls,
zero guard-trial failures and semantic mismatches. Nine replay tests passed.

| Configuration | Mode | Maximum observed write lower bound B | Maximum successful capacity B |
|---|---|---:|---:|
| baseline | parse / AST | 25352 | 28672 |
| separate_full | parse / AST | 25352 | 28672 |
| recognition | parse | 16096 | 16384 |

Worst write row nested/rule 0 throughout. Recognition reduces observed
write lower bound by 36.51% and tested maximum successful capacity by
42.86% on these rows. Not an exact high-water measurement, proof of
minimum required stack, constructor stack or universal recursion bound.
No formal admission. Raw SHA-256: `b7c09b98a18703ef031cd323261b306018e11de2b0d75c7ccb45e0b7bb586736`. Gzip SHA-256: `36b424d1671114b260cd508601c446299c4cca40fcb2a4655ddadca761c02f2a`.

```sh
p=benchmarks/memo-layouts-20261209
python3 scripts/bench_recognition_stack.py --replay --timing "$p/exact-dcae4b1/timing.json.gz" --report "$p/post-pr62/recognition-stack-76afad8.json.gz"
```

## Multi-profile CLI packaging pilot (HOLD)

The use-case-specific build policy is in docs/BUILD_VARIANTS.md. Exact Linux x86_64 pilot revision `f6847055f55d1827cd5129d8e3e7f506af862bca`. Three separate offline release CLI builds using isolated archives and target directories. All valid/invalid/stdin controls matched; both full CLIs produced the same AST, recognition explicitly rejected AST (exit 2). Verified all three local executable byte lengths and SHA-256 hashes. The checked-in manifest is metadata only; the local executable bytes are not committed or uploaded. Ten manifest regression controls passed. No production code, default, release workflow or official distribution change.

| Profile | Configured memo B | CLI executable B | AST |
|---|---:|---:|---|
| compact | 12288 | 797328 | yes |
| recognition | 12288 | 725744 | rejected |
| standard | 32768 | 798368 | yes |

Manifest SHA-256: `b4261bf2e5144c7eaaf1313bd8cab4518246561e16d8ff00778f54e0410b393b`. Pilot output sizes are specific to the measured CLI, build and target, not full capability-class admission evidence. CI verifies manifest metadata and separately builds/tests the three profiles without publishing. Cross-platform, production Rust-only integration, complete capability-specific candidate comparisons and independent review remain open.
