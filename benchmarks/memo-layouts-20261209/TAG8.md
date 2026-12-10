# Experimental 8-byte exact memo tag

This is an opt-in experiment, not an adopted layout or an amendment to the
historical three-layout evidence/admission registry. The default remains 32 KiB.
Feature `compact-memo-tag` takes precedence over both older compact features.

## Key representation and invariant

The existing bucket is
`((pos * 2654435761) XOR (rule * 40503)) mod 2048` (wrapping u32).
For a fixed rule, the multiplier is odd, hence a unit in Z/(2^11).
Consequently equal buckets and equal rule IDs imply equal low 11 position bits.
Store the rule's full 10 bits, all remaining position bits in the configured
class, and the truncated generation in the remaining bits of an exact u32 tag.
The slot stores the full i32 result (8 bytes total, 16 KiB for 2048 slots).

For input length L, use k = bit_length(min(L, i32::MAX) >> 11), and
s = 10 + k. Nonnegative positions through L fit the class, with no reduction
of the public input length contract. Initially s=31 covers all u32 positions
for internal direct-rule entry points. A position outside the current class
is a cache miss and its result is not stored; parsing still runs normally.
The tag uses the low (32-s) bits of the full logical generation, shifted by s.
Epoch zero is reserved for invalid tags, skips caching for that generation,
and clears all slots before later epoch reuse. A full generation wrap clears
the table too. Changing the class clears the table before the new generation.
Stale full logical generation keys are rejected on lookup and insertion.

For a hit: same current class (cleared on transition), same nonzero epoch
(no intervening reuse without clearing), same rule and high position bits
from the tag, same bucket implies same low position bits. Therefore a hit
cannot alias another logical key under the existing paired memo_idx/memo_key
caller contract. This is exact identification, not a probabilistic fingerprint.
AST success reuse policy, resource limits, and result width are unchanged.
No new dependency or heap allocation in the parser.

## Costs and open questions

- Cache slot footprint is halved vs default; parser adds two u32 fields.
- Dynamic shift, range/generation checks, and class transition clearing can
  cost more than full-width memo key comparison. Long input classes cause
  more frequent zero-epoch flushes; this is deliberately included in tests.
- The input corpus includes different lengths, modes and all seven start rules.
  An independent PEG differential audit and negative controls are required.
- Four-layout pilot uses the fixed historical corpus and fresh processes,
  reports separate Native/Wasm mode strata, memory footprint, whole-process RSS,
  observed Wasm linear stack/access and opcode counts. It is exploratory,
  with no established simultaneous confidence bounds or adoption claim.
- A new complete four-way comparison protocol, Native instructions and stack,
  class-transition/long-input stress, individual tails and post-#62 evidence
  are required for formal admission. Do not rewrite the historical three-way
  data or infer a four-way Pareto frontier from mixed revisions.
