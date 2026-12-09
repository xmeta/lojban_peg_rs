# Wasm dynamic opcode and linear stack experiment

Measured revision: `810037d4a0dd904ea5cd26e804ca62c688610a0b`. WSL2 AMD Ryzen 7 3700X, 2026-12-09 15:43:50–15:44:47 UTC. Rust and Node versions, build recipes, file inventory, original/witness/instrumented module hashes and raw per-call results are in raw.json.gz.

For each layout the original Release module was built from a Git archive. An otherwise identical witness build exports the linker __stack_pointer; the instrumenter refuses differences outside export/custom sections, imports/start functions, unexpected global layout and unsupported instructions. On these binaries the witness confirmed the sole mutable i32 global is the stack pointer (initial value 1,048,576). The instrumenter adds separate global counters, not memory allocations or source edits to the parser. It counts executed original opcodes except else/end structural delimiters, including executed branches and calls; records the minimum value assigned to the linker stack pointer, and checks restoration on return. The engine validates both modules. These are not wall-clock measurements, native hardware retired instructions, or the engine's own native call stack. A finite-corpus linear-stack high-water observation is not a bound for arbitrary inputs.

All three original Wasm SHA256 values exactly equal the corresponding binaries in exact-dcae4b1/timing.json.gz. All 504 instrumented per-call semantic summaries agree with the prior timing evidence and the original module on the same long-lived request sequence. Three calls per row, 56 rows per layout, all seven start rules. The same corrected v2 corpus is used. The instrumented binary is never published as a product.

| Metric | Default | SoA | Packed |
|---|---:|---:|---:|
| Memo bytes | 32768 | 24576 | 24576 |
| Linear memory bytes | 1507328 | 1507328 | 1507328 |
| Observed max linear stack bytes, parse and AST | 16096 | 16096 | 16096 |
| Dynamic original opcode ratio, parse | 1 | 1.055207 | 0.993474 |
| Dynamic original opcode ratio, AST | 1 | 1.048877 | 0.993682 |
| Worst per-case median opcode ratio, parse | 1 | 1.290623 | 1 |
| Worst per-case median opcode ratio, AST | 1 | 1.289205 | 1 |

The nested resource-limit case reaches the observed linear stack maximum in both modes for all layouts. Ratios are geometric means of per-row median-count ratios. Packed shows a small instruction-count advantage and no observed per-case median-count regression; no claim of speedup, statistical uncertainty bounds, or formal admission. Native exact peak stack, simultaneous uncertainty, per-call latency tails, resource contracts, integration with #62, and independent review remain. HOLD.

## Reproduction and verification

```sh
CARGO_NET_OFFLINE=true CARGO_BUILD_JOBS=2 python3 scripts/bench_wasm_resources.py --revision HEAD --report /tmp/wasm-resources.json
python3 scripts/test_wasm_resource_probe.py
python3 scripts/replay_wasm_resources.py benchmarks/memo-layouts-20261209/wasm-810037d/raw.json.gz benchmarks/memo-layouts-20261209/exact-dcae4b1/timing.json.gz
```

For exact historical build checkout the measured revision first. Replayer is in the subsequent evidence commit. It checks Git file inventory, original binary equality, prior per-row semantic summaries, and recomputes the recorded aggregate. It is not an independent reproduction of dynamic counts from compressed raw evidence. Rebuilding and executing the instrumenter is required for that.

Compressed SHA256: `87de0f722c18ba0d654abc2267ddc36053e8f433e3749ede412461966f9b091b`.
Uncompressed SHA256: `0ae8f65c680e38569d6fa5919febeb689882288ce4664829720a3999360b37f2`.

**Scope correction:** the historical 16,096 B observation is global SP displacement only. The Red Zone limitation and same-binary effective-address experiment are documented in [wasm-stack-10eac5c](../wasm-stack-10eac5c/README.md). The original raw record is unchanged.
