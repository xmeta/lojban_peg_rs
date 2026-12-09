# Proposed pre-registered memo-layout admission protocol v1

Owner direction in #37 and #51: adopt only nondominated configurations; prefer a default that improves both memory and computation. This protocol is a proposal for independent review, fixed before the new three-way measurements. It does not authorize adoption by itself.

## Scope and prerequisites

Compare default, SoA and packed at the same exact revision, on one host, with the same toolchain, optimization, runner, workload, resource limits and CPU affinity. Repeat after PR #62 is integrated. Register all viable candidates, not just the winner. Separate feature-equivalent modes. Verify full seven-rule consumed position, AST, truncation, diagnostics, resource-limit behavior, parser reuse, zero parse-time allocations and zero external production dependencies. Independent oracle and existing full regression/CI requirements remain mandatory. Failures exclude a candidate; missing evidence holds the decision.

## Costs (all minimized)

The manifest for scripts/pareto_admission.py requires:
- Native parser object size, maximum native process RSS (same harness, input and baseline), maximum native stack high-water bytes; Wasm linear memory and stack high-water bytes. Record memo capacity separately; it is not a substitute for total memory. Peak means maximum across the fixed workloads, with uncertainty for noisy RSS. No subtraction of an unmeasured startup baseline.
- Native and Wasm instruction counts and elapsed time, separately for parse/AST. Aggregate equal-case geometric means over a preregistered corpus with identical semantics. Native retired instructions and Wasm instruction counts require documented appropriate tools; they are not interchangeable across targets. Do not infer instruction counts from timings or bytes.
- Worst per-case candidate/default elapsed-time ratio for each of the four target/mode strata, in addition to the aggregate costs. Proposed 5% per-case regression ceiling (1.05) for this experiment; not an owner-specified numerical limit. Review before relying on it for adoption; do not tune it after observing the new measurements.

Use multiple independent balanced rounds, identical per-case batch sizes, warmup, raw timing and memory samples. A batch mean is not an individual-call latency quantile. Record p50/p95/p99 from actual individual-call samples separately when available. Record source, corpus and environment hashes. Repeated timings must be accompanied by simultaneous uncertainty bounds (e.g. conservative family-wise corrected intervals from independently repeated balanced rounds, with methodology independently checked). Do not mark bounds verified based only on a six-round range or an uncorrected bootstrap. Exact deterministic observations use identical lower/point/upper values only when verified. Preserve raw evidence and independent validation. Counter/stack access unavailable means missing, not zero.

## Decision

Each metric has [lower, point, upper], in common units across candidates. Point dominance is diagnostic only. A confirmed dominance relation requires upper(A) <= lower(B) on every cost and strict inequality on at least one. Confirmed nondominance requires evidence ruling out domination by every other eligible configuration (one strict advantage, or exact equality in every cost). Unknown candidates block formal selection, unless they are independently excluded by hard constraints or a confirmed guard violation. Incomplete data, unverified simultaneous bounds, or a guard interval crossing 1.05 yield hold. A point estimate cannot establish admission.

The default candidate must be confirmed nondominated, no worse than the current default on every cost, and strictly improve at least one memory and one compute cost. Among such candidates, minimize the larger of the two groups' worst upper-bound ratios to the baseline lower bound, then minimize the smaller; unresolved ties hold. If no joint improvement is established, preserve the existing default provisionally; do not count this as a new adoption. The script outputs eligibility for independent review, never approval, feature removal or a source change. A formally adopted layout must be re-evaluated as new candidates emerge.

## Evidence schema

JSON object: policy = memo-pareto-v1, baseline = default, revision (40 hex), corpus_sha256 and environment_sha256 (64 hex), candidates with keys default, soa, packed. Each has hard_constraints (true/false/null), simultaneous_bounds_verified (true/false), metrics (names from METRICS; intervals or null), guards (names from GUARDS; intervals or null). The tool validates the structure and decision logic, not authenticity, completeness of the underlying corpus or the statistical method; these must be independently verified before setting the flags. Missing or unverified data deliberately yields hold.

Run: python3 scripts/pareto_admission.py manifest.json
Tests: python3 scripts/test_pareto_admission.py

## Three-way measurement driver

Use `python3 scripts/bench_memo_frontier.py --revision HEAD --cpu 2 --report /tmp/memo-frontier.json` on the clean exact revision. The registered corpus consists of the existing 11 text cases, five quote/erasure/raw-byte/vowel/nesting cases, and valid/invalid words for each of the other six public start rules (28 inputs, 56 mode/input cases). Six balanced orders, 3 warmup batches, 10 samples, a baseline-only pilot sets identical batch sizes (approximately 5 ms, bounded 8..4096). Compare Native and Wasm semantic outputs and collect Native object size and process RSS, Wasm linear memory and raw timings. CPU affinity applies during measurement, not build. The report is exploratory and incomplete until all cases complete. This finite corpus is not the full independent oracle or proof of equivalence. Missing instruction counts, stack high-water marks and simultaneous bounds block formal admission.
