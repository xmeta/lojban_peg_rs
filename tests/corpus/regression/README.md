# Regression corpus (#44)

Each `*.bin` file is a sequence of cases separated by the byte `0x1e`. One
long-lived parser checks the cases of a file in order against a fresh parser
per case, with all seven start rules in both grammar modes (`tests/support/invariants.rs`), and a
watchdog fails a case that runs longer than `LOJBAN_ROBUSTNESS_CASE_TIMEOUT_MS`.

`cargo test --release --test robustness_tests regression_corpus` runs them.
A crash artifact from `fuzz/` uses the same format and can be added as is.
