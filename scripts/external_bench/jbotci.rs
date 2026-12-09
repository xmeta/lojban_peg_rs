// Match the pinned upstream CLI library: the generated syntax tree requires
// a larger compiler recursion limit for drop checking. Not a runtime limit.
#![recursion_limit = "2048"]

use jbotci_morphology::{
    segment_words_with_modifiers_with_options_and_source_id_attempt, MorphologyError,
    MorphologyOptions,
};
use jbotci_syntax::{parse_syntax_tree_with_source_and_options, ParseOptions, SyntaxError};
include!("common.rs");
fn main() {
    measure(|| {
        let morphology = MorphologyOptions::default();
        let syntax = ParseOptions::default();
        Box::new(move |text| {
            let attempt = segment_words_with_modifiers_with_options_and_source_id_attempt(
                text,
                &morphology,
                None,
            )
            .into_data();
            let words = match attempt.result {
                Ok(words) => words,
                Err(error) => {
                    return match error {
                        MorphologyError::Interrupted => "limit",
                        MorphologyError::Invalid { .. }
                        | MorphologyError::UnterminatedZoiQuote { .. } => "reject",
                        MorphologyError::DialectExpansion(_) => "limit",
                        _ => "engine-error",
                    }
                }
            };
            match parse_syntax_tree_with_source_and_options(&words, text, &syntax) {
                Ok(tree) => {
                    let warned =
                        !attempt.warnings.is_empty() || !tree.as_data().warnings.is_empty();
                    black_box(&tree);
                    if warned {
                        "accept-warnings"
                    } else {
                        "accept"
                    }
                }
                Err(error) => match error {
                    SyntaxError::Interrupted => "limit",
                    SyntaxError::Parse { .. } => "reject",
                    _ => "engine-error",
                },
            }
        })
    });
}
