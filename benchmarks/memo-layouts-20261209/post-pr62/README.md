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
