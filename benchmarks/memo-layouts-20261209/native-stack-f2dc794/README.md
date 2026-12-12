# Guarded Native stack-region experiment, provenance-bound rerun

Measured revision `f2dc79476684d7fc7fdbf5088c6b441ad708c9b3`, UTC 2026-12-09 16:37:47–16:38:56. The old exploratory run without environment binding is not used as formal evidence. The new run has the same complete provenance record as the v2 timing run (salted host/boot binding, CPU 2, toolchain, architecture, OS, configuration and source inventory). External Cargo config and recorded build overrides are rejected. Before/after provenance matches. Source/grammar/Cargo files unchanged from the timing revision. The alternate-stack harness is separately compiled and binary hashes and both paints/all attempts are recorded.

The Linux x86_64 SysV harness places the parser and input outside a private mapped alternate stack. It paints accessible pages and observes changed bytes; two paints help avoid accidental value equality. A known assembly callback writes at top-8200, verifies that extent and a too-small accessible region fault for both paints/all three layouts. Each of 56 mode/input cases is run in two fresh processes with 4 MiB accessible stack, then again with a reduced guarded capacity. All 504 parser calls succeeded and their semantic summaries match the previous timing rows; no failed parser guard trials. Calibration additionally has six successful and six intentionally faulting calls. No core dumps generated.

| Both parse and AST | Default | SoA | Packed |
|---|---:|---:|---:|
| Largest observed changed-byte extent (lower bound), B | 30024 | 25848 | 30024 |
| Largest successful guarded capacity, B | 32768 | 28672 | 32768 |

Do not interpret the changed-byte extent as exact SP depth, or the successful capacity as a rigorous upper bound on arbitrary input or transient SP movement. Reads, restored bytes, skipped guard regions and engine stack are not measured by paint. The guarded capacity result is limited to this harness and finite input set. No changes to production code or adoption. Formal HOLD.

The replayer checks recorded Git source digests, exact timing hash, provenance link (mismatch is explicitly separate environment), full corpus and semantic summaries, calibration, trial order, capacities and aggregates. Eight positive/negative synthetic tests passed. Replay is arithmetic/record validation, not independent hardware execution.

Reproduce at measured revision:
```sh
CARGO_NET_OFFLINE=true CARGO_BUILD_JOBS=2 python3 scripts/bench_native_stack.py --revision HEAD --timing benchmarks/memo-layouts-20261209/exact-dcae4b1/timing.json.gz --report /tmp/native-stack-v2.json
```
Replay at evidence revision:
```sh
python3 scripts/replay_native_stack.py benchmarks/memo-layouts-20261209/native-stack-f2dc794/raw.json.gz benchmarks/memo-layouts-20261209/exact-dcae4b1/timing.json.gz
```
Compressed SHA256: `d13a8f3f5e159ec781943005da67dc040cdfefec8c396178afe5cb470e57eeab`.
Uncompressed SHA256: `a1f9f55e99dafe2275620edcc8018e06fe3c1c298976eae83ed8cbdb7b6cf75c`.
