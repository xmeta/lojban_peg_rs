//! Coverage-guided fuzzing of the parser invariants (#44).
//!
//! The input is a sequence of cases separated by `0x1e`, checked in order by
//! one long-lived parser against a fresh parser per case, with all seven start
//! rules in both grammar modes (see `tests/support/invariants.rs`). Because the whole history is in
//! the input, a crash artifact reproduces on its own, libFuzzer's minimizer
//! keeps it reproducible, and the artifact can be copied into
//! `tests/corpus/regression/` unchanged. Hangs are caught by `-timeout`.
#![no_main]

#[path = "../../tests/support/invariants.rs"]
mod invariants;

use libfuzzer_sys::fuzz_target;

/// Bound the work per input so libFuzzer explores instead of grinding on long
/// sequences (each case costs two fresh parsers and 84 parses).
const MAX_CASES: usize = 8;

fuzz_target!(|data: &[u8]| {
    let mut sequence = invariants::Sequence::default();
    for (index, case) in invariants::cases(data).take(MAX_CASES).enumerate() {
        if let Some((key, message)) = sequence.check(case) {
            panic!("case {index}: {key:?}: {message}");
        }
    }
});
