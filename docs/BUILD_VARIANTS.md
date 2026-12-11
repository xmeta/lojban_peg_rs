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

Pilot: scripts/build_experimental_variants.py builds native artifacts from
exact git archives. The schema 2 pilot binds the native rustc host/target,
binary extension, Cargo recipe, complete Rust source/Cargo input inventory,
and generator/driver hashes. The same three profiles run independently on
Linux x86_64, Windows x86_64 MSVC, macOS arm64 and macOS x86_64 in a
nonpublishing CI matrix; each job verifies local bytes and reruns CLI smoke.
These are requested test targets, not claims of successful builds. The
original Linux-only schema 1 manifest remains readable.
The pilot uses the measured v3 Python development-only generator; it does
not change production sources. No tags, releases, uploads or official
assets. Output directory must be new. All artifacts remain experimental/HOLD.
Production Rust generation, formal Pareto admission and distribution
integration remain separate acceptance work.

```sh
CARGO_NET_OFFLINE=true CARGO_BUILD_JOBS=2 python3 scripts/build_experimental_variants.py --revision HEAD --output /tmp/lojban-experimental-builds
```

Run with Python 3.12+ and a native stable Rust toolchain; cross-compilation is rejected.
Do not publish pilot outputs. Production release workflow remains unchanged.
