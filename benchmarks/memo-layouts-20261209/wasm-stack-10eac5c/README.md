# Wasm stack access / Red Zone follow-up

Measured source: `10eac5c0ecad597f527a0ac30f3cabf6f84a2502`; UTC 2026-12-09 16:19:12–16:22:23. All original and linker-witness module SHA256 values match the corresponding modules in wasm-810037d exactly.

The first probe measured **observed global stack-pointer displacement**, not exact linear stack high-water. LLVM's wasm stack red zone can access memory below SP without setting the global. The extended probe tracks each original scalar load/store's effective address (base + offset) and nonempty memory.init/copy/fill destination and copy source. It records the minimum address below the original linker stack top; other accesses below that boundary, if any, are conservatively included. Scratch locals/globals have no original memory side effects. Successful wasm accesses have in-range addresses; trapped calls fail the experiment. Unknown opcode encodings and unsupported memories/types are rejected. Instrumented modules are not release artifacts or wall-time evidence.

Seven new executable fixtures cover a stack red-zone store without SP updates, typed stores/loads and nonzero offsets, bulk copy source, zero-length fill, and mismatching witness. The red-zone fixture has stack top 64, unchanged global SP, actual store address 48, so the extended probe correctly reports an extra 16 bytes that the old probe misses.

| Observed metric (both modes) | Default | SoA | Packed |
|---|---:|---:|---:|
| Maximum global SP descent | 16096 | 16096 | 16096 |
| Maximum stack-region access extent | 15840 | 15840 | 15840 |
| Maximum combined extent | 16096 | 16096 | 16096 |
| Calls with access extent greater than global SP descent | 0 | 0 | 0 |

All 504 calls agree with the earlier original opcode count, SP observation and semantic summaries. The maximum access and SP observations need not be from the same call. This establishes the combined observed extent for this finite corpus, not an arbitrary-input stack bound or engine/native call stack usage. It does not prove the compiler never uses red zones. Native stack, engine-stack scope, independent block simultaneous intervals, individual latency tails, #62 reconciliation and formal review are separate outstanding items. HOLD.

Reproduce at measured revision with:
```sh
CARGO_NET_OFFLINE=true CARGO_BUILD_JOBS=2 python3 scripts/bench_wasm_stack_access.py --revision HEAD --report /tmp/wasm-stack-access.json
python3 scripts/test_wasm_stack_access_probe.py
```
Replay from evidence revision:
```sh
python3 scripts/replay_wasm_stack_access.py benchmarks/memo-layouts-20261209/wasm-stack-10eac5c/raw.json.gz benchmarks/memo-layouts-20261209/wasm-810037d/raw.json.gz
```
Compressed SHA256: `9e2373bcf35cc6630a2e5448e89057aa1d4e5db6bf36bf38d1c33d9b6237343f`.
Uncompressed SHA256: `af22a739dd18a187272c62a7ffe6740f7b50dcf1cf1604830ac3ce4d71d10176`.
