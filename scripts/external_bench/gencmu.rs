use gencmu::{load_pipeline, ParseErrorKind, ParseOptions};
include!("common.rs");
fn main() {
    measure(|| {
        let pipeline = load_pipeline("lojban/bpfk").expect("load pinned BPFK pipeline");
        let options = ParseOptions::default();
        Box::new(move |text| match pipeline.parse(text, &options) {
            Ok(result) => {
                black_box(&result);
                if result.ok && result.tree.is_some() {
                    if result.warnings.is_empty() {
                        "accept"
                    } else {
                        "accept-warnings"
                    }
                } else {
                    match result.error.as_ref().map(|e| &e.kind) {
                        Some(ParseErrorKind::Rejected) => "reject",
                        Some(ParseErrorKind::Reported) => "reported-error",
                        Some(ParseErrorKind::Ambiguous) => "ambiguous",
                        Some(ParseErrorKind::FeatureConflict) => "unsupported",
                        _ => "engine-error",
                    }
                }
            }
            Err(_) => "engine-error",
        })
    });
}
