# Use-case-specific Pareto build policy

Owner direction (2026-12-12 JST): support multiple separately compiled
executables when configurations lie on the Pareto frontier. This is an
architecture direction, not acceptance of any particular candidate.

## Scope and candidate registry

Compare only equivalent functionality and target/ABI. Full AST-capable Native,
Native recognition-only, full Wasm, and a possible recognition-only Wasm are
separate capability classes. A mixed-use Native binary is another workload.
Keep the existing seven memo-layout registry and historical evidence intact.
The recognition v3 experiments are a separate discovery registry.

Candidate profiles (names not stable release API):

| Profile | Capability | Memo | Status |
|---|---|---:|---|
| standard | existing Native full | 32 KiB | existing default, unchanged |
| compact-experimental | Native full | 12 KiB half+selective | HOLD |
| recognition-experimental | Native parse only | 12 KiB half+selective | HOLD |
| tiny recognition | Native parse only | smaller packed cache | unmeasured combination |
| full Wasm | existing ABI | existing default | existing distribution, unchanged |
| recognition Wasm | future distinct ABI | TBD | unimplemented |

All existing memo layouts remain in scope for evaluation; these three Native
builds are only the first packaging pilot, not a declaration of the frontier.
The owner has not approved a numerical worst-case guard, resource budgets,
weighting, uncertainty assumptions or tie-break for the default.

## Acceptance and selection

Hard gates: equivalent parsing, errors, max position, recursion and input
limits, fresh/reuse, and AST (where supported), independent grammar oracle,
negative controls, public API/ABI and platform tests, reproducible source
identity, exact HEAD CI and independent reviewer acceptance. Recognition
must explicitly reject AST requests, not silently degrade them.

Among eligible candidates within each capability/target/workload class,
minimize elapsed-time and tail metrics, object size, process peak RSS,
retained-pool memory (distinct workload), stack, linked executable size,
and initialization cost. Report complete metric scopes. Point estimates,
missing metrics or unsupported uncertainty assumptions cannot establish
formal dominance or nonregression. Only verified dominance can exclude a
candidate; unresolved candidates stay HOLD, not accepted or permanently
excluded. Select the default using an explicitly approved nonregression
guard and resource policy; do not equate Pareto membership with a default.

## Build and distribution

Single canonical grammar source; no handwritten duplicate grammar.
Prefer Rust-only production integration, with compile-time specialization.
Separate binaries let unused implementations be eliminated at link time;
a combined binary may duplicate machine code. Cargo feature unification
can affect dependencies, so build each profile in an isolated target
directory/invocation. Do not add a breaking feature-conflict policy to
existing feature combinations without a separate compatibility decision.
Test each advertised profile/target, bind artifact names, capability,
revision, toolchain, features, hashes and smoke checks to a manifest.
Do not overwrite existing assets or bypass current release policy.

Pilot: scripts/build_experimental_variants.py builds local Linux/x86_64
artifacts from exact git archives. It uses the already measured v3
experimental generator (Python, development-only) to avoid changing
production sources. No tag, release, upload or official release asset
creation. Output directory must be new. All artifacts are marked
experimental/HOLD, including the baseline comparator. Production Rust
generation, cross-platform matrices and distribution integration remain
separate acceptance work.

```sh
CARGO_NET_OFFLINE=true CARGO_BUILD_JOBS=2 python3 scripts/build_experimental_variants.py --revision HEAD --output /tmp/lojban-experimental-builds
```

Do not publish pilot outputs. Production release workflow remains unchanged.
