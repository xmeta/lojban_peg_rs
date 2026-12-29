# External parser comparison — pilot

Status: **measured pilot; artifact verified by the implementation side; independent
review pending**. Not a full conformance or general performance claim.

## Latest run: 2026-12-29

- [Run 52506711098](https://github.com/xmeta/lojban_peg_rs/actions/runs/52506711098), attempt 1, manual dispatch, successful build, measurement and artifact validation.
- Measured checkout: `998dcff097f1eb76e024decaf6354f44dfd4d661`. Same corpus, pinned external revisions, toolchain (1.100.0), settings and runner CPU model (AMD EPYC 9V74) as the 2026-12-09 pilot.
- Artifact 18139631235, archive SHA-256 reported by Actions: `d752d5e3616be9e0834e7922f28a20a09c50444901ec5f6a00e0d6678995b2bc`.
- Permanent copies: [raw observations](external-results/2026-12-29-run-52506711098/raw.json), [generated report](external-results/2026-12-29-run-52506711098/external-parsers.md), [aggregate JSON](external-results/2026-12-29-run-52506711098/aggregate.json), [file checksums](external-results/2026-12-29-run-52506711098/SHA256SUMS).

The 22-case pilot has 10 common-success cases with 120 timed calls per engine
per case. Across those cases, measured jbotci/PEG median latency ratios are
2001.67–4741.86 and gencmu/PEG ratios are 2848.44–7954.42. These are
workload-specific ratios, not equivalent-work speedup claims. For the simple
17-byte sentence, peak whole-process RSS is 3044 / 24184 / 54560 KiB and
stripped harness size is 1005272 / 24821880 / 10297936 bytes (PEG / jbotci / gencmu).

Exclusions: `text-32` times out in gencmu; `text-128` in jbotci and gencmu;
`y-1024` in gencmu; `vowels-1024` in gencmu ends in a process error (2
replicates) or a timeout (1). PEG reports a resource limit on `nested` and
`vowels-1024`. `bad-cu` is accepted with warnings by jbotci but rejected by the
other two. `symbols` and `nul` are unadjudicated and accepted only by gencmu.
Neither acceptance agreement nor disagreement establishes a reference verdict.

### Change since 2026-12-09

On the common-success cases the PEG AST median is about 1.25–1.9 times that of
the pilot (simple: 1.081 → 1.833 µs), while the external parsers are close to
their earlier values. Callgrind `Ir` of one warm AST parse of the simple and
8-sentence inputs rose by about 58%; bisecting first-parent commits on the
simple input attributes it to PR #129, which made AST work on short inputs stop
growing exponentially (#126) and recorded the slower short-input AST path as a
trade-off. `y-1024` changed from reject to accept (grammar changes since the
pilot). Plain (non-AST) parsing is not measured here.

## Archived pilot: 2026-12-09

- [Run 48249878983](https://github.com/xmeta/lojban_peg_rs/actions/runs/48249878983), job 148117345763, attempt 1, measured checkout `bda8f906c50441c35540a1131b7ae4b1116fcf4b`.
- [Artifact 16259336335](https://github.com/xmeta/lojban_peg_rs/actions/runs/48249878983/artifacts/16259336335), archive SHA-256 reported by Actions: `076d799ee25c957d811e8a66e97a1a9ba5d49f328bfd9eabfa4075579bb79877`.
- Permanent copies: [raw observations](external-results/2026-12-09-run-48249878983/raw.json), [generated report](external-results/2026-12-09-run-48249878983/external-parsers.md), [aggregate JSON](external-results/2026-12-09-run-48249878983/aggregate.json), [file checksums](external-results/2026-12-09-run-48249878983/SHA256SUMS).

The benchmark is separate from production dependencies and internal regression
measurements. See Issue #51 and #43. The first comparison uses Native Rust
release builds of all three parsers, generating their own syntax trees from
the same UTF-8 text.

| Implementation | Source revision / settings |
|---|---|
| lojban_peg_rs | exact benchmark checkout, LojbanText, parse_bytes_ast |
| jbotci | efbca8e3f5aa57f8fa1732f00e9b0f837f9104ce, default dialect, strict morphology + strict syntax |
| gencmu | 0a09450db0c80802a76354b8f6457813d7e0105a, Rust library, lojban/bpfk, default ParseOptions |

The upstream code is obtained at pinned revisions in a temporary directory,
not vendored. The original library sources and contract checks are unchanged;
each adapter is built in a separate Cargo workspace using path dependencies.
Its lockfile is seeded from the pinned upstream lock, and every selected
external package (source, name, version, checksum) must match that lock before
the locked build. The upstream and resolved harness lock hashes are recorded.
Each adapter is type-checked before release code generation. The jbotci
adapter uses the pinned upstream CLI library's compiler recursion limit (2048)
for its generated syntax tree; this does not change parser runtime limits.
Use a new or empty output directory for each measurement or render operation;
existing evidence is never overwritten by a failed rerun.
Both upstream projects have MIT licenses (jbotci also lists
third-party notices); no upstream binaries, dictionaries, models or corpora
are distributed by this harness. jbotci semantic analysis, LSP, dictionary
and embeddings are not exercised. BPFK, CLL and the project's PEG are not
identical; the initial BPFK selection is provisional, not a conformance claim.

## Reproduce

On an isolated Linux x86_64 host with Git, Python 3, GNU time, rustup and network
access for the two pinned upstream sources and Cargo dependencies:

    rustup toolchain install 1.100.0 --profile minimal
    python3 scripts/external_bench/test_run.py
    python3 scripts/external_bench/test_verify_artifact.py
    python3 scripts/external_bench/run.py --output /tmp/external-bench
    python3 scripts/external_bench/run.py --render /tmp/external-bench/raw.json --output /tmp/rendered

For CI measurements, verify the complete artifact against the actual measured
commit and GitHub run ID (not the current branch tip):

    python3 scripts/external_bench/verify_artifact.py --raw /tmp/external-bench/raw.json --report /tmp/external-bench/external-parsers.md --revision MEASURED_SHA --run-id RUN_ID

The comparison workflow is manual or triggered by a PR changing the harness.
It uses a read-only token with no persisted checkout credentials; do not run
untrusted upstream source or build scripts on a host with secrets. The raw
artifact records exact revisions, input bytes/hashes, toolchain, profile,
individual timings, CPU affinity, run order seed, resource limits and statuses.
Native dependency trees are built separately with explicit common release
profile overrides (no LTO, 16 codegen units, stripped); they may still differ
in package-specific flags or implementation defaults.

Each case/engine uses a new single-process run per replicate, shuffled
deterministically. Three replicates of 40 individual calls follow the first
classification call and three warmups. Each call includes classification and
destruction of its result, not stdin/stdout or serialization. Grammar loading
or parser initialization is timed separately. GNU time reports peak process
RSS (including initialization; not incremental heap usage). All runs use
one CPU and the same address-space, stack and wall-time ceilings; process
failure is not proof of a specific resource limit.

Only working-positive cases accepted without warnings by all engines in
every replicate enter the common-success p50 ratio table. A truncated AST,
partial match, grammar rejection, recovered/reported error, ambiguity,
timeout, crash or unsupported case cannot count as a fast successful parse.
The adapters use public APIs with different tree detail, normalization and
diagnostics; this is a workload comparison, not proof of equivalent ASTs.
The jbotci default strict API may normalize or ignore characters: warnings
are separated; unusual inputs are kept outside the comparison until judged.

The pilot corpus has synthetic ordinary, quote, erasure, negative, edge,
scaling and stress cases with working expectations, not independent gold
labels. Full 283-case regression integration, rights-reviewed real corpus,
CLL comparison, a recognition-only mode where equivalent, cold-start and
Wasm comparison, independent adjudication, and release publication are
follow-up work. The README pilot table is provisional, regenerated from the
archived samples; formal acceptance requires independent review. Recheck the
archived artifact without executing parsers:

    (cd benchmarks/external-results/2026-12-29-run-52506711098 && sha256sum -c SHA256SUMS)
    python3 scripts/external_bench/archive_summary.py benchmarks/external-results/2026-12-29-run-52506711098 --check
