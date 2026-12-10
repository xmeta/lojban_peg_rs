# Precomputed exact-tag deterministic-work screening

Measured revision `4ac90473298745c50404030d0d44dba6fb160a30`, UTC 2026-12-10 06:33:54–06:37:05. Same exact revision, CPU 2, fixed corpus and fresh provenance before/after. Four selected layouts (default, packed, tag v1, precomputed tag v2); SoA excluded from this targeted hypothesis test, not from formal admission. Native hardware retired user-mode instructions (parser plus identical loop/check overhead) and original unweighted Wasm opcodes; not elapsed time. 56 case/mode rows, 3 samples each, 672 counter samples and 672 Wasm resource calls. All semantic summaries agree with fixed reference; each hardware sample positive and enabled==running. Calibration counts 60041 and 600040 for each layout. The first default calibration enabled time is longer than other calibration calls, not a wall-time comparison.

| Metric | Default | Packed | Tag v1 | Tag v2 |
|---|---:|---:|---:|---:|
| Memo bytes |32768|24576|16384|16384|
| Wasm file bytes |826209|817010|815106|817209|
| Wasm linear bytes |1507328|1507328|1507328|1507328|
| Observed Wasm stack region bytes |16096|16096|16096|16096|
| Native parse instructions / default |1|.995312|1.154095|1.133642|
| Native AST instructions / default |1|.995352|1.148937|1.130287|
| Wasm parse opcodes / default |1|.993474|1.109939|1.142569|
| Wasm AST opcodes / default |1|.993682|1.106895|1.138181|

Equal-case geometric mean of median counts per case; same batch per Native comparison. Tag v2/v1: Native parse .982277, AST .983767; Wasm parse 1.029397, AST 1.028265. Worst tag v2/default case ratios 1.269121, 1.268489, 1.366482, 1.366482 respectively. The precomputed representation decreases Native work slightly but increases Wasm work and file size over tag v1. Neither tag improves both memory and computation vs default. Do not infer formal dominance between tag versions or full Pareto membership from this screening. Native object/stack/RSS, engine stack, elapsed time, individual tails, independent bounds, owner guard, and post-#62 comparison remain unmeasured for this revision. HOLD; retain default.

The follow-up CI correction is formatting and explicit dependent Cargo feature flags for the direct-rustc oracle, not a production algorithm change. Earlier exact source remains reproducible. No independent approval of this evidence yet.

Reproduce at measured revision:
```sh
CARGO_NET_OFFLINE=true CARGO_BUILD_JOBS=2 python3 scripts/bench_precomputed_tag.py --revision HEAD --timing benchmarks/memo-layouts-20261209/exact-dcae4b1/timing.json.gz --report /tmp/precomputed-tag.json
```
Replay at evidence revision:
```sh
python3 scripts/replay_precomputed_tag.py benchmarks/memo-layouts-20261209/precomputed-4ac9047/raw.json.gz benchmarks/memo-layouts-20261209/exact-dcae4b1/timing.json.gz
```
Compressed SHA256: `b8138a25c7905783d36443f0bc63e6e91fe0c1f73aada64243254e374a399386`.
Uncompressed SHA256: `1ecbe38a903f67c662a5ad5d520a6170b08ab9dea62eed6dc792daeea5f9d3ff`.
