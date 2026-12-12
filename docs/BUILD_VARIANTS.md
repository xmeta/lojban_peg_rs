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

### Direct recognition guarded stack and equal-capacity hash screen

Both measurements use revision
203e45c5444a1495568c60f7b2f90920501c6e50 on WSL2 Linux x86_64,
Ryzen 7 3700X CPU 2, with isolated locked offline Cargo builds.

All five existing nonzero direct-recognition capacities returned the
reference semantics on all 28 parse rows, with two broad paint probes
and one successful guarded trial per row (420 successful parser calls).
Ten positive/negative calibration pairs passed; no parser guard trial
failed. The largest observed changed-byte extent was 16096 B (nested
input) and the largest first successful capacity was 16384 B for every
capacity. This measures parse-only stack writes with parser object,
constructor and input outside the alternate stack; it is not an exact
stack pointer measurement, proof of a minimum or arbitrary-input bound.
The raw stack evidence is
[direct-recognition-stack-203e45c.json.gz](../benchmarks/memo-layouts-20261209/post-pr62/direct-recognition-stack-203e45c.json.gz)
(SHA256 4ec80ff80ff2b635ae7173dba8a9508b7c671a8ace7b2fb8d88bb7fa060c48c0).

The current direct-mapped 128-slot index uses the low seven bits of
wrapping position/rule products combined by XOR. For fixed rule (position),
positions (rule IDs) differing by a multiple of 128 necessarily alias.
This algebraic aliasing property motivates, but does not prove, a
workload-specific collision problem. Two diagnostic variants preserve
the full key match, entry count, grammar and replacement policy:

- High: use bits 25..31 of the XOR of position*2654435761 and
  rule*2246822519 (wrapping u32 arithmetic).
- Fold: XOR the original mixed value with its shifts by 8 and 16,
  then retain its low seven bits.

Both are opt-in features restricted to memo-1536 and are mutually
exclusive. They are not release profiles or new defaults. The normal
native experiment CI also builds and differential-tests both diagnostic
variants to prevent bit rot, and refuses invalid feature combinations.

| Index | Object B | CLI B | Geomean retired instructions vs existing 1536 | Worst row vs existing 1536 | Limit mismatches |
|---|---:|---:|---:|---:|---:|
| Existing | 2968 | 724224 | 1.000000 | 1.000000 | 0 |
| High | 2968 | 724720 | 0.998225 | 1.015815 | 0 |
| Fold | 2968 | 727600 | 1.041500 | 1.155705 | 0 |

All four configurations (including the separate 12k control) passed
28 normal rows and 2406 fresh/reused limit calls per configuration.
High lowers the geometric mean by 0.1775% but increases code size
and some per-row instruction counts; it is HOLD, not a validated
improvement across objectives. Fold is dominated by the existing
1536 candidate for the observed object size, CLI size, geomean and
worst relative instructions; exclude Fold from adoption. Neither is
a measured elapsed-time or cache hit-rate improvement. Actual hit,
same-generation eviction, and reuse-distance measurements are still
outstanding; the aliasing proof is not a trace or causal attribution.
Further exploration should prioritize access-trace-guided placement,
replacement/associativity and selective memoization, with exact
limit-gate preservation and a fresh paired timing run for survivors.

Raw hash evidence:
[direct-recognition-hash-203e45c.json.gz](../benchmarks/memo-layouts-20261209/post-pr62/direct-recognition-hash-203e45c.json.gz)
(SHA256 0488e563017f9e46851c2a6779da82818cfe2eb08bdd5d230cc3eba33d504447).
Historical schema 1–3 summaries remain unchanged; schema 4 reports
explicit semantic gate and relative-to-1536 instruction ratios.
Both reports are replayed by CI with tamper controls. No changes to
canonical parser, official default, release or formal admission.

### Direct recognition memo access trace and trace-guided policies

The opt-in memo-trace instrumentation records one event per actual packed
direct-map lookup or store: operation (ordinary lookup / pure lookup /
store), slot index, requested full 64-bit key, and resident key before
the operation. Each of the 28 parse rows starts in a fresh process with
a new parser. The bounded diagnostic fails instead of truncating at
2,000,000 events per invocation. No trace field or hook is present in
ordinary builds. The verifier independently replays the actual slot
contents, hash mapping, generations and counts. It also retains per-rule
counts, evicted rule IDs, and repeated-key lookup intervals per trace.
A same-generation conflict miss may be a first access to the key; it
must not be equated to a capacity-induced repeated miss.

Measured revision bd243a32cc4ccae8033087e7f4937a31956ee7f0, Linux x86_64
WSL2, Ryzen 7 3700X CPU 2. All 112 ordinary parse results matched the
fixed reference; 207090 actual lookup/store events were captured.

| Configuration | Lookups | Hits | Same-generation conflict misses | Repeated-key misses |
|---|---:|---:|---:|---:|
| 12k | 26179 | 704 | 21311 | 4 |
| 1536 | 26295 | 755 | 23883 | 69 |
| 1536-high | 26253 | 719 | 23787 | 63 |
| 1536-fold | 26265 | 716 | 23861 | 78 |

The long-text row alone had 21517 lookups and one hit in 1536. Rules
11 (r_BRIVLA_clause), 227 (r_selbri_impl), 262 (r_sumti_impl),
268 (r_sumti_6_impl), 276 (r_tanru_unit_2_impl), 278 (r_term_impl)
accounted for 13848 lookups and 13848 stores but zero hits in the
discovery trace. This motivates an experiment, not a general
proof that the rules can be left unmemoized. For the fixed observed
1536 stream, the two-choice shadow simulated 780 hits rather than
755 actual hits. This counterfactual is explicitly not a measured
alternative-parser hit rate: the event stream changes with the policy.

At revision b60ad77b90abda914faaf3d71b37aa7f28031aeb, two diagnostic
features were evaluated with uninstrumented instruction probes.
memo-two-choice pairs the original primary slot with idx XOR 64,
checks both full keys, updates a matching slot, otherwise prefers a
different-generation/empty slot, otherwise overwrites the primary.
memo-skip-stream skips lookups and stores of the six above rule IDs.
Both retain 128 packed slots and are restricted to memo-1536, with
other experimental policies and tracing refused.

| Policy | Object B | CLI B | Geomean instructions vs 1536 | Worst row vs 1536 | Limit mismatches |
|---|---:|---:|---:|---:|---:|
| Existing | 2968 | 724224 | 1.000000 | 1.000000 | 0 |
| Two-choice | 2968 | 744384 | 1.157880 | 1.393563 | 0 |
| Skip-stream | 2968 | 729248 | 1.010400 | 1.088825 | 2 |

All four configurations (including the 12k control) matched the 28
normal parse rows. Each was measured on 2406 fresh/reused limit calls.
Two-choice matched the fixed limit reference but increased instruction
cost and binary size, hence is excluded from adoption on these observed
objectives. Skip-stream failed the unchanged semantic gate: row 809
(input coi, text rule 0, recursion limit 8) returned RecursionLimit
instead of success, for both fresh and reused parsers. It also increased
the geometric-mean instruction count. It is excluded from adoption.
These are research diagnostics, not release variants. No new runtime
or retained-pool comparison is claimed for them. In particular, a
discovery trace with zero hits at the normal recursion limit does not
authorize removing memoization at other limits.

Raw traces and policy measurements:
[trace](../benchmarks/memo-layouts-20261209/post-pr62/direct-recognition-trace-bd243a3.json.gz)
(SHA256 c20ae5e94425cd1d426547eaeaf7630a646aad26a12a2ac4c49e0c64298cbcfb)
and
[policy](../benchmarks/memo-layouts-20261209/post-pr62/direct-recognition-policy-b60ad77.json.gz)
(SHA256 625615150188d2a2a2da02b1131ca9c49b05830a412e8d1263a7520c2f9f926e).
Schema 5 explicitly records rejected diagnostic limit observations;
schemas 1–4 are replayed with their historical results. A replay of
negative evidence does not turn the semantic gate into a pass.
Further work should first assess expanded held-out structured inputs
and resource-limit equivalence of the existing 3k/1536 candidates,
rather than repeatedly tuning policies on the discovery corpus.
The canonical parser, normal default, release and admission remain unchanged.

### Expanded differential gate supersedes the small-capacity HOLD screen

**Admission update (2026-12-12 JST):** the previous HOLD statements for
6 KiB, 3 KiB, 1536 B and 768 B recognition capacities are superseded
by FAIL on the expanded semantic gate. Do not select or publish any
of these capacities as equivalent-capability release profiles. They
remain experimental diagnostics only. 12 KiB is the sole surviving
direct-recognition capacity in this expanded screen, still HOLD for
formal admission. The official standard parser/default is unchanged.

The prospective measured revision is
6612b95af5cae8320befae866dfdb7d31653e5cc. The exact same-revision standard
32 KiB full parser is the regression reference, not an independent
grammar oracle. The corpus generator fixes seed 202612120939, extracts
597 cmavo from the committed grammar and uses generated lexical,
context, pair, morphology, mutation, composition, nesting and position
boundary inputs plus committed public regression fixtures. Exact
(rule,input) pairs from the historical 28-row and limit benchmark are
excluded, and the resulting 5615 pairs are deduplicated. This is an
expanded prospective corpus, not a claim of independently held-out data.
Each pair receives all eleven recursion limits (1,2,4,6,8,12,16,24,32,64,128)
with rotated ordering, reused and fresh parser calls, exact comparison
of end, error and max_pos, and empty/nontruncated AST assertions.
Each configuration runs 61765 rows/123530 calls; 741180 total calls,
including the standard reference. The separate harness uses an ample
test thread stack and does not alter the configured parser limit.

| Recognition memo | Object B | Calls differing from standard | Distinct affected inputs | Limits with differences | Expanded gate |
|---|---:|---:|---:|---|---|
| 12288 | 13720 | 0 | 0 | none | PASS |
| 6144 | 7576 | 234 | 117 | 12 | FAIL |
| 3072 | 4504 | 244 | 122 | 12 | FAIL |
| 1536 | 2968 | 1222 | 611 | 12,16,24 | FAIL |
| 768 | 2200 | 1274 | 637 | 4,8,12,16,24 | FAIL |

Every difference is a transition from no resource error in the
standard to RecursionLimit in the candidate. Among those calls,
234/244/1216/1236 respectively were accepted by standard but not the
smaller candidate. No differences at limit 128 or between fresh and
reused results were observed. This does not waive the failures at
other limits. Examples (text start rule, limit 12):

- 6 KiB: zo le cu valsi
- 3 KiB: zo o cu valsi
- 1536 B: mi si cadzu
- 768 B: sauy (standard rejects without resource error)

The low-limit outcome may depend on retained memo hits and
reevaluation, but the causal mechanism requires targeted traces.
Do not redefine the recursion-limit contract or interpret default
limit equivalence as universal equivalence. Next investigate smaller
exact-key storage with the same effective 1024-entry placement and
generation semantics, rather than further reducing capacity; test
any replacement against all previous and expanded witnesses.
No performance result is claimed for the new corpus. All hash and
policy diagnostics are outside admission pending their own expanded
gate; prior rejected diagnostics remain rejected.

Raw evidence:
[direct-recognition-expanded-6612b95.json.gz](../benchmarks/memo-layouts-20261209/post-pr62/direct-recognition-expanded-6612b95.json.gz)
(SHA256 f348977f76fc960b82c269f44b67bbf7619cf5e096ede43f33dde0bc64c306ec).
The verifier reconstructs the corpus and exact source identity and
rederives all mismatch counts. CI replays the evidence and runs
positive/negative verifier tests; it additionally executes the
new witness regression at 12 KiB on the native matrix. Replay
success is not evidence that any rejected capacity passed, nor is
the witness subset a fresh full expanded run on other targets.

### Exact 1024-entry compressed-key screen

Measured revision 767c38ad725c5b5dd0ea29e2cd6f269f94190c64.
The existing 1024-slot index is unchanged. For a fixed 10-bit rule ID,
the low ten position bits are determined by the slot, because the
position multiplier is odd and hence invertible modulo 1024. The
remaining 22 position bits and ten rule bits form an exact u32 tag
within a bucket. Each new policy keeps full generation information in
the temporary u64 key and clears validity on every generation change.
A stale-generation store must invalidate its target bucket, not leave
a current resident there. This preserves the observable current-key
cache transitions under the stated generation/key invariants.
The clear policy reserves i32::MIN as the empty value (grammar results
are -1 or nonnegative positions). The bitmap policy uses 128 bytes of
validity bits instead of clearing all 8192 bytes of entries.

| Policy | Memo B | Object B | CLI B | Instruction geomean vs 12k | Worst ratio |
|---|---:|---:|---:|---:|---:|
| Full-key 12k | 12288 | 13720 | 725888 | 1 | 1 |
| Key clear | 8192 | 9624 | 751064 | 1.853104 | 9.897979 |
| Key bitmap | 8320 | 9752 | 730400 | 1.182566 | 1.440410 |

All three configurations matched 28 normal rows and 2406 limit calls.
The expanded screen (schema 2) reran all 5615 rule/input pairs at
eleven recursion limits with both fresh and reused parsers, against
the same-revision standard full parser. All four configurations
including standard matched all 123530 calls each (494120 total).
No fresh/reused discrepancy was observed. The prior smaller-slot
failures remain failures; neither new policy reduces slot count.
The two new policies are diagnostic features, not released variants.
Key bitmap saves 28.9% of object bytes but costs 18.3% more retired
instructions on the geometric mean; key clear saves another 128 bytes
but is much costlier. Both remain HOLD; no elapsed-time, RSS or stack
measurement has been made for them.

Raw evidence:
[expanded](../benchmarks/memo-layouts-20261209/post-pr62/direct-recognition-key-expanded-767c38a.json.gz)
(SHA256 500192ce48444c371960371a45ea5a643860a2dcb05e933ace1ee9bc5d064fbe)
and [instructions](../benchmarks/memo-layouts-20261209/post-pr62/direct-recognition-key-instructions-767c38a.json.gz)
(SHA256 1b8d97ad9d03e81cd2fa92f2d4cf79bc0ac13836132cadfafeb907396f352d8b).
The original schema 1 expanded screen and schemas 1-5 instruction
screens remain replayable. Native CI also checks both new diagnostic
features, the full-key cache model, key reconstruction and rejected
feature combinations. The model test retains stale entries between
ordinary generations and clears on wrap, as in the full-key layout.
The two compact builds emit an unused legacy Slot::ZERO warning;
it is not a correctness failure. No canonical parser or release change.

### Compact key epoch class with exact large-position fallback

The memo-key-epoch diagnostic retains the 1024-slot placement and
full temporary key. It stores a 12-bit nonzero epoch in the high
bits of the compact tag, leaving ten rule bits and ten high position
bits for positions below 2^20. The omitted ten low position bits are
recovered as before from the bucket and rule. The internal epoch
increments at every logical generation transition; on wrap the
entire table is invalidated before the epoch is reused. If a tag
does not fit the low 20 bits, all current-epoch entries are decoded
in place to their full 32-bit bucket-local tags and stale entries
discarded. This lossless migration does not skip the triggering
write or evict another current slot. The full-tag mode uses the
MIN value sentinel until the next generation resets the table.
Stale-generation stores invalidate their destination. Current
lookup semantics require the full logical key generation to match
the parser's generation; no claim about arbitrary stale-key lookups
as a public API is made. These are diagnostic policies.

| Policy | Memo/control B | Object B | CLI B | Instruction geomean vs 12k | Worst |
|---|---:|---:|---:|---:|---:|
| 12k control | 12288 | 13720 | 725888 | 1 | 1 |
| Key clear (earlier screen) | 8192 | 9624 | 751064 | 1.853104 | 9.897979 |
| Key bitmap (earlier screen) | 8320 | 9752 | 730400 | 1.182566 | 1.440410 |
| Key epoch | 8196 | 9632 | 748616 | 1.221498 | 1.578605 |

Epoch object size includes four bytes of extra enclosing-struct
alignment padding; instruction schema 7 checks exact object
geometry rather than assuming identical non-memo overhead.
The first instruction run at 03bfad9 aborted at the old geometry
assertion, and was repeated at 388c439 with the corrected check.
No source of parser behavior changed in that correction.

Expanded schema 3 at 03bfad97ec752386b7340637341681926dde29e4:
all three builds (same-revision standard, 12k and epoch) matched
123530 calls each, 370590 total. This is the same expanded corpus,
not new independent holdout evidence. At
388c4395eb88684269197f87aed7471cb488b37d, both recognition builds
matched all 28 normal rows and 2406 fresh/reused limit calls.
The epoch object is 29.80% smaller than 12k and 120 B smaller than
bitmap, but increases retired instructions by 22.15% over 12k.
The previous bitmap screen showed 18.26% overhead and smaller
binary; the tiny 120 B object advantage does not establish a useful
product improvement. Comparisons of bitmap and epoch use separate
matched-control measurements, not paired runtime data. Keep epoch
HOLD, low priority, and do not change default/release. No new elapsed
timing, RSS, stack or cross-host evidence. The legacy unused
Slot::ZERO warning remains. The next priority is to compare surviving
12k/bitmap candidates on a larger representative workload with
paired elapsed timing, constructor/reuse cost and retained RSS;
avoid more speculative micro-optimizations unless a measured
bottleneck justifies them. Prior rejected candidates remain rejected.

Raw evidence:
[expanded](../benchmarks/memo-layouts-20261209/post-pr62/direct-recognition-epoch-expanded-03bfad9.json.gz)
(SHA256 a25637ce45040570dfbafd84aff1d101ace4761d81f88f04af278e198c3ef11c)
and [instructions](../benchmarks/memo-layouts-20261209/post-pr62/direct-recognition-epoch-instructions-388c439.json.gz)
(SHA256 6976d7e57baf6167ec8d79adeba76a66a55638530361440af9d83cbc386cde03).
Model tests cover 200000 generated cache operations, reconstruction,
stale writes, epoch wrap with untouched entries, the exact class
boundary and in-place fallback. This does not establish full parser
generation-wrap equivalence for arbitrary input sequences. Native
CI includes the epoch diagnostic and two new rejected feature
combinations; replay validates both new reports and negative controls.

### Paired practical recognition workloads: twelve-KiB versus bitmap

Measured revision 005db44d9da995742c60477eaff8337c032db863.
The fixed plan compares the same 1024-bucket 12 KiB full-key and
8320 B bitmap-key recognition policies, with the same-revision
standard full parser as a correctness reference. The 243 synthetic
rows comprise 48 short compositions and 48 morphology inputs sampled
from the existing expanded corpus, 12 generated long texts (up to
7036 bytes), and 135 simulated editing steps (prefixes, deletions
and replacements). These are not usage telemetry or independently
held-out examples. Editing performs a full parse, not incremental
parsing. The standard parser's accepted row counts are 41, 5, 12
and 55 respectively; none returned a resource error at the default
recursion limit of 128. Overlapping historical reference rows are
also checked against their archived limit-128 semantics.

The prospectively fixed 24 blocks use 12 orders of each orientation,
on WSL2 Linux x86_64 CPU 2. Each configuration has a fresh timing
process and a separate pool process per block. Each timing process
records seven measured batches after three warmup batches for each
of nine metrics. Constructor/drop batches contain 1024 heap-boxed
construct/drop operations with black_box; parse batches repeat their
group four times, checking end, error, max_pos and empty AST.
The fresh parse mode includes heap construction and destruction;
reuse retains the parser across rows and batches. All timed parse
calls are checked against the process's warmup semantics, which in
turn match standard. The timed work includes semantic checks, not
process startup or actual editor integration.

| Metric | Bitmap/12k paired median time ratio | Conditional simultaneous 95% interval |
|---|---:|---:|
| Construct/drop | 0.1141 | [0.1095, 0.1163] |
| Short composition, reuse | 1.2730 | [1.1889, 1.3836] |
| Short composition, fresh | 1.0236 | [0.9418, 1.1171] |
| Morphology, reuse | 1.1276 | [1.1066, 1.2239] |
| Morphology, fresh | 0.3979 | [0.3678, 0.5612] |
| Long text, reuse | 1.0930 | [1.0258, 1.1709] |
| Long text, fresh | 1.0892 | [1.0474, 1.1234] |
| Editor edits, reuse | 1.0589 | [0.9744, 1.1084] |
| Editor edits, fresh | 0.5234 | [0.5071, 0.5824] |

Four equal-weight groups give a reuse geometric-mean ratio
1.135322 [1.070872, 1.217585] and fresh ratio
0.694180 [0.654920, 0.800275]. The fixed family is nine paired
metrics; the intervals require IID blocks, not established here.
The construction-only median-of-block-medians per operation is
913.70 ns for 12k and 103.63 ns for bitmap. This large difference
is specific to the compiled construct/drop harness (allocation,
initialization and optimizer effects not separately isolated).
It is not a constructor speed guarantee across builds or hardware.

| Retained count | 12k median anonymous increment B | Bitmap median anonymous increment B |
|---:|---:|---:|
| 64 | 884736 | 630784 |
| 256 | 3522560 | 2510848 |
| 1024 | 14065664 | 10006528 |

Pool snapshots retain all heap objects and reparse every object
with the next input in the mixed sequence after the final snapshot.
All 49152 reuse checks match the reference. At 1024 objects the
paired median anonymous-increment ratio is 0.711415. RSS, Anonymous
and PSS increments are retained in the raw evidence; these are
descriptive process-level increments, not peak or parser-exclusive.
The 3024 measured timing batch observations and all pool snapshots
are archived in
[practical](../benchmarks/memo-layouts-20261209/post-pr62/direct-recognition-practical-005db44.json.gz)
(SHA256 58c12e6182f8a9e2333c7e246145611a5e0c05809604e86287de0f4a0ff9ff6b).
CI replays the evidence and negative controls.

This is evidence for a workload trade-off, not a formal adoption:
12k is the stronger reuse-speed candidate, bitmap is the smaller
retained-memory candidate and may benefit short fresh parses.
There is no universal speed claim for bitmap (long fresh parses
were slower). Prefer 12k as the provisional general recognition
candidate, and bitmap as a separate memory-oriented candidate;
neither is an official release profile. The exact use-case
guardrails, independent replication/approval and formal Pareto
admission remain outstanding. No standard/default changes.

### Recognition-only evidence registry and local candidate packaging

The current_recognition_status.py report is a separate read-only registry
for the direct native recognition capability class. It is not the
historical three-layout or current seven-layout full-parser admission
protocol. Nine fixed compressed reports are hash-checked and replayed.
The current production source inventory must equal the practical
measurement revision's inventory; a changed implementation fails closed.
Historical observations are tied to their measured revisions, not
automatically treated as fresh measurements on the current HEAD.
The registry has thirteen candidates: six rejected on observed semantic
failures and seven HOLD. Only recognition-12k and recognition-key-bitmap
are allowlisted for this local packaging experiment. Other HOLD
diagnostics do not acquire an admission decision merely because the
selected pilot is smaller. Prior performance exclusions from exploration
are distinct from formal Pareto domination. All formal release and
admission flags remain false.

From an exact clean checkout, on a supported native host with Python 3.12+
and stable Rust:

    python3 scripts/current_recognition_status.py
    CARGO_NET_OFFLINE=true CARGO_BUILD_JOBS=2 python3 scripts/build_recognition_candidates.py --output /tmp/recognition-candidates
    python3 scripts/build_recognition_candidates.py --verify /tmp/recognition-candidates/manifest.json --run-smoke

Use a new directory outside the repository; on Windows use equivalent
paths and the native Python command. The two direct Cargo builds use
separate exact Git archives and separate target directories. Names include
capability/profile, experimental status and native target; the Windows
suffix is .exe. The manifest binds revision, toolchain, source inventory,
fixed evidence IDs, Cargo recipes, configured memo capacity, byte length,
SHA256 and valid/invalid/stdin/AST-refusal smoke observations. Verification
checks directory membership, artifact digests and, when explicitly
requested on a matching native host, executes trusted locally built
binaries. Verification currently requires the exact manifest revision
checked out, even for a documentation-only successor. This is local
integrity evidence, not external attestation or binary reproducibility
across machines. Existing output, mismatched source, unexpected profiles,
features, paths, bytes or official-release claims are rejected.
No automatic publication or release changes are introduced.

Local exact-revision 0f5596a7f1960597a765e405436ba10e77df634d
Linux x86_64 pilot:

| Artifact | Bytes | SHA256 |
|---|---:|---|
| lojban-parse-recognition-12k-experimental-linux-x86_64 | 725888 | 2a9fc9c671a8c2e236eba69e862cd1a859269165189a4414fcf02c2ba6b10673 |
| lojban-parse-recognition-key-bitmap-experimental-linux-x86_64 | 730400 | 23bc733bf39d2434b6774881ba5a2923d6f79657e0714bc00c32b0e6bb50ef01 |

Both local builds and separate manifest/file/smoke verification passed;
the existing-output refusal passed. The manifest is archived as
[recognition-candidates-0f5596a.json](../benchmarks/memo-layouts-20261209/post-pr62/recognition-candidates-0f5596a.json).
Binary files are not committed or released. The registry and manifest
tests passed 13/13. CI adds replay/negative controls and a Linux-only
package build and verification; the existing four-native-platform direct
build and differential matrix is retained. The preceding exact HEAD
aa962b8a423e7669f60b2c469601f830e88deaa4 passed all six workflows and
the four direct native profile jobs. That is cross-platform functional
coverage, not cross-host performance replication.

#### Proposed acceptance sequence (not owner-approved numerical policy)

1. Hard correctness: retain exact output and resource-limit semantics,
   complete independent grammar-oracle and large-input/rollover coverage,
   and ensure AST requests are refused by recognition profiles.
2. Compare within the same capability, ABI, target and declared workload.
   For reuse-oriented work measure per-workload elapsed and tail cost,
   memory and code size; for fresh-oriented work include construction
   and disposal; for retained pools measure memory separately.
3. Before a new measurement, obtain owner-approved guard thresholds,
   workload definitions/weights and default-selection rules. Do not
   derive a threshold retrospectively from observed candidate results.
   Require independent replication and justified simultaneous bounds.
4. Formal Pareto membership requires resolved hard gates and evidence
   excluding domination by the other eligible candidates, including
   unresolved diagnostics where relevant. Unknown metrics are not zero
   and conditional bounds are not verified intervals. The current
   registry intentionally cannot certify a frontier or choose a default.
5. Require exact HEAD CI and independent review; preserve the existing
   default and release until formally authorized. After integration,
   verify main regression separately.

The reuse and memory/fresh roles are provisional, not public build APIs.
Numerical regression tolerance and resource limits remain explicitly
unapproved; no default change is authorized by this document.

### Real public-API generation wrap and input boundaries

Local exact test revision 015df00ef8ee88cae8923d3af4429bd05cc2c57a,
WSL2 Linux x86_64. The new boundaries integration tests change no
production parser source. They run in the native CI matrix for 12k,
bitmap and epoch (the latter remains a lower-priority diagnostic).

- Absolute generation wrap: start with a fresh parser, seed a successful
  cmavo parse, perform 4194302 empty lujvo lexical parses and compare
  every result with the standard parser, then parse a changed input
  under the original start rule at the reused generation number.
  Lexical starts advance generation exactly once. Compare end, max_pos,
  resource error and the fresh parser's result, then check subsequent
  text/erasure and lexical recovery. This uses the public API rather
  than modifying private generation fields. It is a finite reachable
  sequence, not exhaustive wrap correctness.
- Actual large positions: place a predicate at offsets 1048575, 1048576
  and 1048577, parse the entire input, replace its five-byte suffix with
  six different same-length mutations, compare with standard and fresh
  recognition, and require an observable mutation difference. Parse a
  dense 1080008-byte repeated-sentence text and verify subsequent
  recovery. This exercises real long input, not synthetic cache keys.
  The initial test wrongly assumed that punctuation alone must be
  rejected; the standard grammar accepts the punctuation case. The
  revised test requires a genuine observable difference without
  asserting an unsupported rejection.
- Actual input-length boundary: allocate a valid zero-initialized
  MAX_INPUT_LEN+1 byte vector (2147483584 bytes) and place a lexical
  prefix at its start. Test lengths 2147483582, 2147483583 and
  2147483584, compare standard and recognition, assert the over-limit
  error and normal recovery. This intentionally uses a lexical start
  and does not scan or physically touch the whole allocation; it is
  not a 2 GiB dense-input throughput or RSS measurement. No fake
  oversized slice or unsafe code. The test is ignored by default to
  avoid memory pressure on ordinary CI runners; locally it was run
  sequentially after a memory preflight (4443428 KiB available).

All three configurations passed both ordinary boundary tests (6/6)
and the explicitly enabled allocation test (3/3). The record
[recognition-boundaries-015df00.json](../benchmarks/memo-layouts-20261209/post-pr62/recognition-boundaries-015df00.json)
binds revision, test source, production inventory, commands and
observed test-output extracts with original local log hashes.
Full original command logs remain local. This record is not an
attestation or independently reproduced acceptance. Previous
measurement-source identity is unchanged. No formal admission,
default, release or performance result changes.

### Recognition candidate comparison to the independent PEG interpreter

Measured revision 7fb2cc9c957566e848da3aedb9eb32aa72a9230e.
The existing Python byte PEG interpreter directly evaluates the committed
grammar, with stateful quotation annotations enabled and an exact memo
table per input. It does not call Rust recognition code or depend on
the generated Rust lookup tables. It is an independent implementation
of a **shared specification**, not a separate CLL/BPFK dialect oracle
or an independently administered gold corpus. The existing external
jbotci/gencmu comparison remains unadjudicated; its input strings are
used here only as additional seeds, not imported expectations.

The fixed prospective plan deduplicates 589 inputs, checks all seven
public starts (4123 rule/input pairs), and uses a fresh interpreter
per pair. It includes 434 fixed pairs, 119 short external-pilot pairs
and 3570 new-seed arbitrary-byte/generated pairs. All 4123 oracle
evaluations completed. The native builds use exact Git archives,
locked/offline Cargo, the same expanded harness, and recursion limit
128; each pair is parsed with fresh and reused objects. The standard
full parser is the reference for max_pos and resource limits (the
interpreter does not define these diagnostics). Consumed prefix,
not just boolean acceptance, is compared with the interpreter.

| Config | Calls | Oracle matches | Complete-input matches | Oracle mismatches | Resource limits |
|---|---:|---:|---:|---:|---:|
| Standard | 8246 | 8244 | 374 | 0 | 2 |
| Recognition 12k | 8246 | 8244 | 374 | 0 | 2 |
| Recognition bitmap | 8246 | 8244 | 374 | 0 | 2 |

All 24738 native observations match the standard reference, with
no fresh/reused differences. The two limit calls in each config are
the reused and fresh invocations of the same 236-byte nested text
from the external pilot. The interpreter consumes all 236 bytes;
Rust returns -1, RecursionLimit, max_pos 132. These are neither
grammar-rejection verdicts nor matches to the unbounded interpreter.
They remain explicitly unresolved by that comparison, and the
oracle gate is HOLD. This screen does not change resource limits.

Three mutation controls demonstrate sensitivity: removing the a
vowel class rejects klama under gismu; removing CU_clause rejects
mi cu klama; removing the closing quote equality annotation accepts
the otherwise rejected zoi gy hello xy. These mutate only the
reference grammar in memory, not product code.
The report contains all expected prefixes, native raw observations,
full findings, source/harness/binary hashes and measurement provenance.
CI replays the actual independent interpreter, recomputes the summary,
and tests negative controls including a consistently forged oracle
and summary. The evidence registry adds this tenth fixed report
as shared_specification_oracle_observations, not as authorization.

[Raw report](../benchmarks/memo-layouts-20261209/post-pr62/recognition-peg-oracle-7fb2cc9.json.gz)
SHA256 64e494fc790872f3d1dc22b1a934b3aee3988416ddb188bc08bbaf6791a9daa7.
Local replay tests 8/8 and registry/packaging tests 13/13 passed.
No production sources, default, releases or numerical guards changed.
External specification conformance, independent review and performance
replication remain outstanding; no formal admission is granted.

### External CLL prose-rule screen (gismu shapes and quotations)

Measured revision 6f418c5c6850a3b7d9fa6f866f33d398e1221512.
Unlike the shared-specification PEG interpreter, this prospective
screen generates expectations from external prose rules, without
reading generated parser tables or parser outputs. References:
[CLL 3.6](https://lojban.github.io/cll/3/6/) (medial consonant pairs),
[3.7](https://lojban.github.io/cll/3/7/) (48 initial pairs),
[4.4](https://lojban.github.io/cll/4/4/) (gismu shapes),
[19.9](https://lojban.github.io/cll/19/9/) and
[19.10](https://lojban.github.io/cll/19/10/) (quotation).
Reference pages rechecked 2026-12-12. The cases are project-authored
rule instantiations, not copied third-party corpora or independently
adjudicated gold data.

All 17^3 consonant triples are instantiated in each of CCVCV and
CVCCV with fixed vowels a/e. Initial-pair membership is taken from
CLL; medial legality excludes doubling, mixed voiced/unvoiced pairs
(with the four sonorants exempt), sibilant pairs and the five
explicitly prohibited pairs. There are 48 initial and 179 medial
ordered allowed pairs. The 23 quotation cases include ZO with and
without a word, LU with explicit or end-of-text elided terminator,
LOhU with and without LEhU, and matching/mismatching ZOI delimiters.

| Group | Positive rows | Negative rows | Matches per build (fresh + reuse) |
|---|---:|---:|---:|
| CCVCV | 816 | 4097 | 9826 |
| CVCCV | 3043 | 1870 | 9826 |
| ZO | 4 | 1 | 10 |
| LU | 6 | 0 | 12 |
| LOhU | 3 | 3 | 12 |
| ZOI | 3 | 3 | 12 |
| Total | 3875 | 5974 | 19698 |

Standard, 12k and bitmap each match all 19698 calls (59094 total)
at recursion limit 128, with zero resource errors, zero standard
differences and zero fresh/reuse differences. The experiment used
locked offline exact-archive builds on WSL2 Linux x86_64. The
measurement took 355.16 s; this includes builds and host contention,
not a performance comparison. This is a scoped rule screen PASS
and formal admission HOLD. In particular it establishes neither
dictionary membership nor stress/vowel-combination/semantic/AST
conformance, nor exhaustive CLL/BPFK conformance. No independent
review of the derived expectations has yet been obtained.
The verifier preserves discrepancies as HOLD rather than silently
adjudicating dialect differences or counting limit errors as valid
negative results.

[Raw report](../benchmarks/memo-layouts-20261209/post-pr62/recognition-cll-6f418c5.json.gz),
SHA256 2cd91ecc1b33130c18f1656c203411dadddf1290ab98cb3c3c7553bf5a7f903a.
Replay tests 10/10 and registry tests 13/13 passed locally. CI checks
the fixed report hash, regenerated rule-derived case inventory,
raw observations, and negative controls. The registry adds the
eleventh report under external_rule_observations, without changing
its formal admission flags or outstanding gates.
Production sources and the official default/release remain unchanged.
Cross-host performance, tail/peak resource evidence, owner-approved
guards and independent review are still needed. The CLL rule screen
does not resolve the earlier unbounded PEG oracle recursion-limit
witness; that record is retained.

### Hosted exact-revision replication (experimental, no admission)

The dedicated Recognition practical replication workflow repeats the
original 005db44d9da995742c60477eaff8337c032db863 practical experiment
on Ubuntu 24.04 x86_64 using a detached worktree at that exact measured
revision, not the new workflow commit. It uses the original fixed
24-block schedule, input set, locked offline recipes and semantic checks.
The job has read-only repository permissions and does not publish binaries.
The replica report, comparison and run metadata with SHA256SUMS are the
only uploaded experiment files. Retrieve the artifact before its 30-day
expiry and archive verified raw evidence separately.

The comparison script replays both reports, checks fixed baseline SHA256,
exact revision, source inventory, input/standard semantic equality and
distinct measurement data. CPU model/flags, toolchain and binary identity
are reported separately; differing salted host bindings alone are not
evidence of physically distinct machines. A hosted virtual CPU is not an
independent reviewer. No cross-host pooling or causal hardware-only claim
is made, and unresolved conditional intervals stay unresolved.
The script also reports descriptive p95 and maximum of normalized batch
averages for each metric on each host. These are **not** individual parse
latency percentiles, worst-case bounds, peak RSS or stack measurements.
Those require separate measurements. No approved guard or official
default/release change is introduced.

Reproduce the comparison after obtaining a raw report:

    python3 scripts/test_compare_recognition_hosts.py
    python3 scripts/compare_recognition_hosts.py --replica /tmp/replica.json.gz --output /tmp/comparison.json

The test suite's fabricated second report is solely a negative/positive
verification control, not a measured replica. Formal admission remains HOLD.

#### Hosted replication result — run 48945448805

The exact-practical-replication job 150540077422 completed successfully
on 2026-12-12 (attempt 1, workflow HEAD d1c4d3d633eb7e77978175cb8006ca999d4b8c5b).
The measured revision remains 005db44d9da995742c60477eaff8337c032db863.
The runner reported AMD EPYC 9V74, Linux 7.0.0-1020-azure, versus the
local Ryzen 7 3700X/WSL2. Rust 1.100.1 and Cargo 1.100.1 identities
match; the three harness binary hashes differ. The compared builds
therefore have the same source/recipe and reported toolchain, not
bit-identical binaries. Both runs have 3024 measured timing batches
and 49152 successful retained-pool reuse checks. The fixed input
set, schedule and standard reference observations match.

| Metric | Local bitmap/12k median | Hosted bitmap/12k median |
|---|---:|---:|
| Construct/drop | 0.1141 | 0.1741 |
| Short composition, reuse | 1.2730 | 1.2720 |
| Short composition, fresh | 1.0236 | 1.0203 |
| Morphology, reuse | 1.1276 | 1.3007 |
| Morphology, fresh | 0.3979 | 0.4480 |
| Long text, reuse | 1.0930 | 1.1545 |
| Long text, fresh | 1.0892 | 1.1324 |
| Editor edits, reuse | 1.0589 | 1.2342 |
| Editor edits, fresh | 0.5234 | 0.6008 |

All nine median directions agree; all seven locally resolved
conditional interval directions also agree. The hosted intervals
for short fresh composition and reused editor edits exclude one,
unlike the local intervals. This is a descriptive comparison under
the pre-existing conditional IID assumption, not verified joint
confidence across environments. Equal-group geometric means
(reuse) 1.1353 and 1.2391, (fresh) 0.6942 and 0.7468.
Both runs report median anonymous increments at 1024 retained
objects of 14065664 and 10006528 bytes respectively (bitmap/12k
paired median 0.711415). This is retained process memory, not peak RSS.
The comparison JSON also preserves p95/max of batch averages, not
single-call tails.

The downloaded original ZIP and all four members are archived in
[hosted-practical-48945448805](../benchmarks/memo-layouts-20261209/post-pr62/hosted-practical-48945448805/).
[Actions run](https://github.com/xmeta/lojban_peg_rs/actions/runs/48945448805),
[artifact 16604399013](https://github.com/xmeta/lojban_peg_rs/actions/runs/48945448805/artifacts/16604399013).
Actions reported ZIP SHA256 c5c7f58ba73a9cc139f47fd99fad212b0b60c3ec514f6331f540a4f2fed3bcd8,
matching the download. All internal checksums and run identifiers
were verified locally, and recomputed comparison JSON was byte-for-byte
equal to the hosted result. The fixed archive verifier and three replay/
tampering tests are included in memo CI. No original evidence replaced.
The observed trade-off supports separate provisional use cases, but
does not establish a complete formal frontier. Owner-approved guards,
per-call latency tails, peak RSS and stack comparison, and independent
review remain outstanding. No production/default/release changes.
