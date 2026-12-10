# Packed memo rule profile (exploratory)

Measured revision `1d09c4b5c6b5721efa0c41014d10a05698e45e19`, UTC 2026-12-10 06:50:27–06:51:36. Fresh provenance binding, matching before/after. Isolated Git archive with instrumented lib.rs; no production counter fields, no timing inference. Packed layout only. New parser per case/mode. Each memo_get/memo_get_pure counts a query and returned Some as a hit, memo_set counts stores. Only packed configuration is used, avoiding nested lookup double counting. Full logical keys identify rule IDs. The 56 semantic summaries match the fixed historical corpus.

76,656 queries, 1,470 hits (1.9177%), 75,186 stores. 96 observed rule IDs have zero returned hits. **The pooled rate is workload-weighted, not a general cache-hit probability.** The long-text parse/AST rows account for 21,517 + 43,024 queries (84.20% of queries) and 1 hit. Nested parse/AST have 265 queries and 14 hits each; nested input is NOT the dominant contributor. Other workloads can benefit substantially: saiy parse 214/437 hits, AST 246/499.

Conservative initial eligibility: pure lookup, no syntactic loops, at most two explicit rule calls, observed nonzero queries and zero hits. Three rules satisfy it: stressed_CCV_rafsi (250; 38 queries), CCV_rafsi (17; 32), r_hyphen (219; 2). 72 queries total (0.094%); do not predict large improvements from removing these alone. Static source classification does not prove bounded transitive cost. High-traffic recursive/stateful rules are not selected. Fresh held-out/adversarial and resource-limit tests remain necessary.

The replayer verifies Git source hashes, reconstructed instrumented source and harness hashes, rule inventory, all semantic summaries and counter totals. No claim of independent execution or formal admission.

Reproduce at measured revision:
```sh
CARGO_NET_OFFLINE=true CARGO_BUILD_JOBS=2 python3 scripts/profile_memo_rules.py --revision HEAD --timing benchmarks/memo-layouts-20261209/exact-dcae4b1/timing.json.gz --report /tmp/memo-profile.json
```
Replay:
```sh
python3 scripts/replay_memo_rule_profile.py benchmarks/memo-layouts-20261209/profile-1d09c4b/raw.json.gz benchmarks/memo-layouts-20261209/exact-dcae4b1/timing.json.gz
```
Compressed SHA256: `4613535ff2e1565d7cd3d2c496beb65db05171f26d857d2dc3bc8752d8667039`.
Uncompressed SHA256: `9cb913f76bba0b32f5cfd5613969a2f3f0d7e2033a5e4c190c1f0de7108fda85`.
