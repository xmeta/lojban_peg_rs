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
