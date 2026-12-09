use lojban_peg_rs::{LojbanParser, StartRule};
include!("common.rs");
fn main() {
    measure(|| {
        let mut parser = Box::new(LojbanParser::new());
        Box::new(move |text| {
            let end = parser.parse_bytes_ast(text.as_bytes(), StartRule::LojbanText);
            if parser.limit_error().is_some() {
                "limit"
            } else if end < 0 {
                "reject"
            } else if end as usize != text.len() {
                "partial"
            } else if parser.ast_truncated() {
                "ast-truncated"
            } else {
                black_box(parser.ast_slice());
                "accept"
            }
        })
    });
}
