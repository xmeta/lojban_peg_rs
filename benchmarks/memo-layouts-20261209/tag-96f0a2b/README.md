# Four-layout tagged memo pilot

Measured revision `96f0a2b6e6d9a464457051a13caf89bc96e09cfb`, UTC 2026-12-10 06:04:32–06:13:27. Fresh provenance binding with matching before/after record. All four builds from the same fixed Git archive and tested on CPU 2 for timing. The prior three-layout Wasm sizes and opcode ratios reproduce but their binary hashes differ from the earlier measurement; no mixed-revision comparison or historical admission claim.

56 case/mode rows, four balanced layout orders, two targets, seven measured batches per row: 12,544 batch samples, 1,792 process-row semantic summaries; 672 original/instrumented Wasm resource calls. All semantic summaries agree with the prior fixed corpus. Retained 114,688 individual timing observations including 10,912 zero values; no individual-tail inference from this pilot. Full source inventory, binary hashes, environment, raw observations and aggregates in raw.json.gz. Integration-test-only follow-up 6db6a15 changed no parser source after measurement started. Earlier capacity assertions missed the new feature; locally fixed integration tests 3/3 (283 cases, 108 KB/400 paragraphs, regressions). Dedicated PR CI on 6db6a15: 62 release tests, all-features lib38, independent PEG 21,000 comparisons/1,999 AST, zero differences/skips/unsupported, three negative controls detected, both Wasm build profiles success.

| Metric | Default | SoA | Packed | Tag |
|---|---:|---:|---:|---:|
| Memo bytes |32768|24576|24576|16384|
| Native object bytes |165280|157080|157080|148896|
| Whole-process observed peak RSS bytes |2838528|2822144|2899968|2850816|
| Wasm file bytes |826209|818720|817010|815106|
| Wasm linear memory bytes |1507328|1507328|1507328|1507328|
| Wasm observed combined stack region bytes |16096|16096|16096|16096|
| Native parse time ratio |1|.977221|.948443|1.063164|
| Native AST time ratio |1|.986840|.968456|1.079560|
| Wasm parse time ratio |1|.955600|.941874|1.011159|
| Wasm AST time ratio |1|.953008|.916525|1.025481|
| Wasm parse opcode ratio |1|1.055207|.993474|1.109939|
| Wasm AST opcode ratio |1|1.048877|.993682|1.106895|

Ratios are equal-case geometric means of median paired point ratios. Tag reduces fixed parser object by 16,384 B (9.91%) but increases observed time in all four strata and original Wasm opcode counts by about 11%. Tag worst case time ratios 1.256565/1.247786/1.226929/1.209281. Packed shows favorable time points, but no simultaneous bounds; earlier 24-block uncertainty remains. RSS includes the harness, not exact parser peak. No Native instruction/stack evidence for tag, no engine-stack measurement, no formal four-way frontier. Neither a default switch nor adoption. HOLD.

A plausible next experiment is to compute the compressed tag once at memo_key rather than recomputing it at lookup and store, preserving full generation validation for stale keys; evaluate class transition clear cost. Not implemented or claimed effective. #62 remains unmerged; post-integration remeasure.

Reproduce at measured revision:
```sh
CARGO_NET_OFFLINE=true CARGO_BUILD_JOBS=2 python3 scripts/bench_tag_pilot.py --revision HEAD --timing benchmarks/memo-layouts-20261209/exact-dcae4b1/timing.json.gz --report /tmp/tag-pilot.json
```
Replay at evidence revision:
```sh
python3 scripts/replay_tag_pilot.py benchmarks/memo-layouts-20261209/tag-96f0a2b/raw.json.gz benchmarks/memo-layouts-20261209/exact-dcae4b1/timing.json.gz
```
Compressed SHA256: `393b0001d46962e445664e9f88382c0fb711c621bbc77af31bddc549d7f08160`.
Uncompressed SHA256: `cea24eab5a5d5749cc33735288919bca122bda18992500aa751fdbfb03112144`.
