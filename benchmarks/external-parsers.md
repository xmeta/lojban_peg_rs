# External parser comparison — pilot

Status: **not measured / not independently reviewed**. No speed or accuracy
claim is made until the three-engine results and raw data have been verified.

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
follow-up work. Results must be regenerated from raw samples and independently
reviewed before adding a measured README table.
