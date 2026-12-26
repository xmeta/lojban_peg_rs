//! 全規則関数（`fn r_*(&mut self, s, pos) -> i32`）を1つずつ直接呼び出す網羅的な契約テスト。
//!
//! 生成コードは「位置が負なら次の要素を呼ばない」ガード（`step!` など）を持つが、
//! 安全性はそのガードに依存しない。各規則関数が任意の位置で安全であることと事後条件を、
//! 規則集合について網羅的に検査する。どの規則関数もパニックしてはならない。
//!
//! - INV-15: 失敗位置 `-1` で呼ばれた規則はパニックせず `-1` を返し、AST・最遠位置を変えない。
//!   以前は 28 関数が `-1` でパニックした（字句層の葉 8 関数で `pos as usize` が巨大値になり、
//!   `p + 1 >= len` の比較が溢れて素通りした）。葉の関数の先頭で負の位置を拒否して解消した。
//! - INV-16: 位置 `0..=len` で呼ばれた規則は `-1` か `pos..=len` を返す（制限エラー時を除く）。
//! - INV-17: AST モードで失敗した規則は AST テープを呼び出し前の状態に戻す（全規則で原子的）。

use crate::{LojbanParser, Mode, StartRule};

pub(crate) type RuleFn = fn(&mut LojbanParser, &[u8], i32) -> i32;

// BEGIN GENERATED RULE TABLE (scripts: regenerate by listing every `fn r_*(&mut self, s: &[u8], pos: i32) -> i32`)
pub(crate) const RULES: &[(&str, RuleFn)] = &[
    ("r_A", LojbanParser::r_A),
    ("r_A_clause", LojbanParser::r_A_clause),
    ("r_BAI", LojbanParser::r_BAI),
    ("r_BAI_clause", LojbanParser::r_BAI_clause),
    ("r_BAhE", LojbanParser::r_BAhE),
    ("r_BAhE_clause", LojbanParser::r_BAhE_clause),
    ("r_BAhE_clause_slow", LojbanParser::r_BAhE_clause_slow),
    ("r_BEI_clause", LojbanParser::r_BEI_clause),
    ("r_BE_clause", LojbanParser::r_BE_clause),
    ("r_BEhO_clause", LojbanParser::r_BEhO_clause),
    ("r_BEhO_elidable", LojbanParser::r_BEhO_elidable),
    ("r_BIhE_clause", LojbanParser::r_BIhE_clause),
    ("r_BIhI_clause", LojbanParser::r_BIhI_clause),
    ("r_BOI_clause", LojbanParser::r_BOI_clause),
    ("r_BOI_elidable", LojbanParser::r_BOI_elidable),
    ("r_BO_clause", LojbanParser::r_BO_clause),
    ("r_BRIVLA", LojbanParser::r_BRIVLA),
    ("r_BRIVLA_clause", LojbanParser::r_BRIVLA_clause),
    ("r_BU", LojbanParser::r_BU),
    ("r_BU_clause", LojbanParser::r_BU_clause),
    ("r_BY", LojbanParser::r_BY),
    ("r_BY_clause", LojbanParser::r_BY_clause),
    ("r_BY_clause_slow", LojbanParser::r_BY_clause_slow),
    ("r_CAI_clause", LojbanParser::r_CAI_clause),
    ("r_CAhA_clause", LojbanParser::r_CAhA_clause),
    ("r_CCV_rafsi", LojbanParser::r_CCV_rafsi),
    ("r_CEI_clause", LojbanParser::r_CEI_clause),
    ("r_CEhE_clause", LojbanParser::r_CEhE_clause),
    ("r_CMAVO", LojbanParser::r_CMAVO),
    ("r_CMAVO_impl", LojbanParser::r_CMAVO_impl),
    ("r_CMENE_clause", LojbanParser::r_CMENE_clause),
    ("r_CMEVLA", LojbanParser::r_CMEVLA),
    ("r_CMEVLA_clause", LojbanParser::r_CMEVLA_clause),
    ("r_CMEVLA_recognize", LojbanParser::r_CMEVLA_recognize),
    ("r_COI", LojbanParser::r_COI),
    ("r_COI_clause", LojbanParser::r_COI_clause),
    ("r_CO_clause", LojbanParser::r_CO_clause),
    ("r_CU_clause", LojbanParser::r_CU_clause),
    ("r_CU_elidable", LojbanParser::r_CU_elidable),
    ("r_CUhE_clause", LojbanParser::r_CUhE_clause),
    ("r_CVC_rafsi", LojbanParser::r_CVC_rafsi),
    ("r_CVCy_lujvo", LojbanParser::r_CVCy_lujvo),
    ("r_CVV_final_rafsi", LojbanParser::r_CVV_final_rafsi),
    ("r_CVV_rafsi", LojbanParser::r_CVV_rafsi),
    ("r_DAhO_clause", LojbanParser::r_DAhO_clause),
    ("r_DOI_clause", LojbanParser::r_DOI_clause),
    ("r_DOhU_clause", LojbanParser::r_DOhU_clause),
    ("r_DOhU_elidable", LojbanParser::r_DOhU_elidable),
    ("r_EOF", LojbanParser::r_EOF),
    ("r_FA", LojbanParser::r_FA),
    ("r_FA_clause", LojbanParser::r_FA_clause),
    ("r_FAhA_clause", LojbanParser::r_FAhA_clause),
    ("r_FAhO_clause", LojbanParser::r_FAhO_clause),
    ("r_FEhE_clause", LojbanParser::r_FEhE_clause),
    ("r_FEhU_clause", LojbanParser::r_FEhU_clause),
    ("r_FEhU_elidable", LojbanParser::r_FEhU_elidable),
    ("r_FIhO", LojbanParser::r_FIhO),
    ("r_FIhO_clause", LojbanParser::r_FIhO_clause),
    ("r_FOI_clause", LojbanParser::r_FOI_clause),
    ("r_FUhA_clause", LojbanParser::r_FUhA_clause),
    ("r_FUhE", LojbanParser::r_FUhE),
    ("r_FUhE_clause", LojbanParser::r_FUhE_clause),
    ("r_FUhE_clause_slow", LojbanParser::r_FUhE_clause_slow),
    ("r_FUhO_clause", LojbanParser::r_FUhO_clause),
    ("r_GA", LojbanParser::r_GA),
    ("r_GA_clause", LojbanParser::r_GA_clause),
    ("r_GAhO_clause", LojbanParser::r_GAhO_clause),
    ("r_GEhU_clause", LojbanParser::r_GEhU_clause),
    ("r_GEhU_elidable", LojbanParser::r_GEhU_elidable),
    ("r_GI_clause", LojbanParser::r_GI_clause),
    ("r_GIhA", LojbanParser::r_GIhA),
    ("r_GIhA_clause", LojbanParser::r_GIhA_clause),
    ("r_GOI", LojbanParser::r_GOI),
    ("r_GOI_clause", LojbanParser::r_GOI_clause),
    ("r_GOhA_clause", LojbanParser::r_GOhA_clause),
    ("r_GUhA_clause", LojbanParser::r_GUhA_clause),
    ("r_I", LojbanParser::r_I),
    ("r_I_clause", LojbanParser::r_I_clause),
    ("r_JA", LojbanParser::r_JA),
    ("r_JAI_clause", LojbanParser::r_JAI_clause),
    ("r_JA_clause", LojbanParser::r_JA_clause),
    ("r_JOI", LojbanParser::r_JOI),
    ("r_JOI_clause", LojbanParser::r_JOI_clause),
    ("r_JOhI_clause", LojbanParser::r_JOhI_clause),
    ("r_KE", LojbanParser::r_KE),
    ("r_KEI_clause", LojbanParser::r_KEI_clause),
    ("r_KEI_elidable", LojbanParser::r_KEI_elidable),
    ("r_KE_clause", LojbanParser::r_KE_clause),
    ("r_KEhE_clause", LojbanParser::r_KEhE_clause),
    ("r_KEhE_elidable", LojbanParser::r_KEhE_elidable),
    ("r_KI_clause", LojbanParser::r_KI_clause),
    ("r_KOhA", LojbanParser::r_KOhA),
    ("r_KOhA_clause", LojbanParser::r_KOhA_clause),
    ("r_KU_clause", LojbanParser::r_KU_clause),
    ("r_KU_elidable", LojbanParser::r_KU_elidable),
    ("r_KUhE_clause", LojbanParser::r_KUhE_clause),
    ("r_KUhE_elidable", LojbanParser::r_KUhE_elidable),
    ("r_KUhO_clause", LojbanParser::r_KUhO_clause),
    ("r_KUhO_elidable", LojbanParser::r_KUhO_elidable),
    ("r_LA", LojbanParser::r_LA),
    ("r_LAU_clause", LojbanParser::r_LAU_clause),
    ("r_LA_clause", LojbanParser::r_LA_clause),
    ("r_LAhE_clause", LojbanParser::r_LAhE_clause),
    ("r_LE", LojbanParser::r_LE),
    ("r_LE_clause", LojbanParser::r_LE_clause),
    ("r_LEhU", LojbanParser::r_LEhU),
    ("r_LEhU_clause", LojbanParser::r_LEhU_clause),
    ("r_LI", LojbanParser::r_LI),
    ("r_LI_clause", LojbanParser::r_LI_clause),
    ("r_LIhU_clause", LojbanParser::r_LIhU_clause),
    ("r_LIhU_elidable", LojbanParser::r_LIhU_elidable),
    ("r_LOhO_clause", LojbanParser::r_LOhO_clause),
    ("r_LOhO_elidable", LojbanParser::r_LOhO_elidable),
    ("r_LOhU", LojbanParser::r_LOhU),
    ("r_LOhU_clause", LojbanParser::r_LOhU_clause),
    ("r_LOhU_clause_slow", LojbanParser::r_LOhU_clause_slow),
    ("r_LU", LojbanParser::r_LU),
    ("r_LU_clause", LojbanParser::r_LU_clause),
    ("r_LUhU_clause", LojbanParser::r_LUhU_clause),
    ("r_LUhU_elidable", LojbanParser::r_LUhU_elidable),
    ("r_MAI_clause", LojbanParser::r_MAI_clause),
    ("r_MAhO_clause", LojbanParser::r_MAhO_clause),
    ("r_ME_clause", LojbanParser::r_ME_clause),
    ("r_MEhU_clause", LojbanParser::r_MEhU_clause),
    ("r_MEhU_elidable", LojbanParser::r_MEhU_elidable),
    ("r_MOI_clause", LojbanParser::r_MOI_clause),
    ("r_MOhE_clause", LojbanParser::r_MOhE_clause),
    ("r_MOhI_clause", LojbanParser::r_MOhI_clause),
    ("r_NAI_clause", LojbanParser::r_NAI_clause),
    ("r_NA_clause", LojbanParser::r_NA_clause),
    ("r_NAhE_clause", LojbanParser::r_NAhE_clause),
    ("r_NAhU_clause", LojbanParser::r_NAhU_clause),
    ("r_NIhE_clause", LojbanParser::r_NIhE_clause),
    ("r_NIhO", LojbanParser::r_NIhO),
    ("r_NIhO_clause", LojbanParser::r_NIhO_clause),
    ("r_NOI", LojbanParser::r_NOI),
    ("r_NOI_clause", LojbanParser::r_NOI_clause),
    ("r_NU", LojbanParser::r_NU),
    ("r_NU_clause", LojbanParser::r_NU_clause),
    ("r_NUhA_clause", LojbanParser::r_NUhA_clause),
    ("r_NUhI", LojbanParser::r_NUhI),
    ("r_NUhI_clause", LojbanParser::r_NUhI_clause),
    ("r_NUhU_clause", LojbanParser::r_NUhU_clause),
    ("r_NUhU_elidable", LojbanParser::r_NUhU_elidable),
    ("r_PA", LojbanParser::r_PA),
    ("r_PA_clause", LojbanParser::r_PA_clause),
    ("r_PEhE_clause", LojbanParser::r_PEhE_clause),
    ("r_PEhO", LojbanParser::r_PEhO),
    ("r_PEhO_clause", LojbanParser::r_PEhO_clause),
    ("r_PU", LojbanParser::r_PU),
    ("r_PU_clause", LojbanParser::r_PU_clause),
    ("r_RAhO_clause", LojbanParser::r_RAhO_clause),
    ("r_ROI_clause", LojbanParser::r_ROI_clause),
    ("r_SA", LojbanParser::r_SA),
    ("r_SEI", LojbanParser::r_SEI),
    ("r_SEI_clause", LojbanParser::r_SEI_clause),
    ("r_SE_clause", LojbanParser::r_SE_clause),
    ("r_SEhU_clause", LojbanParser::r_SEhU_clause),
    ("r_SEhU_elidable", LojbanParser::r_SEhU_elidable),
    ("r_SI", LojbanParser::r_SI),
    ("r_SOI_clause", LojbanParser::r_SOI_clause),
    ("r_SU", LojbanParser::r_SU),
    ("r_SU_clause", LojbanParser::r_SU_clause),
    ("r_TAhE_clause", LojbanParser::r_TAhE_clause),
    ("r_TEI_clause", LojbanParser::r_TEI_clause),
    ("r_TEhU_clause", LojbanParser::r_TEhU_clause),
    ("r_TEhU_elidable", LojbanParser::r_TEhU_elidable),
    ("r_TO", LojbanParser::r_TO),
    ("r_TOI_clause", LojbanParser::r_TOI_clause),
    ("r_TOI_elidable", LojbanParser::r_TOI_elidable),
    ("r_TO_clause", LojbanParser::r_TO_clause),
    ("r_TUhE", LojbanParser::r_TUhE),
    ("r_TUhE_clause", LojbanParser::r_TUhE_clause),
    ("r_TUhU_clause", LojbanParser::r_TUhU_clause),
    ("r_TUhU_elidable", LojbanParser::r_TUhU_elidable),
    ("r_UI_clause", LojbanParser::r_UI_clause),
    ("r_VAU_clause", LojbanParser::r_VAU_clause),
    ("r_VAU_elidable", LojbanParser::r_VAU_elidable),
    ("r_VA_clause", LojbanParser::r_VA_clause),
    ("r_VEI", LojbanParser::r_VEI),
    ("r_VEI_clause", LojbanParser::r_VEI_clause),
    ("r_VEhA_clause", LojbanParser::r_VEhA_clause),
    ("r_VEhO_clause", LojbanParser::r_VEhO_clause),
    ("r_VEhO_elidable", LojbanParser::r_VEhO_elidable),
    ("r_VIhA_clause", LojbanParser::r_VIhA_clause),
    ("r_VUhO_clause", LojbanParser::r_VUhO_clause),
    ("r_VUhU_clause", LojbanParser::r_VUhU_clause),
    ("r_XI_clause", LojbanParser::r_XI_clause),
    ("r_Y_clause", LojbanParser::r_Y_clause),
    ("r_Y_clause_slow", LojbanParser::r_Y_clause_slow),
    ("r_ZAhO_clause", LojbanParser::r_ZAhO_clause),
    ("r_ZEI", LojbanParser::r_ZEI),
    ("r_ZEI_clause", LojbanParser::r_ZEI_clause),
    ("r_ZEhA_clause", LojbanParser::r_ZEhA_clause),
    ("r_ZI_clause", LojbanParser::r_ZI_clause),
    ("r_ZIhE_clause", LojbanParser::r_ZIhE_clause),
    ("r_ZO", LojbanParser::r_ZO),
    ("r_ZOI", LojbanParser::r_ZOI),
    ("r_ZOI_clause", LojbanParser::r_ZOI_clause),
    ("r_ZOI_clause_slow", LojbanParser::r_ZOI_clause_slow),
    ("r_ZO_clause", LojbanParser::r_ZO_clause),
    ("r_ZO_clause_slow", LojbanParser::r_ZO_clause_slow),
    ("r_ZOhU", LojbanParser::r_ZOhU),
    ("r_ZOhU_clause", LojbanParser::r_ZOhU_clause),
    ("r_after_su", LojbanParser::r_after_su),
    ("r_any_fuhivla_head", LojbanParser::r_any_fuhivla_head),
    ("r_any_syllable", LojbanParser::r_any_syllable),
    ("r_any_syllable_impl", LojbanParser::r_any_syllable_impl),
    ("r_any_word", LojbanParser::r_any_word),
    ("r_any_word_recognize", LojbanParser::r_any_word_recognize),
    ("r_bridi_tail", LojbanParser::r_bridi_tail),
    ("r_bridi_tail_1", LojbanParser::r_bridi_tail_1),
    ("r_bridi_tail_2", LojbanParser::r_bridi_tail_2),
    ("r_bridi_tail_2_impl", LojbanParser::r_bridi_tail_2_impl),
    ("r_bridi_tail_3", LojbanParser::r_bridi_tail_3),
    ("r_bridi_tail_impl", LojbanParser::r_bridi_tail_impl),
    ("r_bridi_tail_start", LojbanParser::r_bridi_tail_start),
    (
        "r_bridi_tail_start_impl",
        LojbanParser::r_bridi_tail_start_impl,
    ),
    ("r_brivla_core", LojbanParser::r_brivla_core),
    ("r_brivla_head", LojbanParser::r_brivla_head),
    ("r_bu_after_y", LojbanParser::r_bu_after_y),
    ("r_bu_clause", LojbanParser::r_bu_clause),
    ("r_bu_clause_slow", LojbanParser::r_bu_clause_slow),
    ("r_bu_tail", LojbanParser::r_bu_tail),
    ("r_c_or_v", LojbanParser::r_c_or_v),
    ("r_cluster", LojbanParser::r_cluster),
    ("r_cmavo", LojbanParser::r_cmavo),
    ("r_cmavo_form", LojbanParser::r_cmavo_form),
    ("r_cmevla", LojbanParser::r_cmevla),
    ("r_cmevla_char", LojbanParser::r_cmevla_char),
    ("r_cmevla_forbidden", LojbanParser::r_cmevla_forbidden),
    ("r_coda", LojbanParser::r_coda),
    ("r_consonant", LojbanParser::r_consonant),
    (
        "r_consonantal_syllable",
        LojbanParser::r_consonantal_syllable,
    ),
    ("r_digit", LojbanParser::r_digit),
    ("r_ek", LojbanParser::r_ek),
    ("r_ek_fslow", LojbanParser::r_ek_fslow),
    ("r_erasable_clause", LojbanParser::r_erasable_clause),
    ("r_faho_clause", LojbanParser::r_faho_clause),
    ("r_falling_diphthong", LojbanParser::r_falling_diphthong),
    ("r_final_syllable", LojbanParser::r_final_syllable),
    ("r_fragment", LojbanParser::r_fragment),
    ("r_fragment_fslow", LojbanParser::r_fragment_fslow),
    ("r_free", LojbanParser::r_free),
    ("r_free_impl", LojbanParser::r_free_impl),
    ("r_fuhivla", LojbanParser::r_fuhivla),
    ("r_fuhivla_head", LojbanParser::r_fuhivla_head),
    ("r_fuhivla_impl", LojbanParser::r_fuhivla_impl),
    (
        "r_fuhivla_impl_recognize",
        LojbanParser::r_fuhivla_impl_recognize,
    ),
    ("r_gek", LojbanParser::r_gek),
    ("r_gek_fslow", LojbanParser::r_gek_fslow),
    ("r_gek_sentence", LojbanParser::r_gek_sentence),
    ("r_gek_sentence_impl", LojbanParser::r_gek_sentence_impl),
    ("r_gihek", LojbanParser::r_gihek),
    ("r_gihek_fslow", LojbanParser::r_gihek_fslow),
    ("r_gik", LojbanParser::r_gik),
    ("r_gik_fslow", LojbanParser::r_gik_fslow),
    ("r_gismu", LojbanParser::r_gismu),
    ("r_gismu_impl", LojbanParser::r_gismu_impl),
    (
        "r_gismu_impl_recognize",
        LojbanParser::r_gismu_impl_recognize,
    ),
    (
        "r_gismu_impl_recognize_slow",
        LojbanParser::r_gismu_impl_recognize_slow,
    ),
    ("r_glide", LojbanParser::r_glide),
    ("r_guhek", LojbanParser::r_guhek),
    ("r_guhek_fslow", LojbanParser::r_guhek_fslow),
    ("r_h", LojbanParser::r_h),
    ("r_has_cluster_in_5", LojbanParser::r_has_cluster_in_5),
    ("r_indicator", LojbanParser::r_indicator),
    ("r_indicator_fslow", LojbanParser::r_indicator_fslow),
    ("r_indicators", LojbanParser::r_indicators),
    ("r_indicators_slow", LojbanParser::r_indicators_slow),
    ("r_initial", LojbanParser::r_initial),
    ("r_initial_pair", LojbanParser::r_initial_pair),
    ("r_initial_rafsi", LojbanParser::r_initial_rafsi),
    ("r_initial_spaces", LojbanParser::r_initial_spaces),
    ("r_initial_triple", LojbanParser::r_initial_triple),
    ("r_interval", LojbanParser::r_interval),
    ("r_interval_fslow", LojbanParser::r_interval_fslow),
    ("r_interval_property", LojbanParser::r_interval_property),
    (
        "r_interval_property_fslow",
        LojbanParser::r_interval_property_fslow,
    ),
    ("r_intro_null", LojbanParser::r_intro_null),
    ("r_jek", LojbanParser::r_jek),
    ("r_jek_fslow", LojbanParser::r_jek_fslow),
    ("r_joik", LojbanParser::r_joik),
    ("r_joik_ek", LojbanParser::r_joik_ek),
    ("r_joik_ek_fslow", LojbanParser::r_joik_ek_fslow),
    ("r_joik_fslow", LojbanParser::r_joik_fslow),
    ("r_joik_jek", LojbanParser::r_joik_jek),
    ("r_joik_jek_fslow", LojbanParser::r_joik_jek_fslow),
    ("r_lerfu_string", LojbanParser::r_lerfu_string),
    ("r_lerfu_string_fslow", LojbanParser::r_lerfu_string_fslow),
    ("r_lerfu_word", LojbanParser::r_lerfu_word),
    ("r_lerfu_word_impl", LojbanParser::r_lerfu_word_impl),
    ("r_linkargs", LojbanParser::r_linkargs),
    ("r_linkargs_fslow", LojbanParser::r_linkargs_fslow),
    ("r_links", LojbanParser::r_links),
    ("r_links_impl", LojbanParser::r_links_impl),
    ("r_lojban_text", LojbanParser::r_lojban_text),
    ("r_lojban_word", LojbanParser::r_lojban_word),
    ("r_long_rafsi", LojbanParser::r_long_rafsi),
    ("r_lujvo", LojbanParser::r_lujvo),
    ("r_lujvo_impl", LojbanParser::r_lujvo_impl),
    (
        "r_lujvo_impl_recognize",
        LojbanParser::r_lujvo_impl_recognize,
    ),
    ("r_mex", LojbanParser::r_mex),
    ("r_mex_1", LojbanParser::r_mex_1),
    ("r_mex_1_impl", LojbanParser::r_mex_1_impl),
    ("r_mex_2", LojbanParser::r_mex_2),
    ("r_mex_2_impl", LojbanParser::r_mex_2_impl),
    ("r_mex_fslow", LojbanParser::r_mex_fslow),
    ("r_mex_operator", LojbanParser::r_mex_operator),
    ("r_mex_operator_impl", LojbanParser::r_mex_operator_impl),
    ("r_nucleus", LojbanParser::r_nucleus),
    ("r_number", LojbanParser::r_number),
    ("r_number_fslow", LojbanParser::r_number_fslow),
    ("r_onset", LojbanParser::r_onset),
    ("r_operand", LojbanParser::r_operand),
    ("r_operand_1", LojbanParser::r_operand_1),
    ("r_operand_1_fslow", LojbanParser::r_operand_1_fslow),
    ("r_operand_2", LojbanParser::r_operand_2),
    ("r_operand_2_impl", LojbanParser::r_operand_2_impl),
    ("r_operand_3", LojbanParser::r_operand_3),
    ("r_operand_3_impl", LojbanParser::r_operand_3_impl),
    ("r_operand_impl", LojbanParser::r_operand_impl),
    ("r_operator", LojbanParser::r_operator),
    ("r_operator_1", LojbanParser::r_operator_1),
    ("r_operator_1_impl", LojbanParser::r_operator_1_impl),
    ("r_operator_2", LojbanParser::r_operator_2),
    ("r_operator_2_fslow", LojbanParser::r_operator_2_fslow),
    ("r_operator_impl", LojbanParser::r_operator_impl),
    ("r_paragraph", LojbanParser::r_paragraph),
    ("r_paragraphs", LojbanParser::r_paragraphs),
    ("r_paragraphs_impl", LojbanParser::r_paragraphs_impl),
    ("r_pause", LojbanParser::r_pause),
    ("r_post_clause", LojbanParser::r_post_clause),
    ("r_post_clause_impl", LojbanParser::r_post_clause_impl),
    ("r_post_word", LojbanParser::r_post_word),
    ("r_post_word_slow", LojbanParser::r_post_word_slow),
    ("r_pre_clause", LojbanParser::r_pre_clause),
    ("r_pre_clause_slow", LojbanParser::r_pre_clause_slow),
    ("r_prenex", LojbanParser::r_prenex),
    ("r_prenex_fslow", LojbanParser::r_prenex_fslow),
    ("r_quantifier", LojbanParser::r_quantifier),
    ("r_quantifier_fslow", LojbanParser::r_quantifier_fslow),
    ("r_quote_word", LojbanParser::r_quote_word),
    ("r_r_hyphen", LojbanParser::r_r_hyphen),
    ("r_rafsi_string", LojbanParser::r_rafsi_string),
    ("r_rafsi_string_impl", LojbanParser::r_rafsi_string_impl),
    ("r_relative_clause", LojbanParser::r_relative_clause),
    (
        "r_relative_clause_fslow",
        LojbanParser::r_relative_clause_fslow,
    ),
    ("r_relative_clauses", LojbanParser::r_relative_clauses),
    (
        "r_relative_clauses_fslow",
        LojbanParser::r_relative_clauses_fslow,
    ),
    ("r_rp_clause", LojbanParser::r_rp_clause),
    ("r_rp_clause_fslow", LojbanParser::r_rp_clause_fslow),
    ("r_rp_expression", LojbanParser::r_rp_expression),
    ("r_rp_expression_impl", LojbanParser::r_rp_expression_impl),
    ("r_sa_clause", LojbanParser::r_sa_clause),
    ("r_sa_word", LojbanParser::r_sa_word),
    ("r_selbri", LojbanParser::r_selbri),
    ("r_selbri_1", LojbanParser::r_selbri_1),
    ("r_selbri_2", LojbanParser::r_selbri_2),
    ("r_selbri_2_impl", LojbanParser::r_selbri_2_impl),
    ("r_selbri_3", LojbanParser::r_selbri_3),
    ("r_selbri_3_impl", LojbanParser::r_selbri_3_impl),
    ("r_selbri_4", LojbanParser::r_selbri_4),
    ("r_selbri_5", LojbanParser::r_selbri_5),
    ("r_selbri_5_impl", LojbanParser::r_selbri_5_impl),
    ("r_selbri_6", LojbanParser::r_selbri_6),
    ("r_selbri_6_impl", LojbanParser::r_selbri_6_impl),
    ("r_selbri_impl", LojbanParser::r_selbri_impl),
    ("r_sentence", LojbanParser::r_sentence),
    ("r_short_final_rafsi", LojbanParser::r_short_final_rafsi),
    (
        "r_short_final_rafsi_impl",
        LojbanParser::r_short_final_rafsi_impl,
    ),
    ("r_si_clause", LojbanParser::r_si_clause),
    ("r_si_clause_impl", LojbanParser::r_si_clause_impl),
    ("r_simple_tense_modal", LojbanParser::r_simple_tense_modal),
    (
        "r_simple_tense_modal_fslow",
        LojbanParser::r_simple_tense_modal_fslow,
    ),
    ("r_slinkuhi", LojbanParser::r_slinkuhi),
    ("r_space", LojbanParser::r_space),
    ("r_space_char", LojbanParser::r_space_char),
    ("r_space_fslow", LojbanParser::r_space_fslow),
    ("r_space_int_props", LojbanParser::r_space_int_props),
    (
        "r_space_int_props_fslow",
        LojbanParser::r_space_int_props_fslow,
    ),
    ("r_space_interval", LojbanParser::r_space_interval),
    (
        "r_space_interval_fslow",
        LojbanParser::r_space_interval_fslow,
    ),
    ("r_space_offset", LojbanParser::r_space_offset),
    ("r_space_offset_fslow", LojbanParser::r_space_offset_fslow),
    ("r_spaces", LojbanParser::r_spaces),
    ("r_spaces_slow", LojbanParser::r_spaces_slow),
    ("r_stag", LojbanParser::r_stag),
    ("r_stag_fslow", LojbanParser::r_stag_fslow),
    ("r_statement", LojbanParser::r_statement),
    ("r_statement_1", LojbanParser::r_statement_1),
    ("r_statement_2", LojbanParser::r_statement_2),
    ("r_statement_2_impl", LojbanParser::r_statement_2_impl),
    ("r_statement_3", LojbanParser::r_statement_3),
    ("r_statement_impl", LojbanParser::r_statement_impl),
    ("r_stress", LojbanParser::r_stress),
    ("r_stressed", LojbanParser::r_stressed),
    ("r_stressed_CCV_rafsi", LojbanParser::r_stressed_CCV_rafsi),
    ("r_stressed_CVC_rafsi", LojbanParser::r_stressed_CVC_rafsi),
    ("r_stressed_CVV_rafsi", LojbanParser::r_stressed_CVV_rafsi),
    (
        "r_stressed_brivla_rafsi",
        LojbanParser::r_stressed_brivla_rafsi,
    ),
    ("r_stressed_diphthong", LojbanParser::r_stressed_diphthong),
    ("r_stressed_long_rafsi", LojbanParser::r_stressed_long_rafsi),
    ("r_stressed_syllable", LojbanParser::r_stressed_syllable),
    ("r_stressed_vowel", LojbanParser::r_stressed_vowel),
    (
        "r_stressed_y_less_rafsi",
        LojbanParser::r_stressed_y_less_rafsi,
    ),
    ("r_stressed_y_rafsi", LojbanParser::r_stressed_y_rafsi),
    ("r_su_clause", LojbanParser::r_su_clause),
    ("r_su_stop", LojbanParser::r_su_stop),
    ("r_subsentence", LojbanParser::r_subsentence),
    ("r_subsentence_impl", LojbanParser::r_subsentence_impl),
    ("r_sumti", LojbanParser::r_sumti),
    ("r_sumti_1", LojbanParser::r_sumti_1),
    ("r_sumti_2", LojbanParser::r_sumti_2),
    ("r_sumti_3", LojbanParser::r_sumti_3),
    ("r_sumti_3_impl", LojbanParser::r_sumti_3_impl),
    ("r_sumti_4", LojbanParser::r_sumti_4),
    ("r_sumti_4_impl", LojbanParser::r_sumti_4_impl),
    ("r_sumti_5", LojbanParser::r_sumti_5),
    ("r_sumti_6", LojbanParser::r_sumti_6),
    ("r_sumti_6_impl", LojbanParser::r_sumti_6_impl),
    ("r_sumti_impl", LojbanParser::r_sumti_impl),
    ("r_sumti_tail", LojbanParser::r_sumti_tail),
    ("r_sumti_tail_1", LojbanParser::r_sumti_tail_1),
    ("r_syllabic", LojbanParser::r_syllabic),
    ("r_syllable", LojbanParser::r_syllable),
    ("r_tag", LojbanParser::r_tag),
    ("r_tag_fslow", LojbanParser::r_tag_fslow),
    ("r_tail_terms", LojbanParser::r_tail_terms),
    ("r_tanru_unit", LojbanParser::r_tanru_unit),
    ("r_tanru_unit_1", LojbanParser::r_tanru_unit_1),
    ("r_tanru_unit_2", LojbanParser::r_tanru_unit_2),
    ("r_tanru_unit_2_impl", LojbanParser::r_tanru_unit_2_impl),
    ("r_tense_modal", LojbanParser::r_tense_modal),
    ("r_tense_modal_fslow", LojbanParser::r_tense_modal_fslow),
    ("r_term", LojbanParser::r_term),
    ("r_term_1", LojbanParser::r_term_1),
    ("r_term_impl", LojbanParser::r_term_impl),
    ("r_term_start", LojbanParser::r_term_start),
    ("r_term_start_impl", LojbanParser::r_term_start_impl),
    ("r_term_stop", LojbanParser::r_term_stop),
    ("r_term_stop_impl", LojbanParser::r_term_stop_impl),
    ("r_terms", LojbanParser::r_terms),
    ("r_terms_1", LojbanParser::r_terms_1),
    ("r_terms_2", LojbanParser::r_terms_2),
    ("r_terms_fslow", LojbanParser::r_terms_fslow),
    ("r_terms_gik_terms", LojbanParser::r_terms_gik_terms),
    (
        "r_terms_gik_terms_impl",
        LojbanParser::r_terms_gik_terms_impl,
    ),
    ("r_termset", LojbanParser::r_termset),
    ("r_termset_fslow", LojbanParser::r_termset_fslow),
    ("r_text", LojbanParser::r_text),
    ("r_text_1", LojbanParser::r_text_1),
    ("r_text_1_impl", LojbanParser::r_text_1_impl),
    ("r_text_1_start", LojbanParser::r_text_1_start),
    ("r_text_1_start_impl", LojbanParser::r_text_1_start_impl),
    ("r_text_part_2", LojbanParser::r_text_part_2),
    ("r_time", LojbanParser::r_time),
    ("r_time_fslow", LojbanParser::r_time_fslow),
    ("r_time_offset", LojbanParser::r_time_offset),
    ("r_time_offset_fslow", LojbanParser::r_time_offset_fslow),
    (
        "r_unstressed_diphthong",
        LojbanParser::r_unstressed_diphthong,
    ),
    ("r_unstressed_syllable", LojbanParser::r_unstressed_syllable),
    ("r_unstressed_vowel", LojbanParser::r_unstressed_vowel),
    ("r_vocative", LojbanParser::r_vocative),
    ("r_vocative_fslow", LojbanParser::r_vocative_fslow),
    ("r_vowel", LojbanParser::r_vowel),
    ("r_y", LojbanParser::r_y),
    ("r_y_less_rafsi", LojbanParser::r_y_less_rafsi),
    ("r_y_or_h", LojbanParser::r_y_or_h),
    ("r_y_rafsi", LojbanParser::r_y_rafsi),
    ("r_ybu", LojbanParser::r_ybu),
    ("r_zei_base", LojbanParser::r_zei_base),
    ("r_zei_clause", LojbanParser::r_zei_clause),
    ("r_zei_clause_slow", LojbanParser::r_zei_clause_slow),
    ("r_zei_tail", LojbanParser::r_zei_tail),
    // 位置引数以外も取る規則関数の適合器（`[...]` は固定した追加引数。`adapted` を参照）。
    (
        "r_CMAVO_impl_slow[end=cmavo_form]",
        adapted::cmavo_impl_slow,
    ),
    ("r_zoi_close[gy]", adapted::zoi_close_gy),
    ("r_zoi_close[]", adapted::zoi_close_empty),
    ("r_zoi_close_recognize[gy]", adapted::zoi_close_recognize_gy),
    ("r_zoi_open[.0]", adapted::zoi_open),
    ("r_zoi_open_recognize[.0]", adapted::zoi_open_recognize),
    ("r_zoi_word[gy]", adapted::zoi_word_gy),
    ("r_zoi_word[]", adapted::zoi_word_empty),
    ("r_zoi_word_recognize[gy]", adapted::zoi_word_recognize_gy),
];
// END GENERATED RULE TABLE

/// 追加引数を固定して `RuleFn` にする適合器。ZOI の区切り語は「gy」（コーパスの `zoi gy. … .gy`）と
/// 空（閉じ語は常に失敗する）。`r_CMAVO_impl_slow` は呼び出し元と同じく `end = r_cmavo_form(pos)`
/// が成功した位置でだけ呼ぶ（前提）。`r_zoi_open` の区切り語は入力の `pos..結果` の部分列であることも検査する。
mod adapted {
    use crate::LojbanParser as P;
    pub(super) fn cmavo_impl_slow(p: &mut P, s: &[u8], pos: i32) -> i32 {
        let end = p.r_cmavo_form(s, pos);
        if end < 0 {
            return -1;
        }
        p.r_CMAVO_impl_slow(s, pos, end)
    }
    fn delim_in_input(s: &[u8], pos: i32, (res, d): (i32, &[u8])) -> i32 {
        let inside = |r: i32| {
            let start = usize::try_from(pos).ok()?;
            s.get(start..usize::try_from(r).ok()?)?
                .starts_with(d)
                .then_some(())
        };
        assert!(
            res < 0 || (!d.is_empty() && inside(res).is_some()),
            "delimiter {d:?} at {pos}..{res}"
        );
        res
    }
    pub(super) fn zoi_open(p: &mut P, s: &[u8], pos: i32) -> i32 {
        delim_in_input(s, pos, p.r_zoi_open(s, pos))
    }
    pub(super) fn zoi_open_recognize(p: &mut P, s: &[u8], pos: i32) -> i32 {
        delim_in_input(s, pos, p.r_zoi_open_recognize(s, pos))
    }
    pub(super) fn zoi_close_gy(p: &mut P, s: &[u8], pos: i32) -> i32 {
        p.r_zoi_close(s, pos, b"gy")
    }
    pub(super) fn zoi_close_empty(p: &mut P, s: &[u8], pos: i32) -> i32 {
        p.r_zoi_close(s, pos, b"")
    }
    pub(super) fn zoi_close_recognize_gy(p: &mut P, s: &[u8], pos: i32) -> i32 {
        p.r_zoi_close_recognize(s, pos, b"gy")
    }
    pub(super) fn zoi_word_gy(p: &mut P, s: &[u8], pos: i32) -> i32 {
        p.r_zoi_word(s, pos, b"gy")
    }
    pub(super) fn zoi_word_empty(p: &mut P, s: &[u8], pos: i32) -> i32 {
        p.r_zoi_word(s, pos, b"")
    }
    pub(super) fn zoi_word_recognize_gy(p: &mut P, s: &[u8], pos: i32) -> i32 {
        p.r_zoi_word_recognize(s, pos, b"gy")
    }
}

/// 文法の主要構文（消去語・引用・ZOI・ZEI・BU・終端詞）を含む入力群。
const CORPUS: &[&str] = &[
    "",
    "a",
    "lo valsi cu cadzu",
    "mi klama le zarci .i do mo",
    "zoi gy. abc .gy cu valsi",
    "la'o zoi Name zoi .i",
    "zo si valsi si",
    "mi sa do klama",
    "lu mi klama li'u su",
    "bi'u zei dirba bu ku",
    "ba'e mi zo'u do",
    "pe'i ko'a broda .ije ke'a",
    "BRODA brodrkoja'a .djan. ui",
    "saiy iy y'y",
];

fn corpus() -> Vec<&'static [u8]> {
    CORPUS.iter().map(|t| t.as_bytes()).collect()
}

/// 契約違反 1 件。縮小時の同一性判定のため、種類・規則・AST モードを構造として持つ。
#[derive(Debug)]
pub(crate) struct Violation {
    pub(crate) kind: &'static str,
    pub(crate) rule: String,
    pub(crate) ast: bool,
    /// 呼び出し直前に新しい世代を始めた（メモが空）か。空でないと失敗経路を通らずメモの値が返りうる。
    pub(crate) cold: bool,
    pub(crate) detail: String,
}

impl Violation {
    /// 縮小で保つべき同一性：違反の種類・規則・AST モード（入力や位置は縮小で変わってよい）。
    pub(crate) fn key(&self) -> String {
        let memo = if self.cold { "cold" } else { "warm" };
        format!("{} {} ast={} memo={memo}", self.kind, self.rule, self.ast)
    }
}

impl std::fmt::Display for Violation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.kind, self.detail)
    }
}

pub(crate) fn run_contract(rules: &[(&str, RuleFn)], corpus: &[&[u8]]) -> Vec<Violation> {
    run_contract_in(Mode::Peg, rules, corpus)
}

fn run_contract_in(mode: Mode, rules: &[(&str, RuleFn)], corpus: &[&[u8]]) -> Vec<Violation> {
    let mut failures = Vec::new();
    let mut p = Box::new(LojbanParser::new());
    p.set_mode(mode);
    p.set_recursion_limit(64);
    for &s in corpus {
        let text = String::from_utf8_lossy(s);
        let len = s.len() as i32;
        for (ast, cold) in [(false, false), (true, false), (false, true), (true, true)] {
            for &(name, rule) in rules {
                // 解析開始時と同じ状態（世代・ゲート走査）を作り、規則を単独で呼ぶ。
                p.parse_bytes(s, StartRule::LojbanText);
                for pos in -1..=len {
                    // cold では新しい世代を始めてメモを空にする（ゲートは入力ごとの走査結果のまま）。
                    // こうしないと、解析済みの失敗がメモから返り、AST の巻き戻し経路を通らない。
                    if cold {
                        p.begin_generation();
                    }
                    p.recursion_depth = 0;
                    p.limit_error = None;
                    p.ast_len = 0;
                    p.ast_truncated = false;
                    p.ast_mode = ast;
                    let max_before = p.max_pos;
                    let call = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                        rule(&mut p, s, pos)
                    }));
                    let violation = |kind, detail| Violation {
                        kind,
                        rule: name.to_string(),
                        ast,
                        cold,
                        detail,
                    };
                    let Ok(r) = call else {
                        let detail = format!("{name}({text:?}, pos={pos}, ast={ast})");
                        failures.push(violation("panic", detail));
                        *p = LojbanParser::new();
                        p.set_mode(mode);
                        p.set_recursion_limit(64);
                        p.parse_bytes(s, StartRule::LojbanText);
                        continue;
                    };
                    let limited = p.limit_error.is_some();
                    p.ast_mode = false;
                    let ctx =
                        || format!("{name}({text:?}, pos={pos}, ast={ast}, cold={cold}) = {r}");
                    if pos < 0 {
                        if r != -1 {
                            failures.push(violation("INV-15 result", ctx()));
                        }
                        if p.ast_len != 0 || p.ast_truncated || p.max_pos != max_before {
                            failures.push(violation("INV-15 side effect", ctx()));
                        }
                        continue;
                    }
                    // INV-17（失敗した規則は AST を巻き戻す）は再帰上限に達した呼び出しにも課す。
                    if ast && r < 0 && (p.ast_len != 0 || p.ast_truncated) {
                        failures.push(violation("INV-17", ctx()));
                    }
                    // 位置の事後条件（INV-16）だけは、上限で打ち切られた呼び出しを除外する。
                    if limited {
                        continue;
                    }
                    if !(r == -1 || (pos <= r && r <= len)) {
                        failures.push(violation("INV-16", ctx()));
                    }
                }
            }
        }
    }
    failures
}

/// 512 MiB のスタックで実行する。スレッド名は呼び出し元（libtest のテスト名）を引き継ぎ、
/// 中の panic はそのまま再送出するので、失敗の報告は直接実行したときと同じ形になる
/// （mutation controls はスレッド名と panic 位置で assertion 失敗を判定する）。
pub(crate) fn on_big_stack<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> T {
    let mut b = std::thread::Builder::new().stack_size(512 << 20);
    if let Some(name) = std::thread::current().name() {
        b = b.name(name.to_string());
    }
    b.spawn(f)
        .unwrap()
        .join()
        .unwrap_or_else(|e| std::panic::resume_unwind(e))
}

#[test]
fn every_rule_satisfies_the_position_and_ast_contract() {
    let all = on_big_stack(|| run_contract(RULES, &corpus()));
    if let Ok(path) = std::env::var("LOJBAN_CONTRACT_DUMP") {
        let lines: Vec<String> = all.iter().map(ToString::to_string).collect();
        std::fs::write(path, lines.join("\n")).unwrap();
    }
    let failures = &all;
    assert!(
        failures.is_empty(),
        "{} violations, first: {:#?}",
        failures.len(),
        &failures[..failures.len().min(10)]
    );
}

/// camxes モード（#96）でも、同じ契約が成り立つ。数字を含む入力を加える。
#[test]
fn every_rule_satisfies_the_contract_in_the_camxes_mode() {
    let failures = on_big_stack(|| {
        let mut inputs = corpus();
        for text in ["li 1,0 pa2 ,3 cu 4mo", "la d3n. 2 bu 5a 6'a 7", "88"] {
            inputs.push(text.as_bytes());
        }
        run_contract_in(Mode::Camxes, RULES, &inputs)
    });
    assert!(failures.is_empty(), "{failures:#?}");
}

/// 規則表が実装と同期していること（規則の追加・削除で網羅性が崩れないこと）。
#[test]
fn rule_table_lists_every_rule_function() {
    let mut found = Vec::new();
    let mut other = Vec::new();
    for file in [
        "erasure.rs",
        "grammar.rs",
        "lib.rs",
        "phonology.rs",
        "vy_cache.rs",
        "tables.rs",
    ] {
        let src =
            std::fs::read_to_string(format!("{}/src/{file}", env!("CARGO_MANIFEST_DIR"))).unwrap();
        for line in src.lines() {
            if let Some(i) = line.find("fn r_") {
                let rest = &line[i + 3..];
                let name = rest[..rest.find(['(', '<']).unwrap()].to_string();
                if rest.contains("(&mut self, s: &[u8], pos: i32) -> i32") {
                    found.push(name);
                } else {
                    other.push(name); // 追加引数を取る規則関数：適合器が必要
                }
            }
        }
    }
    found.sort();
    other.sort();
    let table: Vec<String> = RULES
        .iter()
        .filter(|(n, _)| !n.contains('['))
        .map(|(n, _)| n.to_string())
        .collect();
    assert_eq!(found, table);
    assert!(table.len() >= 450);
    // 追加引数を取る規則関数は、すべて少なくとも 1 つの適合器で表に載っている（除外はない）。
    let mut adapted: Vec<String> = RULES
        .iter()
        .filter_map(|(n, _)| n.split_once('[').map(|(b, _)| b.to_string()))
        .collect();
    adapted.dedup();
    assert_eq!(other, adapted);
    assert_eq!(other.len(), 7, "{other:?}");
}

/// 負の対照：位置の事後条件を破る規則を混ぜると検出される。
#[test]
fn contract_checker_detects_a_broken_rule() {
    fn overshoots(_: &mut LojbanParser, s: &[u8], _pos: i32) -> i32 {
        s.len() as i32 + 1
    }
    fn negative_ok(_: &mut LojbanParser, _: &[u8], pos: i32) -> i32 {
        if pos < 0 {
            0
        } else {
            -1
        }
    }
    let f = on_big_stack(|| {
        run_contract(
            &[("overshoots", overshoots), ("neg", negative_ok)],
            &corpus(),
        )
    });
    assert!(f.iter().any(|m| m.kind == "INV-16"));
    assert!(f.iter().any(|m| m.kind == "INV-15 result"));
    // 再帰上限に達した失敗でも、AST を巻き戻さなければ INV-17 違反として検出される。
    fn leaks_on_limit(p: &mut LojbanParser, _: &[u8], pos: i32) -> i32 {
        if pos >= 0 {
            p.limit_error = Some(crate::ParseLimit::RecursionLimit);
            p.ast_push_enter(1, pos);
        }
        -1
    }
    let f = on_big_stack(|| run_contract(&[("leaks", leaks_on_limit)], &corpus()));
    assert!(f.iter().any(|m| m.kind == "INV-17" && m.rule == "leaks"));
    fn panics(_: &mut LojbanParser, s: &[u8], pos: i32) -> i32 {
        i32::from(s[pos as usize])
    }
    let f = on_big_stack(|| run_contract(&[("panics", panics)], &corpus()));
    assert!(f.iter().any(|m| m.kind == "panic" && m.rule == "panics"));
}

/// INV-15〜17 の有界全数検証：30 記号（小文字 26・`'`・`.`・`,`・空白）からなる長さ
/// `LOJBAN_EXHAUSTIVE_LEN`（既定 3）以下の全入力 × 全規則 × 全位置 × 通常/AST × メモ温/冷。
/// 時間がかかるので通常は実行しない（`cargo test --release -- --ignored exhaustive`）。
#[test]
#[ignore]
fn exhaustive_contract_on_all_short_inputs() {
    let max_len: usize = std::env::var("LOJBAN_EXHAUSTIVE_LEN")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(3);
    const ALPHABET: &[u8] = b"abcdefghijklmnopqrstuvwxyz'., ";
    let (count, failures) = on_big_stack(move || {
        let mut failures = Vec::new();
        let mut count = 0usize;
        let mut text = Vec::new();
        for len in 0..=max_len {
            let total = ALPHABET.len().pow(len as u32);
            for mut n in 0..total {
                text.clear();
                for _ in 0..len {
                    text.push(ALPHABET[n % ALPHABET.len()]);
                    n /= ALPHABET.len();
                }
                count += 1;
                let f = run_contract(RULES, &[&text]);
                if !f.is_empty() {
                    failures.extend(f);
                    if failures.len() > 20 {
                        return (count, failures);
                    }
                }
            }
        }
        (count, failures)
    });
    eprintln!("checked {count} inputs");
    assert!(
        failures.is_empty(),
        "{:#?}",
        &failures[..failures.len().min(10)]
    );
}
