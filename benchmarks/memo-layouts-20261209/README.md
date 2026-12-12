# Memo-layout experiment (2026-12-09)

Experimental; default layout remains unchanged. Related: #51, #45, PR #63.

## Provenance

- Measured source revision: `2db3b1419e76b2668d3b25dab28852bcd76bded0`.
- AMD Ryzen 7 3700X, Linux WSL2 x86_64, rustc 1.100.1, Node v22.22.2.
- Baseline and SoA: same revision and release profile, without/with `compact-memo`.
- Packed prototype: same revision plus `packed-experiment.patch`. The subsequent opt-in feature is not the exact binary measured here.
- Initial run: 8 parses/batch, 3 warmup batches, 10 samples, no CPU pinning.
- Pinned Native run: CPU 2, all six permutations of the three variants, 3 warmup batches and 10 samples per round. Batch sizes were selected from the initial baseline median (approximately 5 ms, clamped to 8..4096). Per-case ratios are the median of six within-round median ratios. Outputs from the runners matched across variants and rounds (end/error/max_pos/AST/truncated) for all 22 cases.
- Raw files retain timings, capacity, semantic hashes and pinned-run binary/source hashes.

## Results

| Native mode | SoA / baseline | Packed / baseline |
|---|---:|---:|
| parse | 1.0218 | 0.9769 |
| ast | 1.0145 | 0.9876 |
| all | 1.0181 | 0.9822 |

Values are geometric means of the per-case ratios; smaller is faster. Packed improved 15 of 22 cases, with a worst observed regression of 8.6%. SoA improved 11 of 22, with a worst observed regression of 23.4%.

Both compact layouts reported 24,576 bytes instead of 32,768 bytes for the memo table (25% reduction). Initial Native/Wasm outputs agreed in all 22 cases. Wasm linear memory remained 1,507,328 bytes in both baseline and SoA; module sizes were 826,209 and 818,720 bytes respectively. Initial timings were noisy. The packed prototype was not benchmarked on Wasm in this evidence set.

No claim of universal speedup, process RSS reduction, or measured instruction-count reduction. More all-start-rule and adversarial differential tests, exact-head CI, repeated measurements and independent review remain required.

## Reproduction

Initial Native/Wasm comparison:

```sh
python3 scripts/bench_parser.py --baseline 2db3b1419e76b2668d3b25dab28852bcd76bded0 --candidate 2db3b1419e76b2668d3b25dab28852bcd76bded0 --candidate-features compact-memo --require-identical --report initial-native-wasm.json
```

For the pinned experiment, extract that revision into three directories using git archive. In each, copy scripts/parser_bench/native.rs to examples/whole_parser.rs. Build the baseline and SoA using cargo +stable build --release --locked --example whole_parser (add --features compact-memo for SoA). Apply packed-experiment.patch with git apply --unidiff-zero in the third directory and build with the baseline flags. The later opt-in implementation can instead be built using --features compact-memo-packed. Use scripts/bench_memo_layouts_native.py --help for the required paths, initial report, packed source, measured revision, CPU and output arguments.

Raw SHA256:
- initial-native-wasm.json: e43d347915597cb9310922cf8cd74fd4ba5340a08871d211893368289645d1aa
- pinned-native.json: e1292d6b143287b9aa5c66b8b6a2b95a4b7b08318baf0b59dd9089ea4c276ee7
