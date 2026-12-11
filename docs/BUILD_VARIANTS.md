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


### First schema 2 native build (2026-12-12 JST)

Local WSL2 Linux x86_64, exact revision
`e9d9d8c33550c810ff32c5c85814b9453be71a1f`, Rust 1.100.1.
[Fixed manifest](../benchmarks/memo-layouts-20261209/post-pr62/variant-pilot-e9d9d8c.json)
records three actual builds: standard 798352 B, compact 797312 B,
recognition 725728 B. All local artifact hashes and repeat CLI smoke checks
passed; full AST outputs matched, recognition AST rejected. The manifest
can be replayed from Git; executable bytes were verified locally and are
not committed or published. This does not establish a runtime or memory
frontier. Other native targets require their own CI results; all new
profiles remain HOLD and official release policy is unchanged.

### Rust-only recognition staging experiment

The dependency-free host tool in `scripts/recognition_codegen.rs` stages the
same concrete recognition-only implementation as the v3 discovery generator
without running Python. It reads the canonical full parser/grammar, requires
unique transformation anchors, and writes a fresh Cargo project. Do not point
it at a modified source snapshot. The existing full parser and default Cargo
build are unchanged. This is an intermediate integration experiment, not an
accepted public Cargo feature or product profile.

On a native Linux/macOS host, from an exact clean checkout:

```sh
rustc +stable --edition 2021 -D warnings scripts/recognition_codegen.rs -o /tmp/recognition-codegen
/tmp/recognition-codegen . /tmp/recognition-rust-stage
cd /tmp/recognition-rust-stage
cargo +stable build --release --locked --offline --bin lojban-parse --features compact-memo-half,selective-memo-rafsi
```

The output directory must not exist; use an external staging directory.
On Windows use corresponding native paths and executable suffixes.
The CI-only Python checker independently compares all staged Rust/Cargo
inputs byte for byte with the Git snapshot and historical generator, checks
refusal to overwrite, and executes the new and previous recognition CLI
smoke suites. Python remains a test/oracle dependency only for this path.
No generated source or executable is published. Formal adoption remains HOLD.


Local WSL2 evidence at exact generator/checker revision
`5536544e994deee7fe96193e243a37c9007ba39c`: 3 Rust unit tests, 21
staged files matched byte for byte, existing output rejected, offline
native build and CLI smoke succeeded. The 725728-byte recognition
binary SHA-256 matches the previously verified schema 2 Linux binary.
The [fixed evidence record](../benchmarks/memo-layouts-20261209/post-pr62/rust-recognition-codegen-5536544.json)
binds both revisions, generator and artifact digests, and the staged source
hashes. This is a local reproducibility result, not independent review or
evidence of a new Pareto member.

### Direct Cargo native recognition package (HOLD)

The separate experimental, unpublished package at
`experiments/recognition-cli/Cargo.toml` uses a dependency-free Rust build
script and the existing generator. It generates only the recognition core,
plus shared canonical grammar, tables and phonology; it does not compile the
full AST parser into the recognition library. Its only Cargo dev dependency
is the local full parser for differential tests. The root manifest, default
CLI and Wasm implementation are unchanged.

Build each candidate from the repository root into a separate target directory:

```sh
cargo build --manifest-path experiments/recognition-cli/Cargo.toml --release --locked --offline --target-dir target/recognition-12k
cargo build --manifest-path experiments/recognition-cli/Cargo.toml --release --locked --offline --target-dir target/recognition-6k --features memo-6k
cargo build --manifest-path experiments/recognition-cli/Cargo.toml --release --locked --offline --target-dir target/recognition-3k --features memo-3k
```

Each directory contains its own release/lojban-parse-recognition (with
.exe on Windows). The cache geometries are 1024, 512 and 256 packed
12-byte entries, respectively; AST storage remains zero. The capacity
features are mutually exclusive, and disabling the default features is
rejected. The CI builds, tests and smoke-compares the nonzero configurations
on each native target; the CI is nonpublishing. The separate package is
experimental and is not the official default or a formal Pareto member.

The native Linux x86_64 screen `scripts/bench_direct_recognition.py`
uses the fixed historical v3 recognition reference (28 parse rows, 1203
limit rows with fresh/reused calls), matched instruction-counter harness,
calibration and exact Git-archive builds. It compares instruction counts
and object/executable bytes; it cannot prove latency, total RSS, stack,
or statistical dominance. Formal admission remains HOLD.

#### First direct recognition capacity screen (2026-12-12 JST)

Measured at exact revision `ead036bd820591aa54bbb6ed08dabef404cdc52b`
on the local WSL2 Linux x86_64 AMD Ryzen 7 3700X, pinned to CPU 2,
Rust 1.100.1. Raw evidence:
[direct-recognition-ead036b.json.gz](../benchmarks/memo-layouts-20261209/post-pr62/direct-recognition-ead036b.json.gz).

| Candidate | Object B | Memo B | CLI B | Instruction geometric mean vs 12k | Worst row vs 12k |
|---|---:|---:|---:|---:|---:|
| recognition-12k | 13720 | 12288 | 725888 | 1.000000 | 1.000000 |
| recognition-6k | 7576 | 6144 | 725760 | 1.003061 | 1.061916 |
| recognition-3k | 4504 | 3072 | 725296 | 1.007803 | 1.067468 |

All three matched the 28 historical parse rows and all 2406 fresh/reused
limit calls per candidate. Local release differential tests passed for
each capacity (two test functions per profile), and both invalid feature
configurations were rejected. The fixed report is replayed in CI with
negative controls. Replay verifies metadata, raw results and derived
summary, not retained binary bytes (no binaries are committed).

Within these three configurations, the observed object-size and
geometric-mean instruction coordinates are nondominated; this is not
a certified frontier. The new 12k CLI is 160 B larger than the previous
725728 B staged Linux CLI; direct and staged builds still need matched
cross-implementation comparisons. No elapsed-time bounds, retained-pool
RSS, stack or cross-platform performance measurements were made here.
All three candidates remain HOLD; no release or default change.

### Capacity lower-bound screen (2026-12-12 JST)

Five nonzero direct Cargo candidates were measured at exact revision
`0e5adf616e4db93c3168a1168de596b2c52bc1f7`, Linux x86_64 WSL2 Ryzen 7
3700X CPU 2, using the same fixed historical parse and limit corpus.
All five passed 28 normal rows and 2406 fresh/reused limit calls.

| Memo B | Object B | CLI B | Instruction geomean vs 12k | Worst row vs 12k |
|---:|---:|---:|---:|---:|
| 12288 | 13720 | 725888 | 1.000000 | 1.000000 |
| 6144 | 7576 | 725760 | 1.003061 | 1.061916 |
| 3072 | 4504 | 725296 | 1.007803 | 1.067468 |
| 1536 | 2968 | 724224 | 1.015874 | 1.144040 |
| 768 | 2200 | 723888 | 1.076785 | 1.984992 |

The worst observed case at 1536/768 B was the 13-byte saiy case.
1536 B is a plausible knee, not a certified default. The two new
nonzero candidates use features `memo-1536` and `memo-768`; all
capacity features are mutually exclusive. The existing normal CI matrix
now tests the five nonzero candidates. Raw evidence:
[five-capacity screen](../benchmarks/memo-layouts-20261209/post-pr62/direct-recognition-small-0e5adf6.json.gz).

#### Zero PEG memo: rejected under existing semantic gate

`memo-zero` is a diagnostic-only research feature; no AST buffer or PEG
memo entries, but token and vowel-run caches remain. The bounded batch-1
screen at `392e83bd45fe45645e92efbaa32a37902be16a69` matched 28/28
normal rows without timeout. The first matched-batch attempt at
`55ba2058f3c8cbb276ef28b93250a1875b069705` failed aggregation on
limit equivalence. A separate explicit rejected-candidate diagnostic at
`b616453c4b430014b238d33a54f5c4aa28b1404d` reproduced 10 mismatches
in 2406 limit calls (5 rows, each fresh and reused), all resource-limit
transitions; the 12k control still matched all limit calls. No acceptance
condition was changed: v1/v2 still require exact limits, and schema 3
records a FAIL for the zero candidate. Normal rows still matched.

Zero memo object 1432 B, CLI 696832 B, instruction geomean 2.548778x,
worst row 435.897742x (saiy); these are descriptive instruction counts,
not wall-time speedups. The rejected limit rows involve blari'o (lujvo,
BRIVLA and text), coi (text), and mi saiy klama (text), at recursion
limits 4, 8, 15 and 16. Do not include zero in the accepted candidate
set or normal release matrix. No change to the canonical parser or
official release/default. Replay of this negative experiment is not
a successful semantic gate.

Raw evidence: [bounded](../benchmarks/memo-layouts-20261209/post-pr62/recognition-zero-bounded-392e83b.json.gz)
and [matched negative diagnostic](../benchmarks/memo-layouts-20261209/post-pr62/recognition-zero-diagnostic-b616453.json.gz).

All nonzero points remain HOLD. Actual runtime, RSS/stack, pool scaling
and cross-implementation/cross-platform Pareto comparisons are outstanding.

### Direct recognition runtime and retained-pool comparison

Measured revision `a17224ee0dfcdd7b9260a8d997f295c9f5b38f4c` on WSL2
Linux x86_64, Ryzen 7 3700X, CPU 2. The 25-block order was fixed before
measurement; each candidate occupies each of the five positions five
times. Timing and pool runners are generated from the existing historical
parse-only harness transformations. Each candidate is built in a separate
exact Git archive with the same locked offline release recipe. Each block
runs five fresh timing processes (reused parser, 28 rows, seven measured
batches and 64 individual-call observations per row), then five separate
fresh pool processes with 0/64/256/1024 live heap-allocated parsers.

| Memo B | Geomean time ratio vs 12k | Conditional simultaneous 95% interval | Worst row point | Worst row upper | Median anonymous increment at 1024 (B) |
|---:|---:|---:|---:|---:|---:|
| 12288 | 1.000000 | reference | 1.000000 | reference | 14049280 |
| 6144 | 0.998191 | [0.945965, 1.051916] | 1.236995 | 1.364144 | 7753728 |
| 3072 | 0.989553 | [0.937062, 1.041795] | 1.146388 | 1.325810 | 4608000 |
| 1536 | 1.005789 | [0.943609, 1.061811] | 1.126479 | 1.174728 | 3031040 |
| 768 | 1.069393 | [1.018004, 1.128859] | 1.917884 | 1.976000 | 2244608 |

All 24,500 batch samples and 224,000 individual observations were retained;
all 128,000 retained-pool reuse checks matched the fixed reference.
Anonymous increments at 1024 are whole-process smaps measurements
relative to the process's own zero-object snapshot, not peak RSS or
parser-exclusive memory. All three RSS/Anonymous/PSS quantities at each
count are recorded. Pool medians and ranges are descriptive.

The ten pairwise comparisons form a fixed 280-row family. Order-statistic
intervals are conditional on independent identically distributed block
ratios, an assumption not established on this single host. The balanced
schedule does not prove IID. No unconditional confidence claim, admission
or speed guarantee follows. The 3k mean point is smaller than the 6k/12k
means with less retained memory, but its intervals against them include 1
and other metrics differ; do not delete the larger candidates on these
point estimates alone. The 1536 B candidate has promising memory/time
balance; 768 B incurs a substantial worst-case time cost (saiy).

Raw evidence: [runtime and pool screen](../benchmarks/memo-layouts-20261209/post-pr62/direct-recognition-runtime-a17224e.json.gz)
(SHA256 `165125ef4909428274287d0be599036f3e278f00f17778b30532d5204e3332cf`).
The verifier rederives the complete summary from raw observations and
exact Git source identities; binary hashes are recorded, not retained
binary verification. The normal CI replays this evidence and negative
controls, not a new performance run. Native guarded stack measurements,
constructor/CLI end-to-end timing, broader workload and cross-host
replication remain outstanding. All candidates remain HOLD; zero remains
rejected. No official default or release change.
