//! #104: 音韻の規則関数の結果を書き出し、`scripts/audit_phonology_peg.py` が
//! 独立 PEG インタプリタ（`scripts/peg_oracle.py`）の同じ規則と比べる。
//! このテストは環境変数で入出力を渡されたときだけ働く（通常の `cargo test` では無視）。
use crate::{LojbanParser, StartRule};
use std::io::Write;

type RuleFn = fn(&mut LojbanParser, &[u8], i32) -> i32;

/// 比べる規則。名前は `grammar/lojban.peg` の規則名と同じ。
const RULES: &[(&str, RuleFn)] = &[
    ("nucleus", LojbanParser::r_nucleus),
    ("glide", LojbanParser::r_glide),
    ("vowel", LojbanParser::r_vowel),
    ("y", LojbanParser::r_y),
    ("falling_diphthong", LojbanParser::r_falling_diphthong),
    ("stressed_diphthong", LojbanParser::r_stressed_diphthong),
    ("unstressed_diphthong", LojbanParser::r_unstressed_diphthong),
    ("stressed_vowel", LojbanParser::r_stressed_vowel),
    ("unstressed_vowel", LojbanParser::r_unstressed_vowel),
    ("stressed", LojbanParser::r_stressed),
    ("h", LojbanParser::r_h),
    ("consonant", LojbanParser::r_consonant),
    ("syllabic", LojbanParser::r_syllabic),
    ("initial_pair", LojbanParser::r_initial_pair),
    ("initial_triple", LojbanParser::r_initial_triple),
    ("initial", LojbanParser::r_initial),
    ("onset", LojbanParser::r_onset),
    ("cluster", LojbanParser::r_cluster),
    ("coda", LojbanParser::r_coda),
    ("syllable", LojbanParser::r_syllable),
    ("consonantal_syllable", LojbanParser::r_consonantal_syllable),
    ("any_syllable", LojbanParser::r_any_syllable),
    ("stressed_syllable", LojbanParser::r_stressed_syllable),
    ("final_syllable", LojbanParser::r_final_syllable),
    ("stress", LojbanParser::r_stress),
    ("cmavo_form", LojbanParser::r_cmavo_form),
    ("CVV_rafsi", LojbanParser::r_CVV_rafsi),
    ("CVV_final_rafsi", LojbanParser::r_CVV_final_rafsi),
    ("unstressed_syllable", LojbanParser::r_unstressed_syllable),
    ("y_or_h", LojbanParser::r_y_or_h),
    ("c_or_v", LojbanParser::r_c_or_v),
    ("has_cluster_in_5", LojbanParser::r_has_cluster_in_5),
    ("cmevla_char", LojbanParser::r_cmevla_char),
    ("cmevla_forbidden", LojbanParser::r_cmevla_forbidden),
    ("cmevla", LojbanParser::r_cmevla),
    ("pause", LojbanParser::r_pause),
    ("space_char", LojbanParser::r_space_char),
    ("spaces", LojbanParser::r_spaces),
    ("initial_spaces", LojbanParser::r_initial_spaces),
    ("post_word", LojbanParser::r_post_word),
    ("EOF", LojbanParser::r_EOF),
];

/// 入力（`PHONOLOGY_DUMP_IN`、1 行 1 入力）ごとに、1 行目に規則名を、
/// 以降の各行に「規則 × 位置 0..=長さ」の終了位置（失敗は -1）を書く（`PHONOLOGY_DUMP_OUT`）。
/// 各規則・各位置は、解析開始時と同じ状態から新しい世代（空のメモ）で単独に呼ぶ。
#[test]
#[ignore]
fn phonology_rule_dump() {
    let (Ok(input), Ok(output)) = (
        std::env::var("PHONOLOGY_DUMP_IN"),
        std::env::var("PHONOLOGY_DUMP_OUT"),
    ) else {
        return;
    };
    let text = std::fs::read(input).expect("read PHONOLOGY_DUMP_IN");
    let file = std::fs::File::create(output).expect("create PHONOLOGY_DUMP_OUT");
    let mut out = std::io::BufWriter::new(file);
    let names: Vec<&str> = RULES.iter().map(|&(name, _)| name).collect();
    writeln!(out, "{}", names.join(",")).expect("write");
    let mut p = Box::new(LojbanParser::new());
    for s in text.split(|&b| b == b'\n').filter(|s| !s.is_empty()) {
        p.parse_bytes(s, StartRule::LojbanText);
        let mut row = Vec::new();
        for &(_, rule) in RULES {
            for pos in 0..=s.len() as i32 {
                p.begin_generation();
                p.recursion_depth = 0;
                p.limit_error = None;
                let end = rule(&mut p, s, pos);
                assert!(p.limit_error.is_none(), "resource limit on {s:?}");
                row.push(end.to_string());
            }
        }
        writeln!(out, "{}", row.join(",")).expect("write");
    }
}
