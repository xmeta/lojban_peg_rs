# Archived hosted evidence, exact push e31b91a

Source revision `e31b91a1b55993d28edc30f10abba97bcbf22542`, workflow [48708338242](https://github.com/xmeta/lojban_peg_rs/actions/runs/48708338242). All three jobs succeeded. PR run [48708340698](https://github.com/xmeta/lojban_peg_rs/actions/runs/48708340698) independently reported identical aggregates at its merge revision; this archive contains only the exact push run.

The original three ZIP files were downloaded on the development machine via authenticated GitHub CLI and their SHA256 values checked against the API digests. Each original JSON was extracted without modification and losslessly recompressed using gzip -n -9.

| JSON | Artifact ID | Original ZIP SHA256 |
|---|---|---|
| half-wasm-screen |16484691478|d443da4875278e52652586e79b99cd519494a3654b6cfebbba72dda08c08b66d|
| layout-limits |16484323244|7bddeedabc5bb4a1ab0e6dc4ee3e0b951b287253c6bb2086b2bb735f6419bfd7|
| rule-inventory |16484487347|f0bfd9fdbdcfcc6c6dd514d52abf60f6b5cb0dc1e31412db36d959fb008e5ce7|

| JSON | Uncompressed SHA256 | Compressed SHA256 |
|---|---|---|
| half-wasm-screen |49cf092a6534790d90b40f7a73da1dc36c61c75703919806d8ea56108a0fce2e|19c4466c55f3302baf5dcd52ba5ad7e30f3fd20a31ec3cfffe33442cd5940125|
| layout-limits |3a3591389eab71f247f00c67e063afb2b70fb1b329dbb80d9ad60a76120d2077|b7329baaa31c25bc438c2a1804382d30cce2dfadba74194093afc7183133cb91|
| rule-inventory |050aa586fb1706ff6a60a5fc647b13aeba429d2c9bd5df6996de5b2a186ae558|d0d7d0963de3e4abc1983b3eeca71abc69725ead4ca7a0c88e85a3ad7d61db20|

Local replay checks exact source hashes, corpus, semantic results, capacities, counts and aggregates: 672 Wasm calls; 2,406 rows per layout, 33,684 fresh/reused calls, zero recorded/recomputed differences. Regenerated inventory from historical revision 1d09c4b equals the archived JSON byte-for-byte: 251 mapped IDs, 177 observed, unknown zero, five negative controls, same three candidates. The first conflicting-hash test fixture assumed an overlapping inventory; corrected by explicitly introducing an overlapping Cargo.toml record and patching the expected inventory, leaving production verification unchanged.

```sh
p=benchmarks/memo-layouts-20261209/hosted-e31b91a
python3 scripts/replay_memo_ci_evidence.py --revision e31b91a1b55993d28edc30f10abba97bcbf22542 --wasm "$p/half-wasm-screen.json.gz" --limits "$p/layout-limits.json.gz" --timing benchmarks/memo-layouts-20261209/exact-dcae4b1/timing.json.gz
python3 scripts/audit_memo_rule_inventory.py benchmarks/memo-layouts-20261209/profile-1d09c4b/raw.json.gz benchmarks/memo-layouts-20261209/exact-dcae4b1/timing.json.gz --report /tmp/rule-inventory-replay.json
gzip -cd "$p/rule-inventory.json.gz" | cmp - /tmp/rule-inventory-replay.json
```

Hosted Wasm results are not Native hardware measurements; the separate local screen is archived under half-e31b91a. Replay is verification of records, not an independent execution of the original experiment, and finite tests do not prove arbitrary-input resource equivalence. No admission or default change.
