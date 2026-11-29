//! AOT-compiled Lojban PEG parser with fixed-capacity transactional AST recording.
//! The grammar is included in grammar/lojban.peg; the original generator is not included.
#![cfg_attr(target_arch = "wasm32", no_std)]
#![allow(non_snake_case, non_upper_case_globals, unused_variables, unused_mut, unused_assignments, dead_code, static_mut_refs)]

const CC_LUT_0: [bool; 256] = [
    false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false,
    false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false,
    false, false, false, false, false, false, false, true, false, false, false, false, false, false, false, false,
    false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false,
    false, false, false, false, false, false, false, false, true, false, false, false, false, false, false, false,
    false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false,
    false, false, false, false, false, false, false, false, true, false, false, false, false, false, false, false,
    false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false,
    false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false,
    false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false,
    false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false,
    false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false,
    false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false,
    false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false,
    false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false,
    false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false,
];
const CC_LUT_1: [bool; 256] = [
    false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false,
    false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false,
    false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false,
    false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false,
    false, true, false, false, false, true, false, false, false, true, false, false, false, false, false, true,
    false, false, false, false, false, true, false, false, false, false, false, false, false, false, false, false,
    false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false,
    false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false,
    false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false,
    false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false,
    false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false,
    false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false,
    false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false,
    false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false,
    false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false,
    false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false,
];
const CC_LUT_2: [bool; 256] = [
    false, false, false, false, false, false, false, false, false, true, true, false, false, true, false, false,
    false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false,
    true, true, false, false, false, false, false, false, false, false, false, false, false, false, true, false,
    false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, true,
    false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false,
    false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false,
    false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false,
    false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false,
    false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false,
    false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false,
    false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false,
    false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false,
    false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false,
    false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false,
    false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false,
    false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false,
];


// 音韻論・字句判定用の高速LUT（256バイト + 32エントリビットマスク）
const F_VOICED: u8   = 0x01;
const F_UNVOICED: u8 = 0x02;
const F_SYLLABIC: u8 = 0x04;
const F_CONS: u8     = 0x07;
const F_VOWEL: u8    = 0x08;
const F_Y: u8        = 0x10;
const F_VY: u8       = 0x18;
const F_H: u8        = 0x20;
const F_SPACE: u8    = 0x40;
const F_STRESSED: u8 = 0x80;

const CHAR_FLAGS: [u8; 256] = [
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x40, 0x40, 0x00, 0x00, 0x40, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x40, 0x40, 0x00, 0x00, 0x00, 0x00, 0x00, 0x20, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x40, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x40,
    0x00, 0x88, 0x01, 0x02, 0x01, 0x88, 0x02, 0x01, 0x20, 0x88, 0x01, 0x02, 0x04, 0x04, 0x04, 0x88,
    0x02, 0x00, 0x04, 0x02, 0x02, 0x88, 0x01, 0x00, 0x02, 0x10, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x08, 0x01, 0x02, 0x01, 0x08, 0x02, 0x01, 0x20, 0x08, 0x01, 0x02, 0x04, 0x04, 0x04, 0x08,
    0x02, 0x00, 0x04, 0x02, 0x02, 0x08, 0x01, 0x00, 0x02, 0x10, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
];
const FORBIDDEN_PAIR_MASK: [u32; 32] = [
    0x00000000, 0x00000000, 0x0119084C, 0x0548049C, 0x01190858, 0x00000000, 0x044004D4, 0x011908C8,
    0x00000000, 0x00000000, 0x05190C48, 0x05400C94, 0x00001000, 0x04002000, 0x00004000, 0x00000000,
    0x04410494, 0x00000000, 0x00040000, 0x0448049C, 0x04500494, 0x00000000, 0x01590848, 0x00000000,
    0x05400C9C, 0x00000000, 0x05190C48, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];
const INITIAL_PAIR_MASK: [u32; 32] = [
    0x00000000, 0x00000000, 0x00041000, 0x00157840, 0x04040400, 0x00000000, 0x00041000, 0x00041000,
    0x00000000, 0x00000000, 0x00402094, 0x00041000, 0x00000000, 0x00041000, 0x00000000, 0x00000000,
    0x00041000, 0x00000000, 0x00000000, 0x00157840, 0x000C0008, 0x00000000, 0x00041000, 0x00000000,
    0x00041000, 0x00000000, 0x00402094, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];

// 全121 selma'o（597語）の最小フラットTrie（約10 KiB、L1d常駐）
#[derive(Clone, Copy)]
#[repr(C)]
struct TrieNode {
    next: [u16; 7],
    selmao: u8,
    has_child: u8,
}

const SELMAO_A: u8 = 1;
const SELMAO_BAI: u8 = 2;
const SELMAO_BAhE: u8 = 3;
const SELMAO_BE: u8 = 4;
const SELMAO_BEI: u8 = 5;
const SELMAO_BEhO: u8 = 6;
const SELMAO_BIhE: u8 = 7;
const SELMAO_BIhI: u8 = 8;
const SELMAO_BO: u8 = 9;
const SELMAO_BOI: u8 = 10;
const SELMAO_BU: u8 = 11;
const SELMAO_BY: u8 = 12;
const SELMAO_CAI: u8 = 13;
const SELMAO_CAhA: u8 = 14;
const SELMAO_CEI: u8 = 15;
const SELMAO_CEhE: u8 = 16;
const SELMAO_CO: u8 = 17;
const SELMAO_COI: u8 = 18;
const SELMAO_CU: u8 = 19;
const SELMAO_CUhE: u8 = 20;
const SELMAO_DAhO: u8 = 21;
const SELMAO_DOI: u8 = 22;
const SELMAO_DOhU: u8 = 23;
const SELMAO_FA: u8 = 24;
const SELMAO_FAhA: u8 = 25;
const SELMAO_FAhO: u8 = 26;
const SELMAO_FEhE: u8 = 27;
const SELMAO_FEhU: u8 = 28;
const SELMAO_FIhO: u8 = 29;
const SELMAO_FOI: u8 = 30;
const SELMAO_FUhA: u8 = 31;
const SELMAO_FUhE: u8 = 32;
const SELMAO_FUhO: u8 = 33;
const SELMAO_GA: u8 = 34;
const SELMAO_GAhO: u8 = 35;
const SELMAO_GEhU: u8 = 36;
const SELMAO_GI: u8 = 37;
const SELMAO_GIhA: u8 = 38;
const SELMAO_GOI: u8 = 39;
const SELMAO_GOhA: u8 = 40;
const SELMAO_GUhA: u8 = 41;
const SELMAO_I: u8 = 42;
const SELMAO_JA: u8 = 43;
const SELMAO_JAI: u8 = 44;
const SELMAO_JOI: u8 = 45;
const SELMAO_JOhI: u8 = 46;
const SELMAO_KE: u8 = 47;
const SELMAO_KEI: u8 = 48;
const SELMAO_KEhE: u8 = 49;
const SELMAO_KI: u8 = 50;
const SELMAO_KOhA: u8 = 51;
const SELMAO_KU: u8 = 52;
const SELMAO_KUhE: u8 = 53;
const SELMAO_KUhO: u8 = 54;
const SELMAO_LA: u8 = 55;
const SELMAO_LAU: u8 = 56;
const SELMAO_LAhE: u8 = 57;
const SELMAO_LE: u8 = 58;
const SELMAO_LEhU: u8 = 59;
const SELMAO_LI: u8 = 60;
const SELMAO_LIhU: u8 = 61;
const SELMAO_LOhO: u8 = 62;
const SELMAO_LOhU: u8 = 63;
const SELMAO_LU: u8 = 64;
const SELMAO_LUhU: u8 = 65;
const SELMAO_MAI: u8 = 66;
const SELMAO_MAhO: u8 = 67;
const SELMAO_ME: u8 = 68;
const SELMAO_MEhU: u8 = 69;
const SELMAO_MOI: u8 = 70;
const SELMAO_MOhE: u8 = 71;
const SELMAO_MOhI: u8 = 72;
const SELMAO_NA: u8 = 73;
const SELMAO_NAI: u8 = 74;
const SELMAO_NAhE: u8 = 75;
const SELMAO_NAhU: u8 = 76;
const SELMAO_NIhE: u8 = 77;
const SELMAO_NIhO: u8 = 78;
const SELMAO_NOI: u8 = 79;
const SELMAO_NU: u8 = 80;
const SELMAO_NUhA: u8 = 81;
const SELMAO_NUhI: u8 = 82;
const SELMAO_NUhU: u8 = 83;
const SELMAO_PA: u8 = 84;
const SELMAO_PEhE: u8 = 85;
const SELMAO_PEhO: u8 = 86;
const SELMAO_PU: u8 = 87;
const SELMAO_RAhO: u8 = 88;
const SELMAO_ROI: u8 = 89;
const SELMAO_SA: u8 = 90;
const SELMAO_SE: u8 = 91;
const SELMAO_SEI: u8 = 92;
const SELMAO_SEhU: u8 = 93;
const SELMAO_SI: u8 = 94;
const SELMAO_SOI: u8 = 95;
const SELMAO_SU: u8 = 96;
const SELMAO_TAhE: u8 = 97;
const SELMAO_TEI: u8 = 98;
const SELMAO_TEhU: u8 = 99;
const SELMAO_TO: u8 = 100;
const SELMAO_TOI: u8 = 101;
const SELMAO_TUhE: u8 = 102;
const SELMAO_TUhU: u8 = 103;
const SELMAO_UI: u8 = 104;
const SELMAO_VA: u8 = 105;
const SELMAO_VAU: u8 = 106;
const SELMAO_VEI: u8 = 107;
const SELMAO_VEhA: u8 = 108;
const SELMAO_VEhO: u8 = 109;
const SELMAO_VIhA: u8 = 110;
const SELMAO_VUhO: u8 = 111;
const SELMAO_VUhU: u8 = 112;
const SELMAO_XI: u8 = 113;
const SELMAO_ZAhO: u8 = 114;
const SELMAO_ZEI: u8 = 115;
const SELMAO_ZEhA: u8 = 116;
const SELMAO_ZI: u8 = 117;
const SELMAO_ZIhE: u8 = 118;
const SELMAO_ZO: u8 = 119;
const SELMAO_ZOI: u8 = 120;
const SELMAO_ZOhU: u8 = 121;

const TRIE_ROOT: [u16; 256] = [
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 1, 73, 23, 7, 2, 76, 139, 0, 359, 3, 18, 99, 47, 43, 5,
    64, 0, 39, 11, 27, 6, 52, 0, 220, 202, 15, 0, 0, 0, 0, 0,
    0, 1, 73, 23, 7, 2, 76, 139, 0, 359, 3, 18, 99, 47, 43, 5,
    64, 0, 39, 11, 27, 6, 52, 0, 220, 202, 15, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
];

const TRIE_SYM: [u8; 256] = [
    7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7,
    7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7,
    7, 7, 7, 7, 7, 7, 7, 6, 7, 7, 7, 7, 6, 7, 7, 7,
    7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7,
    7, 0, 7, 7, 7, 1, 7, 7, 6, 2, 7, 7, 7, 7, 7, 3,
    7, 7, 7, 7, 7, 4, 7, 7, 7, 5, 7, 7, 7, 7, 7, 7,
    7, 0, 7, 7, 7, 1, 7, 7, 6, 2, 7, 7, 7, 7, 7, 3,
    7, 7, 7, 7, 7, 4, 7, 7, 7, 5, 7, 7, 7, 7, 7, 7,
    7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7,
    7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7,
    7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7,
    7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7,
    7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7,
    7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7,
    7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7,
    7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7,
];

const TRIE_NODES: [TrieNode; 701] = [
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 0, has_child: 0 },
    TrieNode { next: [0, 0, 565, 0, 557, 0, 540], selmao: 1, has_child: 1 },
    TrieNode { next: [0, 0, 568, 0, 0, 0, 551], selmao: 1, has_child: 1 },
    TrieNode { next: [68, 186, 4, 177, 240, 210, 0], selmao: 0, has_child: 1 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 37], selmao: 1, has_child: 1 },
    TrieNode { next: [0, 0, 553, 0, 0, 0, 548], selmao: 1, has_child: 1 },
    TrieNode { next: [558, 578, 563, 554, 571, 0, 542], selmao: 1, has_child: 1 },
    TrieNode { next: [270, 80, 34, 148, 8, 207, 0], selmao: 0, has_child: 1 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 9], selmao: 40, has_child: 1 },
    TrieNode { next: [279, 507, 22, 10, 464, 0, 0], selmao: 0, has_child: 1 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 2, has_child: 0 },
    TrieNode { next: [130, 195, 12, 494, 468, 217, 0], selmao: 0, has_child: 1 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 13], selmao: 94, has_child: 1 },
    TrieNode { next: [620, 446, 680, 465, 14, 0, 0], selmao: 0, has_child: 1 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 2, has_child: 0 },
    TrieNode { next: [16, 307, 403, 304, 156, 222, 0], selmao: 0, has_child: 1 },
    TrieNode { next: [0, 0, 416, 0, 17, 0, 162], selmao: 117, has_child: 1 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 2, has_child: 0 },
    TrieNode { next: [71, 254, 19, 56, 103, 211, 0], selmao: 0, has_child: 1 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 20], selmao: 50, has_child: 1 },
    TrieNode { next: [641, 264, 21, 489, 51, 0, 0], selmao: 0, has_child: 1 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 2, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 2, has_child: 0 },
    TrieNode { next: [58, 235, 83, 239, 24, 206, 0], selmao: 0, has_child: 1 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 25], selmao: 19, has_child: 1 },
    TrieNode { next: [670, 268, 226, 447, 26, 0, 0], selmao: 0, has_child: 1 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 2, has_child: 0 },
    TrieNode { next: [61, 295, 31, 198, 28, 218, 0], selmao: 0, has_child: 1 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 29], selmao: 51, has_child: 1 },
    TrieNode { next: [418, 535, 30, 511, 536, 0, 0], selmao: 0, has_child: 1 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 2, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 32], selmao: 51, has_child: 1 },
    TrieNode { next: [288, 585, 137, 524, 33, 0, 0], selmao: 0, has_child: 1 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 2, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 35], selmao: 51, has_child: 1 },
    TrieNode { next: [690, 375, 529, 36, 374, 0, 0], selmao: 0, has_child: 1 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 2, has_child: 0 },
    TrieNode { next: [619, 151, 497, 144, 38, 0, 0], selmao: 0, has_child: 1 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 2, has_child: 0 },
    TrieNode { next: [90, 258, 40, 500, 180, 216, 0], selmao: 0, has_child: 1 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 41], selmao: 51, has_child: 1 },
    TrieNode { next: [42, 637, 89, 677, 292, 0, 0], selmao: 0, has_child: 1 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 2, has_child: 0 },
    TrieNode { next: [192, 281, 44, 334, 231, 214, 0], selmao: 0, has_child: 1 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 45], selmao: 80, has_child: 1 },
    TrieNode { next: [289, 458, 46, 459, 488, 0, 0], selmao: 0, has_child: 1 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 2, has_child: 0 },
    TrieNode { next: [86, 145, 169, 340, 48, 213, 0], selmao: 0, has_child: 1 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 49], selmao: 84, has_child: 1 },
    TrieNode { next: [596, 472, 50, 246, 88, 0, 0], selmao: 0, has_child: 1 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 2, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 2, has_child: 0 },
    TrieNode { next: [53, 521, 265, 396, 284, 219, 0], selmao: 0, has_child: 1 },
    TrieNode { next: [0, 0, 483, 0, 645, 0, 54], selmao: 105, has_child: 1 },
    TrieNode { next: [671, 448, 599, 143, 55, 0, 0], selmao: 0, has_child: 1 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 2, has_child: 0 },
    TrieNode { next: [0, 0, 57, 0, 0, 0, 384], selmao: 51, has_child: 1 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 2, has_child: 0 },
    TrieNode { next: [0, 0, 225, 0, 116, 0, 59], selmao: 87, has_child: 1 },
    TrieNode { next: [229, 583, 60, 686, 290, 0, 0], selmao: 0, has_child: 1 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 2, has_child: 0 },
    TrieNode { next: [0, 0, 106, 0, 417, 0, 62], selmao: 51, has_child: 1 },
    TrieNode { next: [245, 528, 63, 592, 611, 0, 0], selmao: 0, has_child: 1 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 2, has_child: 0 },
    TrieNode { next: [95, 223, 152, 113, 65, 215, 0], selmao: 0, has_child: 1 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 66], selmao: 87, has_child: 1 },
    TrieNode { next: [120, 67, 230, 683, 473, 0, 0], selmao: 0, has_child: 1 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 2, has_child: 0 },
    TrieNode { next: [0, 0, 361, 0, 481, 0, 69], selmao: 43, has_child: 1 },
    TrieNode { next: [451, 138, 70, 582, 0, 0, 0], selmao: 0, has_child: 1 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 2, has_child: 0 },
    TrieNode { next: [0, 0, 72, 0, 610, 0, 93], selmao: 80, has_child: 1 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 2, has_child: 0 },
    TrieNode { next: [74, 134, 166, 174, 176, 205, 0], selmao: 0, has_child: 1 },
    TrieNode { next: [0, 0, 75, 0, 107, 0, 127], selmao: 87, has_child: 1 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 2, has_child: 0 },
    TrieNode { next: [111, 247, 77, 276, 277, 208, 0], selmao: 0, has_child: 1 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 78], selmao: 24, has_child: 1 },
    TrieNode { next: [278, 79, 244, 315, 485, 0, 0], selmao: 0, has_child: 1 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 2, has_child: 0 },
    TrieNode { next: [0, 0, 378, 0, 0, 0, 81], selmao: 51, has_child: 1 },
    TrieNode { next: [688, 377, 82, 673, 376, 0, 0], selmao: 0, has_child: 1 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 2, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 84], selmao: 84, has_child: 1 },
    TrieNode { next: [0, 110, 510, 85, 118, 0, 0], selmao: 0, has_child: 1 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 2, has_child: 0 },
    TrieNode { next: [0, 0, 441, 0, 87, 0, 108], selmao: 51, has_child: 1 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 2, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 2, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 2, has_child: 0 },
    TrieNode { next: [0, 0, 160, 0, 501, 0, 91], selmao: 51, has_child: 1 },
    TrieNode { next: [119, 492, 92, 518, 593, 0, 0], selmao: 0, has_child: 1 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 2, has_child: 0 },
    TrieNode { next: [94, 234, 129, 509, 586, 0, 0], selmao: 0, has_child: 1 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 2, has_child: 0 },
    TrieNode { next: [0, 0, 513, 0, 616, 0, 96], selmao: 84, has_child: 1 },
    TrieNode { next: [98, 600, 667, 301, 97, 0, 0], selmao: 0, has_child: 1 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 2, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 2, has_child: 0 },
    TrieNode { next: [124, 100, 121, 189, 419, 212, 0], selmao: 0, has_child: 1 },
    TrieNode { next: [0, 0, 427, 0, 0, 0, 101], selmao: 58, has_child: 1 },
    TrieNode { next: [102, 431, 429, 630, 433, 0, 0], selmao: 0, has_child: 1 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 2, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 104], selmao: 52, has_child: 1 },
    TrieNode { next: [660, 410, 618, 411, 105, 0, 0], selmao: 0, has_child: 1 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 2, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 2, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 2, has_child: 0 },
    TrieNode { next: [381, 117, 109, 442, 491, 0, 0], selmao: 0, has_child: 1 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 2, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 2, has_child: 0 },
    TrieNode { next: [0, 0, 275, 0, 112, 0, 132], selmao: 24, has_child: 1 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 2, has_child: 0 },
    TrieNode { next: [0, 0, 463, 0, 0, 0, 114], selmao: 39, has_child: 1 },
    TrieNode { next: [0, 339, 115, 621, 338, 0, 0], selmao: 0, has_child: 1 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 2, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 2, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 2, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 2, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 2, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 2, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 122], selmao: 60, has_child: 1 },
    TrieNode { next: [594, 123, 466, 615, 435, 0, 0], selmao: 0, has_child: 1 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 2, has_child: 0 },
    TrieNode { next: [0, 0, 412, 0, 415, 0, 125], selmao: 55, has_child: 1 },
    TrieNode { next: [604, 423, 413, 699, 126, 0, 0], selmao: 0, has_child: 1 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 2, has_child: 0 },
    TrieNode { next: [581, 161, 128, 689, 595, 0, 0], selmao: 0, has_child: 1 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 2, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 2, has_child: 0 },
    TrieNode { next: [0, 0, 227, 0, 131, 0, 602], selmao: 90, has_child: 1 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 2, has_child: 0 },
    TrieNode { next: [311, 133, 668, 312, 362, 0, 0], selmao: 0, has_child: 1 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 2, has_child: 0 },
    TrieNode { next: [0, 0, 164, 0, 0, 0, 135], selmao: 4, has_child: 1 },
    TrieNode { next: [280, 261, 136, 165, 636, 0, 0], selmao: 0, has_child: 1 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 2, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 2, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 2, has_child: 0 },
    TrieNode { next: [140, 183, 327, 322, 323, 209, 0], selmao: 0, has_child: 1 },
    TrieNode { next: [0, 0, 480, 0, 155, 0, 141], selmao: 34, has_child: 1 },
    TrieNode { next: [142, 201, 634, 325, 287, 0, 0], selmao: 0, has_child: 1 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 2, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 2, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 2, has_child: 0 },
    TrieNode { next: [0, 0, 444, 0, 0, 0, 146], selmao: 68, has_child: 1 },
    TrieNode { next: [147, 159, 487, 434, 443, 0, 0], selmao: 0, has_child: 1 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 2, has_child: 0 },
    TrieNode { next: [0, 0, 273, 0, 0, 0, 149], selmao: 51, has_child: 1 },
    TrieNode { next: [597, 150, 379, 383, 274, 0, 0], selmao: 0, has_child: 1 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 2, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 2, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 153], selmao: 84, has_child: 1 },
    TrieNode { next: [679, 484, 661, 154, 363, 0, 0], selmao: 0, has_child: 1 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 2, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 2, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 157], selmao: 117, has_child: 1 },
    TrieNode { next: [291, 158, 407, 471, 601, 0, 0], selmao: 0, has_child: 1 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 2, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 2, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 2, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 3, has_child: 0 },
    TrieNode { next: [588, 163, 474, 691, 486, 0, 0], selmao: 0, has_child: 1 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 3, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 5, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 6, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 167], selmao: 84, has_child: 1 },
    TrieNode { next: [0, 168, 173, 172, 614, 0, 0], selmao: 0, has_child: 1 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 7, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 170], selmao: 51, has_child: 1 },
    TrieNode { next: [382, 263, 171, 380, 617, 0, 0], selmao: 0, has_child: 1 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 8, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 8, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 8, has_child: 0 },
    TrieNode { next: [0, 0, 175, 0, 0, 0, 0], selmao: 9, has_child: 1 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 10, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 298], selmao: 11, has_child: 1 },
    TrieNode { next: [0, 0, 364, 0, 0, 0, 178], selmao: 43, has_child: 1 },
    TrieNode { next: [613, 367, 369, 179, 366, 0, 0], selmao: 0, has_child: 1 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 12, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 181], selmao: 51, has_child: 1 },
    TrieNode { next: [590, 228, 527, 182, 293, 0, 0], selmao: 0, has_child: 1 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 12, has_child: 0 },
    TrieNode { next: [0, 0, 666, 0, 0, 0, 184], selmao: 34, has_child: 1 },
    TrieNode { next: [658, 643, 321, 185, 326, 0, 0], selmao: 0, has_child: 1 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 12, has_child: 0 },
    TrieNode { next: [0, 0, 467, 0, 0, 0, 187], selmao: 43, has_child: 1 },
    TrieNode { next: [454, 262, 360, 188, 608, 0, 0], selmao: 0, has_child: 1 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 12, has_child: 0 },
    TrieNode { next: [0, 0, 428, 0, 0, 0, 190], selmao: 58, has_child: 1 },
    TrieNode { next: [191, 432, 430, 436, 437, 0, 0], selmao: 0, has_child: 1 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 12, has_child: 0 },
    TrieNode { next: [0, 0, 452, 0, 269, 0, 193], selmao: 73, has_child: 1 },
    TrieNode { next: [194, 455, 612, 530, 457, 0, 0], selmao: 0, has_child: 1 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 12, has_child: 0 },
    TrieNode { next: [0, 0, 523, 0, 0, 0, 196], selmao: 91, has_child: 1 },
    TrieNode { next: [639, 197, 638, 587, 525, 0, 0], selmao: 0, has_child: 1 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 12, has_child: 0 },
    TrieNode { next: [0, 0, 534, 0, 0, 0, 199], selmao: 100, has_child: 1 },
    TrieNode { next: [200, 453, 533, 303, 598, 0, 0], selmao: 0, has_child: 1 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 12, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 12, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 203], selmao: 0, has_child: 1 },
    TrieNode { next: [0, 0, 0, 0, 0, 204, 0], selmao: 0, has_child: 1 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 12, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 12, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 12, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 12, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 12, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 12, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 12, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 12, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 12, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 12, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 12, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 12, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 12, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 12, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 12, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 12, has_child: 0 },
    TrieNode { next: [515, 522, 681, 512, 642, 221, 0], selmao: 0, has_child: 1 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 12, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 12, has_child: 0 },
    TrieNode { next: [0, 0, 224, 0, 0, 0, 252], selmao: 39, has_child: 1 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 13, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 13, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 13, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 13, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 13, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 14, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 14, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 232], selmao: 80, has_child: 1 },
    TrieNode { next: [475, 257, 476, 233, 477, 0, 0], selmao: 0, has_child: 1 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 14, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 14, has_child: 0 },
    TrieNode { next: [0, 0, 236, 0, 0, 0, 237], selmao: 45, has_child: 1 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 15, has_child: 0 },
    TrieNode { next: [414, 238, 490, 365, 409, 0, 0], selmao: 0, has_child: 1 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 16, has_child: 0 },
    TrieNode { next: [0, 0, 243, 0, 0, 0, 250], selmao: 17, has_child: 1 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 241], selmao: 43, has_child: 1 },
    TrieNode { next: [591, 368, 242, 631, 665, 0, 0], selmao: 0, has_child: 1 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 18, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 18, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 18, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 18, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 18, has_child: 0 },
    TrieNode { next: [0, 0, 479, 0, 0, 0, 248], selmao: 24, has_child: 1 },
    TrieNode { next: [674, 313, 662, 249, 314, 0, 0], selmao: 0, has_child: 1 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 18, has_child: 0 },
    TrieNode { next: [687, 352, 682, 251, 684, 0, 0], selmao: 0, has_child: 1 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 18, has_child: 0 },
    TrieNode { next: [622, 516, 589, 517, 253, 0, 0], selmao: 0, has_child: 1 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 18, has_child: 0 },
    TrieNode { next: [0, 0, 370, 0, 0, 0, 255], selmao: 47, has_child: 1 },
    TrieNode { next: [406, 371, 324, 256, 605, 0, 0], selmao: 0, has_child: 1 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 18, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 18, has_child: 0 },
    TrieNode { next: [0, 0, 482, 0, 0, 0, 259], selmao: 84, has_child: 1 },
    TrieNode { next: [676, 629, 260, 294, 519, 0, 0], selmao: 0, has_child: 1 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 18, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 18, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 18, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 18, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 18, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 266], selmao: 105, has_child: 1 },
    TrieNode { next: [654, 656, 653, 267, 655, 0, 0], selmao: 0, has_child: 1 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 18, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 20, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 20, has_child: 0 },
    TrieNode { next: [0, 0, 633, 0, 478, 0, 271], selmao: 51, has_child: 1 },
    TrieNode { next: [493, 373, 607, 272, 372, 0, 0], selmao: 0, has_child: 1 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 21, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 22, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 23, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 24, has_child: 0 },
    TrieNode { next: [0, 0, 316, 0, 0, 0, 386], selmao: 24, has_child: 1 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 317], selmao: 24, has_child: 1 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 24, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 25, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 25, has_child: 0 },
    TrieNode { next: [0, 0, 341, 0, 0, 0, 282], selmao: 39, has_child: 1 },
    TrieNode { next: [300, 0, 302, 672, 283, 0, 0], selmao: 0, has_child: 1 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 25, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 285], selmao: 105, has_child: 1 },
    TrieNode { next: [286, 640, 424, 657, 663, 0, 0], selmao: 0, has_child: 1 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 25, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 25, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 25, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 25, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 25, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 25, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 25, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 25, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 25, has_child: 0 },
    TrieNode { next: [0, 0, 531, 0, 0, 0, 296], selmao: 91, has_child: 1 },
    TrieNode { next: [669, 297, 0, 508, 532, 0, 0], selmao: 0, has_child: 1 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 25, has_child: 0 },
    TrieNode { next: [349, 350, 351, 644, 299, 0, 0], selmao: 0, has_child: 1 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 25, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 25, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 25, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 25, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 25, has_child: 0 },
    TrieNode { next: [0, 0, 698, 0, 0, 0, 305], selmao: 119, has_child: 1 },
    TrieNode { next: [310, 408, 306, 635, 700, 0, 0], selmao: 0, has_child: 1 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 25, has_child: 0 },
    TrieNode { next: [0, 0, 692, 0, 0, 0, 308], selmao: 84, has_child: 1 },
    TrieNode { next: [694, 696, 693, 309, 695, 0, 0], selmao: 0, has_child: 1 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 25, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 25, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 25, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 26, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 27, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 28, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 29, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 30, has_child: 0 },
    TrieNode { next: [318, 319, 632, 320, 659, 0, 0], selmao: 0, has_child: 1 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 31, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 32, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 33, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 34, has_child: 0 },
    TrieNode { next: [0, 0, 337, 0, 0, 0, 342], selmao: 34, has_child: 1 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 353], selmao: 34, has_child: 1 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 35, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 35, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 36, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 328], selmao: 37, has_child: 1 },
    TrieNode { next: [332, 329, 330, 331, 333, 0, 0], selmao: 0, has_child: 1 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 38, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 38, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 38, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 38, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 38, has_child: 0 },
    TrieNode { next: [0, 0, 462, 0, 0, 0, 335], selmao: 84, has_child: 1 },
    TrieNode { next: [346, 456, 460, 514, 336, 0, 0], selmao: 0, has_child: 1 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 39, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 39, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 39, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 39, has_child: 0 },
    TrieNode { next: [0, 0, 445, 0, 0, 0, 439], selmao: 40, has_child: 1 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 40, has_child: 0 },
    TrieNode { next: [348, 347, 345, 344, 343, 0, 0], selmao: 0, has_child: 1 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 40, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 40, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 40, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 40, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 40, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 40, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 40, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 40, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 40, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 40, has_child: 0 },
    TrieNode { next: [357, 354, 355, 356, 358, 0, 0], selmao: 0, has_child: 1 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 41, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 41, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 41, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 41, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 41, has_child: 0 },
    TrieNode { next: [547, 539, 561, 576, 567, 0, 537], selmao: 42, has_child: 1 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 43, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 44, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 45, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 45, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 45, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 45, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 45, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 45, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 45, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 46, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 48, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 49, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 51, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 51, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 51, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 51, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 51, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 51, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 51, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 51, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 51, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 51, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 51, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 51, has_child: 0 },
    TrieNode { next: [385, 388, 389, 390, 391, 0, 0], selmao: 0, has_child: 1 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 51, has_child: 0 },
    TrieNode { next: [392, 393, 394, 395, 387, 0, 0], selmao: 0, has_child: 1 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 51, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 51, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 51, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 51, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 51, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 51, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 51, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 51, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 51, has_child: 0 },
    TrieNode { next: [0, 0, 461, 0, 0, 0, 397], selmao: 84, has_child: 1 },
    TrieNode { next: [398, 399, 400, 401, 402, 0, 0], selmao: 0, has_child: 1 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 51, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 51, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 51, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 51, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 51, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 404], selmao: 117, has_child: 1 },
    TrieNode { next: [0, 697, 0, 405, 0, 0, 0], selmao: 0, has_child: 1 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 51, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 51, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 51, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 51, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 51, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 53, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 54, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 55, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 55, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 56, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 56, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 56, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 56, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 57, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 420], selmao: 64, has_child: 1 },
    TrieNode { next: [421, 426, 425, 422, 438, 0, 0], selmao: 0, has_child: 1 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 57, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 57, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 57, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 57, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 57, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 57, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 58, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 58, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 58, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 58, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 58, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 58, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 59, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 60, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 61, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 62, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 63, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 65, has_child: 0 },
    TrieNode { next: [506, 449, 450, 440, 685, 0, 0], selmao: 0, has_child: 1 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 66, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 66, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 67, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 69, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 70, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 70, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 70, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 70, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 70, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 71, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 72, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 73, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 74, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 75, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 75, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 75, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 75, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 76, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 77, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 78, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 78, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 79, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 79, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 79, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 80, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 80, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 80, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 80, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 469], selmao: 96, has_child: 1 },
    TrieNode { next: [584, 499, 664, 498, 470, 0, 0], selmao: 0, has_child: 1 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 80, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 80, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 80, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 80, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 80, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 81, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 82, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 83, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 84, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 84, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 84, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 84, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 84, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 84, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 84, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 84, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 84, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 84, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 84, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 84, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 84, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 84, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 84, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 84, has_child: 0 },
    TrieNode { next: [0, 0, 526, 0, 0, 0, 495], selmao: 84, has_child: 1 },
    TrieNode { next: [496, 504, 503, 505, 502, 0, 0], selmao: 0, has_child: 1 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 84, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 84, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 84, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 84, has_child: 0 },
    TrieNode { next: [0, 0, 520, 0, 0, 0, 623], selmao: 84, has_child: 1 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 84, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 84, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 84, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 84, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 84, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 84, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 84, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 84, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 84, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 84, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 84, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 84, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 84, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 84, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 84, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 85, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 86, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 88, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 89, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 89, has_child: 0 },
    TrieNode { next: [0, 0, 646, 0, 0, 0, 647], selmao: 91, has_child: 1 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 91, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 92, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 92, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 93, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 95, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 97, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 97, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 97, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 97, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 98, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 99, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 100, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 101, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 102, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 103, has_child: 0 },
    TrieNode { next: [538, 545, 579, 544, 560, 0, 0], selmao: 0, has_child: 1 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 104, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 104, has_child: 0 },
    TrieNode { next: [546, 541, 559, 564, 566, 0, 0], selmao: 0, has_child: 1 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 104, has_child: 0 },
    TrieNode { next: [562, 580, 543, 556, 574, 0, 0], selmao: 0, has_child: 1 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 104, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 104, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 104, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 104, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 104, has_child: 0 },
    TrieNode { next: [572, 550, 549, 569, 573, 0, 0], selmao: 0, has_child: 1 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 104, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 104, has_child: 0 },
    TrieNode { next: [570, 552, 555, 575, 577, 0, 0], selmao: 0, has_child: 1 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 104, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 104, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 104, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 104, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 104, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 104, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 104, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 104, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 104, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 104, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 104, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 104, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 104, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 104, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 104, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 104, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 104, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 104, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 104, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 104, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 104, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 104, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 104, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 104, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 104, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 104, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 104, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 104, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 104, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 104, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 104, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 104, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 104, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 104, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 104, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 104, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 104, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 104, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 104, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 104, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 104, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 104, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 104, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 104, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 104, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 104, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 104, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 104, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 104, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 104, has_child: 0 },
    TrieNode { next: [609, 603, 678, 675, 606, 0, 0], selmao: 0, has_child: 1 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 104, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 104, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 104, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 104, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 104, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 104, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 104, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 104, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 104, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 104, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 104, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 104, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 104, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 104, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 104, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 104, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 104, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 104, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 104, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 104, has_child: 0 },
    TrieNode { next: [628, 625, 624, 626, 627, 0, 0], selmao: 0, has_child: 1 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 104, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 104, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 104, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 104, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 104, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 104, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 104, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 104, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 104, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 104, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 104, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 104, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 104, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 104, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 104, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 104, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 104, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 104, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 104, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 104, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 104, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 106, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 107, has_child: 0 },
    TrieNode { next: [649, 651, 650, 652, 648, 0, 0], selmao: 0, has_child: 1 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 108, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 108, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 108, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 108, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 109, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 110, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 110, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 110, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 110, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 111, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 112, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 112, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 112, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 112, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 112, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 112, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 112, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 112, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 112, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 112, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 112, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 112, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 112, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 112, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 112, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 112, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 112, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 112, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 112, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 112, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 112, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 112, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 112, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 113, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 114, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 114, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 114, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 114, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 114, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 114, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 114, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 114, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 114, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 114, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 115, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 116, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 116, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 116, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 116, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 118, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 120, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 120, has_child: 0 },
    TrieNode { next: [0, 0, 0, 0, 0, 0, 0], selmao: 121, has_child: 0 },
];


#[inline(always)]
const fn mask128_has(lo: u64, hi: u64, sid: u8) -> bool {
    if sid < 64 {
        ((lo >> sid) & 1) != 0
    } else {
        ((hi >> (sid - 64)) & 1) != 0
    }
}


// BRIVLA (gismu / lujvo / fuhivla) は必ず語中（次の空白/EOFまで）に母音(a,e,i,o,u)を2個以上含む
#[inline(always)]
fn has_2_vowels_in_word(s: &[u8], pos: i32) -> bool {
    let mut p = pos as usize;
    let len = s.len();
    let mut v = 0u32;
    while p < len {
        let f = CHAR_FLAGS[s[p] as usize];
        if (f & F_SPACE) != 0 { break; }
        if (f & F_VOWEL) != 0 {
            v += 1;
            if v >= 2 { return true; }
        }
        p += 1;
    }
    false
}

const CHAR_BIT: [u32; 256] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000001, 0x00000002, 0x00000004, 0x00000008, 0x00000010, 0x00000020, 0x00000040,
    0x00000080, 0x00000100, 0x00000200, 0x00000400, 0x00000800, 0x00001000, 0x00002000, 0x00004000,
    0x00008000, 0x00010000, 0x00020000, 0x00040000, 0x00080000, 0x00100000, 0x00200000, 0x00400000,
    0x00800000, 0x01000000, 0x02000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000001, 0x00000002, 0x00000004, 0x00000008, 0x00000010, 0x00000020, 0x00000040,
    0x00000080, 0x00000100, 0x00000200, 0x00000400, 0x00000800, 0x00001000, 0x00002000, 0x00004000,
    0x00008000, 0x00010000, 0x00020000, 0x00040000, 0x00080000, 0x00100000, 0x00200000, 0x00400000,
    0x00800000, 0x01000000, 0x02000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];

// FUhE / CAI / UI のいずれかが位置 pos から開始しうるかの厳密な必要条件（偽陰性ゼロ）
#[inline(always)]
fn could_start_indicator(s: &[u8], pos: i32) -> bool {
    let p = pos as usize;
    let len = s.len();
    if p >= len { return false; }
    let b0 = s[p];
    let f0 = CHAR_FLAGS[b0 as usize];
    if (f0 & F_VOWEL) != 0 { return true; }
    if (f0 & F_CONS) == 0 || p + 1 >= len { return false; }
    let b1 = s[p + 1];
    if (CHAR_FLAGS[b1 as usize] & F_VOWEL) == 0 { return false; }
    let c0 = b0 | 32;
    let c1 = b1 | 32;
    if c0 == b'x' && c1 == b'u' { return true; }
    if p + 2 >= len { return false; }
    let b2 = s[p + 2];
    if b2 == b',' || (CHAR_FLAGS[b2 as usize] & F_H) != 0 { return true; }
    let c2 = b2 | 32;
    if c2 == b'i' {
        return (c1 == b'e' && c0 == b'p') || (c1 == b'a' && (c0 == b'c' || c0 == b's' || c0 == b'd'));
    }
    if c2 == b'u' {
        return c1 == b'a' && (c0 == b'k' || c0 == b'p');
    }
    false
}

// BY が位置 pos から開始しうるかの厳密な必要条件（偽陰性ゼロ）
#[inline(always)]
fn could_start_by(s: &[u8], pos: i32) -> bool {
    let p = pos as usize;
    let len = s.len();
    if p + 1 >= len { return false; }
    let b0 = s[p];
    let f0 = CHAR_FLAGS[b0 as usize];
    let b1 = s[p + 1];
    if (f0 & F_Y) != 0 {
        return b1 == b',' || (CHAR_FLAGS[b1 as usize] & F_H) != 0;
    }
    if (f0 & F_CONS) == 0 { return false; }
    if (b1 | 32) == b'y' { return true; }
    if (CHAR_FLAGS[b1 as usize] & F_VOWEL) != 0 && p + 2 < len {
        let b2 = s[p + 2];
        return b2 == b',' || (CHAR_FLAGS[b2 as usize] & F_H) != 0;
    }
    false
}

#[inline(always)]
const fn is_fd_pair(c0: u8, c1: u8) -> bool {
    let a = c0 | 32;
    let b = c1 | 32;
    (b == b'i' && (a == b'a' || a == b'e' || a == b'o')) || (a == b'a' && b == b'u')
}

#[inline(always)]
const fn is_d_pair(c0: u8, c1: u8) -> bool {
    let a = c0 | 32;
    let b = c1 | 32;
    let b_is_v = (CHAR_FLAGS[b as usize] & F_VOWEL) != 0;
    ((a == b'i' || a == b'u') && b_is_v)
        || (b == b'i' && (a == b'a' || a == b'e' || a == b'o'))
        || (a == b'a' && b == b'u')
}

#[inline(always)]
const fn is_sibilant_byte(b: u8) -> bool {
    let c = b | 32;
    c == b'c' || c == b's' || c == b'j' || c == b'z'
}

// 母音・y連続列に対する非再帰・O(1)空間の厳密DP（長さ3以上のレアケース用）
// 戻り値: (vowel_ok, y_ok, fd_ok, d_ok, nuc_len, glide_ok)
#[inline(never)]
fn eval_vy_run(s: &[u8], pos: usize) -> (bool, bool, bool, bool, i32, bool) {
    let len = s.len();
    let mut end = pos;
    while end < len && (CHAR_FLAGS[s[end] as usize] & F_VY) != 0 {
        end += 1;
    }
    let mut n1 = false;
    let mut n2 = false;
    let mut g1 = false;
    let mut g2 = false;
    let mut y1 = false;
    let mut cur_v = false;
    let mut cur_y = false;
    let mut cur_fd = false;
    let mut cur_d = false;
    let mut cur_nuc_len = 0i32;
    let mut cur_g = false;
    let mut q = end;
    while q > pos {
        q -= 1;
        let b0 = s[q];
        let c0 = b0 | 32;
        let has_next = q + 1 < end;
        let b1 = if has_next { s[q + 1] } else { 0 };
        cur_y = c0 == b'y' && (y1 || !n1);
        cur_v = c0 != b'y' && !n1;
        cur_fd = has_next && is_fd_pair(b0, b1) && !n2 && !g2;
        cur_d = cur_fd || (has_next && is_d_pair(b0, b1) && !n2 && !g2);
        cur_nuc_len = if cur_v { 1 } else if cur_d { 2 } else if cur_y && !n1 { 1 } else { 0 };
        let cur_nuc = cur_nuc_len != 0;
        cur_g = (c0 == b'i' || c0 == b'u') && n1 && !g1;
        n2 = n1;
        n1 = cur_nuc;
        g2 = g1;
        g1 = cur_g;
        y1 = cur_y;
    }
    (cur_v, cur_y, cur_fd, cur_d, cur_nuc_len, cur_g)
}

#[derive(Clone, Copy)]
#[repr(C, align(16))]
struct Slot {
    // 上位32ビットに pos、下位32ビットに (gen << 10) | rule_id を格納し、1回のu64比較で判定する
    key: u64,
    val: i32,
    _pad: u32,
}

impl Slot {
    const ZERO: Self = Self { key: 0, val: -1, _pad: 0 };
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum StartRule {
    LojbanText = 0,
    Lujvo = 1,
    Fuhivla = 2,
    Gismu = 3,
    Brivla = 4,
    Cmevla = 5,
    Cmavo = 6,
}

impl StartRule {
    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "lojban_text" => Some(Self::LojbanText),
            "lujvo" => Some(Self::Lujvo),
            "fuhivla" => Some(Self::Fuhivla),
            "gismu" => Some(Self::Gismu),
            "BRIVLA" | "brivla" => Some(Self::Brivla),
            "CMEVLA" | "cmevla" => Some(Self::Cmevla),
            "CMAVO" | "cmavo" => Some(Self::Cmavo),
            _ => None,
        }
    }
    pub fn from_id(id: i32) -> Option<Self> {
        match id {
            0 => Some(Self::LojbanText),
            1 => Some(Self::Lujvo),
            2 => Some(Self::Fuhivla),
            3 => Some(Self::Gismu),
            4 => Some(Self::Brivla),
            5 => Some(Self::Cmevla),
            6 => Some(Self::Cmavo),
            _ => None,
        }
    }
}

pub const AST_CAP: usize = 32_768;
/// Default maximum nested visits to recursive-cycle guard rules.
pub const DEFAULT_RECURSION_LIMIT: usize = 128;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParseLimit {
    InputTooLong,
    RecursionLimit,
}

#[repr(C)]
pub struct LojbanParser {
    // 頻繁にアクセスするスカラーフィールドを先頭64バイト内に集中配置（L1d局所性・命令長短縮）
    gen_base: u32,
    gen: u32,
    last_sa: i32,
    last_si: i32,
    last_su: i32,
    last_bahe: i32,
    last_pre: i32,
    last_zei: i32,
    last_bu: i32,
    last_guard: i32,
    last_zohu: i32,
    tok_gen: u32,
    tok_pos: i32,
    tok_end: i32,
    tok_selmao: u8,
    max_pos: i32,
    ast_mode: bool,
    ast_truncated: bool,
    limit_error: Option<ParseLimit>,
    ast_len: usize,
    recursion_depth: usize,
    recursion_limit: usize,
    cache: [Slot; 2048],
    ast_buf: [u32; AST_CAP],
}

impl LojbanParser {
    pub const CACHE_SLOTS: usize = 2048;
    const CACHE_MASK: usize = 2047;
    const GEN_MAX: u32 = 0x003F_FFFF;

    pub const fn new() -> Self {
        Self {
            gen_base: 0,
            gen: 0,
            last_sa: -1,
            last_si: -1,
            last_su: -1,
            last_bahe: -1,
            last_pre: -1,
            last_zei: -1,
            last_bu: -1,
            last_guard: -1,
            last_zohu: -1,
            tok_gen: 0,
            tok_pos: -1,
            tok_end: -1,
            tok_selmao: 0,
            max_pos: 0,
            ast_mode: false,
            ast_truncated: false,
            limit_error: None,
            ast_len: 0,
            recursion_depth: 0,
            recursion_limit: DEFAULT_RECURSION_LIMIT,
            cache: [Slot::ZERO; 2048],
            ast_buf: [0u32; AST_CAP],
        }
    }

    #[inline(always)]
    const fn memo_idx(pos: i32, rule_id: u32) -> usize {
        (((pos as u32).wrapping_mul(2654435761) ^ (rule_id.wrapping_mul(40503))) as usize) & Self::CACHE_MASK
    }

    #[inline(always)]
    fn memo_key(&self, pos: i32, rule_id: u32) -> u64 {
        ((pos as u32 as u64) << 32) | ((self.gen_base | rule_id) as u64)
    }

    #[inline(always)]
    fn memo_get(&self, idx: usize, key: u64) -> Option<i32> {
        // SAFETY: idx は CACHE_MASK (2047) でマスク済み
        let slot = unsafe { *self.cache.get_unchecked(idx) };
        if slot.key == key && (!self.ast_mode || slot.val < 0) {
            Some(slot.val)
        } else {
            None
        }
    }

    #[inline(always)]
    fn memo_get_pure(&self, idx: usize, key: u64) -> Option<i32> {
        // AST副作用を持たない規則はASTモードでも成功・失敗ともに再利用できる
        let slot = unsafe { *self.cache.get_unchecked(idx) };
        if slot.key == key { Some(slot.val) } else { None }
    }

    #[inline(always)]
    fn memo_set(&mut self, idx: usize, key: u64, val: i32) {
        unsafe { *self.cache.get_unchecked_mut(idx) = Slot { key, val, _pad: 0 }; }
    }

    /// 位置 pos の語が 121 selma'o のどれに属するかを一括判定し、直近1位置キャッシュに保持する。
    /// 戻り値: (selmao_id: 0=非該当 / 1..=121, end_pos)
    #[inline(always)]
    fn classify_selmao(&mut self, s: &[u8], pos: i32) -> (u8, i32) {
        if self.tok_gen == self.gen && self.tok_pos == pos {
            return (self.tok_selmao, self.tok_end);
        }
        self.classify_selmao_slow(s, pos)
    }

    #[inline(never)]
    fn classify_selmao_slow(&mut self, s: &[u8], pos: i32) -> (u8, i32) {
        let p = pos as usize;
        let len = s.len();
        if p >= len {
            self.tok_gen = self.gen;
            self.tok_pos = pos;
            self.tok_selmao = 0;
            self.tok_end = -1;
            return (0, -1);
        }
        let b0 = s[p];
        let mut node = TRIE_ROOT[b0 as usize] as usize;
        let mut res_sid: u8 = 0;
        let mut res_end: i32 = -1;

        if node != 0 {
            let mut cur = if (b0 | 32) == b'y' {
                self.r_y(s, pos)
            } else {
                pos + 1
            };
            if cur >= 0 {
                // 同一開始位置の候補を短い順に積み、最長候補から順に post_word + cmavo を検証する
                let mut cands = [(0u8, 0i32); 8];
                let mut ncand = 0usize;
                loop {
                    let tn = TRIE_NODES[node];
                    if tn.selmao != 0 {
                        cands[ncand] = (tn.selmao, cur);
                        ncand += 1;
                    }
                    if tn.has_child == 0 { break; }
                    let cp = cur as usize;
                    if cp >= len { break; }
                    let sym = TRIE_SYM[s[cp] as usize] as usize;
                    if sym >= 7 { break; }
                    let nxt = tn.next[sym] as usize;
                    if nxt == 0 { break; }
                    let next_cur = if sym < 5 {
                        cur + 1
                    } else if sym == 5 {
                        self.r_y(s, cur)
                    } else {
                        self.r_h(s, cur)
                    };
                    if next_cur < 0 { break; }
                    cur = next_cur;
                    node = nxt;
                }
                if ncand > 0 {
                    let saved_ast = self.ast_mode;
                    self.ast_mode = false;
                    // 最長候補から確認。全597語は長さ4以下の正規cmavo構造であるため、
                    // 直後が空白文字またはEOFなら post_word / !cmevla / !CVCy_lujvo / cmavo_form すべて即確定。
                    let mut cmavo_checked = false;
                    let mut is_cmavo = false;
                    let mut k = ncand;
                    while k > 0 {
                        k -= 1;
                        let (sid, end) = cands[k];
                        let eu = end as usize;
                        if eu == len || (CHAR_FLAGS[s[eu] as usize] & F_SPACE) != 0 {
                            res_sid = sid;
                            res_end = end;
                            break;
                        }
                        if self.r_post_word(s, end) >= 0 {
                            if !cmavo_checked {
                                is_cmavo = self.r_cmavo(s, pos) >= 0;
                                cmavo_checked = true;
                            }
                            if is_cmavo {
                                res_sid = sid;
                                res_end = end;
                                break;
                            }
                        }
                    }
                    self.ast_mode = saved_ast;
                }
            }
        }

        // GOhA の例外5語: &gismu (broda / brode / brodi / brodo / brodu) &post_word
        if res_sid == 0 && (b0 | 32) == b'b' && p + 4 < len
            && (s[p + 1] | 32) == b'r'
            && (s[p + 2] | 32) == b'o'
            && (s[p + 3] | 32) == b'd'
            && (CHAR_FLAGS[s[p + 4] as usize] & F_VOWEL) != 0
        {
            let end = pos + 5;
            let saved_ast = self.ast_mode;
            self.ast_mode = false;
            let ok = self.r_gismu(s, pos) >= 0 && self.r_post_word(s, end) >= 0;
            self.ast_mode = saved_ast;
            if ok {
                res_sid = SELMAO_GOhA;
                res_end = end;
            }
        }

        self.tok_gen = self.gen;
        self.tok_pos = pos;
        self.tok_selmao = res_sid;
        self.tok_end = res_end;
        (res_sid, res_end)
    }

    #[inline(always)]
    fn finish_selmao_clause(&mut self, s: &[u8], pos: i32, end: i32, ast_id: u32) -> i32 {
        if !self.ast_mode {
            return self.r_post_clause(s, end);
        }
        let mark = self.ast_checkpoint();
        self.ast_push_leaf(ast_id, pos, end);
        let res = self.r_post_clause(s, end);
        if res < 0 { self.ast_restore(mark); }
        res
    }


    pub const fn memo_bytes(&self) -> usize {
        2048 * core::mem::size_of::<Slot>()
    }

    /// A resource failure is not a grammatical rejection. Inspect after parsing.
    pub const fn limit_error(&self) -> Option<ParseLimit> { self.limit_error }

    /// Adjust only for a caller with a suitable thread stack. Zero means 1.
    pub fn set_recursion_limit(&mut self, limit: usize) {
        self.recursion_limit = limit.max(1);
    }

    #[inline]
    fn enter_recursive_rule(&mut self) -> bool {
        if self.limit_error.is_some() { return false; }
        if self.recursion_depth >= self.recursion_limit {
            self.limit_error = Some(ParseLimit::RecursionLimit);
            return false;
        }
        self.recursion_depth += 1;
        true
    }

    /// Furthest successful rule endpoint, including speculative lookahead.
    /// Not necessarily the exact location of a syntax error.
    #[inline]
    pub const fn max_pos(&self) -> i32 { self.max_pos }

    /// Complete event sequence for the last successful AST parse (possibly empty).
    /// Returns an empty slice after a failed parse or AST capacity overflow.
    #[inline]
    pub fn ast_slice(&self) -> &[u32] { &self.ast_buf[..self.ast_len] }

    /// True if the successful parse exceeded the fixed AST capacity.
    /// In that case ast_slice() is empty, rather than exposing an invalid tree.
    pub const fn ast_truncated(&self) -> bool { self.ast_truncated }

    #[inline(always)]
    fn ast_checkpoint(&self) -> (usize, bool) { (self.ast_len, self.ast_truncated) }

    #[inline(always)]
    fn ast_restore(&mut self, mark: (usize, bool)) {
        self.ast_len = mark.0;
        self.ast_truncated = mark.1;
    }

    #[inline(always)]
    fn ast_push_enter(&mut self, rule_id: u32, pos: i32) {
        if self.ast_truncated { return; }
        if self.ast_len + 2 <= AST_CAP {
            self.ast_buf[self.ast_len] = rule_id << 1;
            self.ast_buf[self.ast_len + 1] = pos as u32;
            self.ast_len += 2;
        } else { self.ast_truncated = true; }
    }

    #[inline(always)]
    fn ast_push_exit(&mut self, rule_id: u32, end_pos: i32) {
        if self.ast_truncated { return; }
        if self.ast_len + 2 <= AST_CAP {
            self.ast_buf[self.ast_len] = (rule_id << 1) | 1;
            self.ast_buf[self.ast_len + 1] = end_pos as u32;
            self.ast_len += 2;
        } else { self.ast_truncated = true; }
    }

    #[inline(always)]
    fn ast_push_leaf(&mut self, rule_id: u32, pos: i32, end_pos: i32) {
        if self.ast_truncated { return; }
        if self.ast_len + 4 <= AST_CAP {
            self.ast_buf[self.ast_len] = rule_id << 1;
            self.ast_buf[self.ast_len + 1] = pos as u32;
            self.ast_buf[self.ast_len + 2] = (rule_id << 1) | 1;
            self.ast_buf[self.ast_len + 3] = end_pos as u32;
            self.ast_len += 4;
        } else { self.ast_truncated = true; }
    }

    #[inline]
    fn zoi_delimiters_equal(a: &[u8], b: &[u8]) -> bool {
        fn normalize(b: u8) -> u8 {
            match b.to_ascii_lowercase() { b'h' => b'\'', c => c }
        }
        a.iter().copied().filter(|&b| b != b',').map(normalize)
            .eq(b.iter().copied().filter(|&b| b != b',').map(normalize))
    }

    fn begin_generation(&mut self) {
        self.gen = self.gen.wrapping_add(1);
        if self.gen > Self::GEN_MAX || self.gen == 0 {
            for slot in self.cache.iter_mut() { slot.key = 0; }
            self.gen = 1;
        }
        self.gen_base = self.gen << 10;
    }

    // Exact lexical probes of the generated SA/SI/SU rules. Their call graphs
    // contain only morphology, not erasure rules. If a probe exceeds its
    // resource budget, keep that candidate conservatively rather than pruning.
    // Probe memo results and diagnostics are isolated from the real parse.
    fn scan_erasures(&mut self, s: &[u8]) {
        self.ast_mode = false;
        let len = s.len();
        if len >= 2 {
            let mut i = len - 2;
            loop {
                let b0 = s[i] | 32;
                if b0 == b's' || b0 == b'b' || b0 == b'z' {
                    let b1 = s[i + 1] | 32;
                    let pos = i as i32;
                    if b0 == b's' {
                        // sa / si / su の直後は post_word 必須（母音・h なら絶対不成立）
                        let after_ok = i + 2 >= len || (CHAR_FLAGS[s[i + 2] as usize] & (F_VOWEL | F_H)) == 0;
                        if after_ok {
                            if b1 == b'a' && self.last_sa < 0 {
                                if self.r_SA(s, pos) >= 0 || self.limit_error.is_some() { self.last_sa = pos; }
                                if self.limit_error.take().is_some() { self.begin_generation(); }
                            } else if b1 == b'i' && self.last_si < 0 {
                                if self.r_SI(s, pos) >= 0 || self.limit_error.is_some() { self.last_si = pos; }
                                if self.limit_error.take().is_some() { self.begin_generation(); }
                            } else if b1 == b'u' && self.last_su < 0 {
                                if self.r_SU(s, pos) >= 0 || self.limit_error.is_some() { self.last_su = pos; }
                                if self.limit_error.take().is_some() { self.begin_generation(); }
                            }
                        }
                    } else if b0 == b'b' {
                        if b1 == b'u' && self.last_bu < 0 {
                            if i + 2 >= len || (CHAR_FLAGS[s[i + 2] as usize] & (F_VOWEL | F_H)) == 0 {
                                if self.r_BU(s, pos) >= 0 || self.limit_error.is_some() { self.last_bu = pos; }
                                if self.limit_error.take().is_some() { self.begin_generation(); }
                            }
                        } else if b1 == b'a' && self.last_bahe < 0 && i + 3 < len {
                            let p2 = if s[i + 2] == b',' { i + 3 } else { i + 2 };
                            if p2 + 1 < len && (CHAR_FLAGS[s[p2] as usize] & F_H) != 0 && (s[p2 + 1] | 32) == b'e' {
                                if self.r_BAhE(s, pos) >= 0 || self.limit_error.is_some() { self.last_bahe = pos; }
                                if self.limit_error.take().is_some() { self.begin_generation(); }
                            }
                        }
                    } else {
                        if b1 == b'e' && self.last_zei < 0 && i + 2 < len && (s[i + 2] | 32) == b'i' {
                            if self.r_ZEI(s, pos) >= 0 || self.limit_error.is_some() { self.last_zei = pos; }
                            if self.limit_error.take().is_some() { self.begin_generation(); }
                        } else if b1 == b'a' && self.last_bahe < 0 && i + 3 < len {
                            let p2 = if s[i + 2] == b',' { i + 3 } else { i + 2 };
                            if p2 + 1 < len && (CHAR_FLAGS[s[p2] as usize] & F_H) != 0 && (s[p2 + 1] | 32) == b'e' {
                                if self.r_BAhE(s, pos) >= 0 || self.limit_error.is_some() { self.last_bahe = pos; }
                                if self.limit_error.take().is_some() { self.begin_generation(); }
                            }
                        } else if b1 == b'o' && self.last_zohu < 0 && i + 3 < len {
                            let p2 = if s[i + 2] == b',' { i + 3 } else { i + 2 };
                            if p2 + 1 < len && (CHAR_FLAGS[s[p2] as usize] & F_H) != 0 && (s[p2 + 1] | 32) == b'u' {
                                if self.r_ZOhU(s, pos) >= 0 || self.limit_error.is_some() { self.last_zohu = pos; }
                                if self.limit_error.take().is_some() { self.begin_generation(); }
                            }
                        }
                    }
                    if self.last_sa >= 0 && self.last_si >= 0 && self.last_su >= 0
                        && self.last_bahe >= 0 && self.last_zei >= 0 && self.last_bu >= 0 && self.last_zohu >= 0 {
                        break;
                    }
                }
                if i == 0 { break; }
                i -= 1;
            }
        }
        let mut lp = self.last_sa;
        if self.last_si > lp { lp = self.last_si; }
        if self.last_bahe > lp { lp = self.last_bahe; }
        self.last_pre = lp;
        let mut lg = lp;
        if self.last_bu > lg { lg = self.last_bu; }
        if self.last_zei > lg { lg = self.last_zei; }
        self.last_guard = lg;
        self.begin_generation();
        self.max_pos = 0;
    }

    fn parse_internal(&mut self, s: &[u8], rule: StartRule, record_ast: bool) -> i32 {
        self.begin_generation();
        self.max_pos = 0;
        self.ast_mode = false;
        self.ast_len = 0;
        self.ast_truncated = false;
        self.last_sa = -1; self.last_si = -1; self.last_su = -1; self.last_bahe = -1; self.last_pre = -1; self.last_zei = -1; self.last_bu = -1; self.last_guard = -1; self.last_zohu = -1;
        self.recursion_depth = 0;
        self.limit_error = None;
        if s.len() > i32::MAX as usize {
            self.limit_error = Some(ParseLimit::InputTooLong);
            return -1;
        }
        if matches!(rule, StartRule::LojbanText) { self.scan_erasures(s); }
        self.ast_mode = record_ast;
        let res = match rule {
            StartRule::LojbanText => self.r_lojban_text(s, 0),
            StartRule::Lujvo => self.r_lujvo(s, 0),
            StartRule::Fuhivla => self.r_fuhivla(s, 0),
            StartRule::Gismu => self.r_gismu(s, 0),
            StartRule::Brivla => self.r_BRIVLA(s, 0),
            StartRule::Cmevla => self.r_CMEVLA(s, 0),
            StartRule::Cmavo => self.r_CMAVO(s, 0),
        };
        self.ast_mode = false;
        if res < 0 || self.limit_error.is_some() {
            self.ast_len = 0;
            self.ast_truncated = false;
            return -1;
        }
        if self.ast_truncated { self.ast_len = 0; }
        res
    }

    #[inline]
    pub fn parse_bytes(&mut self, s: &[u8], rule: StartRule) -> i32 {
        self.parse_internal(s, rule, false)
    }

    #[inline]
    pub fn parse_bytes_ast(&mut self, s: &[u8], rule: StartRule) -> i32 {
        self.parse_internal(s, rule, true)
    }

    #[inline]
    pub fn parse(&mut self, input: &str, rule: StartRule) -> i32 {
        self.parse_internal(input.as_bytes(), rule, false)
    }

    #[inline]
    pub fn accepts(&mut self, input: &str) -> bool {
        let end = self.parse_internal(input.as_bytes(), StartRule::LojbanText, false);
        end >= 0 && end as usize == input.len()
    }

    fn r_lojban_text(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 193);
        let memo_key = self.memo_key(pos, 193);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q1: i32 = pos;
        let sv2 = self.ast_checkpoint();
        let t3 = self.r_text(s, q1);
        q1 = t3;
        if q1 >= 0 {
            let t4 = self.r_EOF(s, q1);
            q1 = t4;
        }
        if q1 < 0 { self.ast_restore(sv2); }
        let res = q1;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    fn r_text(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 284);
        let memo_key = self.memo_key(pos, 284);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let ast_mark = self.ast_checkpoint();
        if self.ast_mode { self.ast_push_enter(180, pos); }
        let mut q5: i32 = pos;
        let sv6 = self.ast_checkpoint();
        let t7 = self.r_intro_null(s, q5);
        q5 = t7;
        if q5 >= 0 {
            let mut r9: i32 = q5;
            let sa13 = self.ast_checkpoint();
            let mut k10: i32 = 0;
            loop {
                let sv12 = self.ast_checkpoint();
                let n11 = self.r_NAI_clause(s, r9);
                if n11 < 0 || n11 == r9 { self.ast_restore(sv12); break; }
                r9 = n11; k10 += 1;
            }
            let t8 = r9;
            q5 = t8;
        }
        if q5 >= 0 {
            let t14 = self.r_text_part_2(s, q5);
            q5 = t14;
        }
        if q5 >= 0 {
            let mut r16: i32 = q5;
            let sv19 = self.ast_checkpoint();
            let mut q20: i32 = r16;
            let sv21 = self.ast_checkpoint();
            let sv24 = self.ast_checkpoint();
            let sm25 = self.ast_mode;
            self.ast_mode = false;
            let l23 = self.r_text_1(s, q20);
            self.ast_mode = sm25;
            self.ast_restore(sv24);
            let t22 = if l23 < 0 { q20 } else { -1 };
            q20 = t22;
            if q20 >= 0 {
                let t26 = self.r_joik_jek(s, q20);
                q20 = t26;
            }
            if q20 < 0 { self.ast_restore(sv21); }
            let n18 = q20;
            if n18 < 0 { self.ast_restore(sv19); }
            let t15 = if n18 >= 0 { n18 } else { r16 };
            q5 = t15;
        }
        if q5 >= 0 {
            let mut r28: i32 = q5;
            let sv31 = self.ast_checkpoint();
            let n30 = self.r_text_1(s, r28);
            if n30 < 0 { self.ast_restore(sv31); }
            let t27 = if n30 >= 0 { n30 } else { r28 };
            q5 = t27;
        }
        if q5 >= 0 {
            let mut r33: i32 = q5;
            let sv36 = self.ast_checkpoint();
            let n35 = self.r_si_clause(s, r33);
            if n35 < 0 { self.ast_restore(sv36); }
            let t32 = if n35 >= 0 { n35 } else { r33 };
            q5 = t32;
        }
        if q5 >= 0 {
            let t37 = self.r_faho_clause(s, q5);
            q5 = t37;
        }
        if q5 < 0 { self.ast_restore(sv6); }
        let res = q5;
        if self.ast_mode {
            if res >= 0 { self.ast_push_exit(180, res); } else { self.ast_restore(ast_mark); }
        }
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    fn r_intro_null(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 184);
        let memo_key = self.memo_key(pos, 184);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q38: i32 = pos;
        let sv39 = self.ast_checkpoint();
        let mut r41: i32 = q38;
        let sv44 = self.ast_checkpoint();
        let n43 = self.r_initial_spaces(s, r41);
        if n43 < 0 { self.ast_restore(sv44); }
        let t40 = if n43 >= 0 { n43 } else { r41 };
        q38 = t40;
        if q38 >= 0 {
            let mut r46: i32 = q38;
            let sa50 = self.ast_checkpoint();
            let mut k47: i32 = 0;
            loop {
                let sv49 = self.ast_checkpoint();
                let n48 = self.r_su_clause(s, r46);
                if n48 < 0 || n48 == r46 { self.ast_restore(sv49); break; }
                r46 = n48; k47 += 1;
            }
            let t45 = r46;
            q38 = t45;
        }
        if q38 < 0 { self.ast_restore(sv39); }
        let res = q38;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    fn r_text_part_2(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 286);
        let memo_key = self.memo_key(pos, 286);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q51: i32 = pos;
        let sv52 = self.ast_checkpoint();
        let mut t53: i32 = -1;
        let sv55 = self.ast_checkpoint();
        let mut r56: i32 = q51;
        let sa60 = self.ast_checkpoint();
        let mut k57: i32 = 0;
        loop {
            let sv59 = self.ast_checkpoint();
            let n58 = self.r_CMENE_clause(s, r56);
            if n58 < 0 || n58 == r56 { self.ast_restore(sv59); break; }
            r56 = n58; k57 += 1;
        }
        if k57 < 1 { self.ast_restore(sa60); }
        let a54 = if k57 >= 1 { r56 } else { -1 };
        if a54 < 0 { self.ast_restore(sv55); }
        t53 = a54;
        if t53 < 0 {
            let sv62 = self.ast_checkpoint();
            let mut r63: i32 = q51;
            let sv66 = self.ast_checkpoint();
            let n65 = self.r_indicators(s, r63);
            if n65 < 0 { self.ast_restore(sv66); }
            let a61 = if n65 >= 0 { n65 } else { r63 };
            if a61 < 0 { self.ast_restore(sv62); }
            t53 = a61;
        }
        q51 = t53;
        if q51 >= 0 {
            let mut r68: i32 = q51;
            let sa72 = self.ast_checkpoint();
            let mut k69: i32 = 0;
            loop {
                let sv71 = self.ast_checkpoint();
                let n70 = self.r_free(s, r68);
                if n70 < 0 || n70 == r68 { self.ast_restore(sv71); break; }
                r68 = n70; k69 += 1;
            }
            let t67 = r68;
            q51 = t67;
        }
        if q51 < 0 { self.ast_restore(sv52); }
        let res = q51;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline]
    fn r_text_1(&mut self, s: &[u8], pos: i32) -> i32 {
        if !self.enter_recursive_rule() { return -1; }
        let res = self.r_text_1_impl(s, pos);
        self.recursion_depth -= 1;
        res
    }
    fn r_text_1_impl(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 285);
        let memo_key = self.memo_key(pos, 285);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut res: i32 = -1;
        let sv74 = self.ast_checkpoint();
        let mut q75: i32 = pos;
        let sv76 = self.ast_checkpoint();
        let t77 = self.r_I_clause(s, q75);
        q75 = t77;
        if q75 >= 0 {
            let mut r79: i32 = q75;
            let sv82 = self.ast_checkpoint();
            let mut n81: i32 = -1;
            let sv84 = self.ast_checkpoint();
            let a83 = self.r_jek(s, r79);
            if a83 < 0 { self.ast_restore(sv84); }
            n81 = a83;
            if n81 < 0 {
                let sv86 = self.ast_checkpoint();
                let a85 = self.r_joik(s, r79);
                if a85 < 0 { self.ast_restore(sv86); }
                n81 = a85;
            }
            if n81 < 0 { self.ast_restore(sv82); }
            let t78 = if n81 >= 0 { n81 } else { r79 };
            q75 = t78;
        }
        if q75 >= 0 {
            let mut r88: i32 = q75;
            let sv91 = self.ast_checkpoint();
            let mut q92: i32 = r88;
            let sv93 = self.ast_checkpoint();
            let mut r95: i32 = q92;
            let sv98 = self.ast_checkpoint();
            let n97 = self.r_stag(s, r95);
            if n97 < 0 { self.ast_restore(sv98); }
            let t94 = if n97 >= 0 { n97 } else { r95 };
            q92 = t94;
            if q92 >= 0 {
                let t99 = self.r_BO_clause(s, q92);
                q92 = t99;
            }
            if q92 < 0 { self.ast_restore(sv93); }
            let n90 = q92;
            if n90 < 0 { self.ast_restore(sv91); }
            let t87 = if n90 >= 0 { n90 } else { r88 };
            q75 = t87;
        }
        if q75 >= 0 {
            let mut r101: i32 = q75;
            let sa105 = self.ast_checkpoint();
            let mut k102: i32 = 0;
            loop {
                let sv104 = self.ast_checkpoint();
                let n103 = self.r_free(s, r101);
                if n103 < 0 || n103 == r101 { self.ast_restore(sv104); break; }
                r101 = n103; k102 += 1;
            }
            let t100 = r101;
            q75 = t100;
        }
        if q75 >= 0 {
            let mut r107: i32 = q75;
            let sv110 = self.ast_checkpoint();
            let n109 = self.r_text_1(s, r107);
            if n109 < 0 { self.ast_restore(sv110); }
            let t106 = if n109 >= 0 { n109 } else { r107 };
            q75 = t106;
        }
        if q75 < 0 { self.ast_restore(sv76); }
        let a73 = q75;
        if a73 < 0 { self.ast_restore(sv74); }
        res = a73;
        if res < 0 {
            let sv112 = self.ast_checkpoint();
            let mut q113: i32 = pos;
            let sv114 = self.ast_checkpoint();
            let mut r116: i32 = q113;
            let sa120 = self.ast_checkpoint();
            let mut k117: i32 = 0;
            loop {
                let sv119 = self.ast_checkpoint();
                let n118 = self.r_NIhO_clause(s, r116);
                if n118 < 0 || n118 == r116 { self.ast_restore(sv119); break; }
                r116 = n118; k117 += 1;
            }
            if k117 < 1 { self.ast_restore(sa120); }
            let t115 = if k117 >= 1 { r116 } else { -1 };
            q113 = t115;
            if q113 >= 0 {
                let mut r122: i32 = q113;
                let sa126 = self.ast_checkpoint();
                let mut k123: i32 = 0;
                loop {
                    let sv125 = self.ast_checkpoint();
                    let n124 = self.r_free(s, r122);
                    if n124 < 0 || n124 == r122 { self.ast_restore(sv125); break; }
                    r122 = n124; k123 += 1;
                }
                let t121 = r122;
                q113 = t121;
            }
            if q113 >= 0 {
                let mut r128: i32 = q113;
                let sa132 = self.ast_checkpoint();
                let mut k129: i32 = 0;
                loop {
                    let sv131 = self.ast_checkpoint();
                    let n130 = self.r_su_clause(s, r128);
                    if n130 < 0 || n130 == r128 { self.ast_restore(sv131); break; }
                    r128 = n130; k129 += 1;
                }
                let t127 = r128;
                q113 = t127;
            }
            if q113 >= 0 {
                let t133 = self.r_paragraphs(s, q113);
                q113 = t133;
            }
            if q113 < 0 { self.ast_restore(sv114); }
            let a111 = q113;
            if a111 < 0 { self.ast_restore(sv112); }
            res = a111;
        }
        if res < 0 {
            let sv135 = self.ast_checkpoint();
            let a134 = self.r_paragraphs(s, pos);
            if a134 < 0 { self.ast_restore(sv135); }
            res = a134;
        }
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline]
    fn r_paragraphs(&mut self, s: &[u8], pos: i32) -> i32 {
        if !self.enter_recursive_rule() { return -1; }
        let res = self.r_paragraphs_impl(s, pos);
        self.recursion_depth -= 1;
        res
    }
    // paragraphs <- paragraph (NIhO_clause+ free* su_clause* paragraphs)?
    // Flatten only the direct tail recursion. Embedded texts still use the
    // normal cycle guard; AST events retain the original nested rule shape.
    fn r_paragraphs_impl(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 212);
        let memo_key = self.memo_key(pos, 212);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let initial = self.ast_checkpoint();
        if self.ast_mode { self.ast_push_enter(154, pos); }
        let mut end = self.r_paragraph(s, pos);
        if end < 0 {
            self.ast_restore(initial);
        } else {
            let mut open_count = 1usize;
            loop {
                let mark = self.ast_checkpoint();
                let mut next = self.r_NIhO_clause(s, end);
                if next <= end { self.ast_restore(mark); break; }
                loop {
                    let checkpoint = self.ast_checkpoint();
                    let n = self.r_NIhO_clause(s, next);
                    if n <= next { self.ast_restore(checkpoint); break; }
                    next = n;
                }
                loop {
                    let checkpoint = self.ast_checkpoint();
                    let n = self.r_free(s, next);
                    if n <= next { self.ast_restore(checkpoint); break; }
                    next = n;
                }
                loop {
                    let checkpoint = self.ast_checkpoint();
                    let n = self.r_su_clause(s, next);
                    if n <= next { self.ast_restore(checkpoint); break; }
                    next = n;
                }
                if self.ast_mode { self.ast_push_enter(154, next); }
                let n = self.r_paragraph(s, next);
                if n < next { self.ast_restore(mark); break; }
                end = n;
                open_count += 1;
            }
            if self.ast_mode && !self.ast_truncated {
                for _ in 0..open_count { self.ast_push_exit(154, end); }
            }
        }
        if end > self.max_pos { self.max_pos = end; }
        self.memo_set(memo_idx, memo_key, end);
        end
    }
    fn r_paragraph(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 211);
        let memo_key = self.memo_key(pos, 211);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let ast_mark = self.ast_checkpoint();
        if self.ast_mode { self.ast_push_enter(153, pos); }
        let mut q165: i32 = pos;
        let sv166 = self.ast_checkpoint();
        let mut t167: i32 = -1;
        let sv169 = self.ast_checkpoint();
        let a168 = self.r_statement(s, q165);
        if a168 < 0 { self.ast_restore(sv169); }
        t167 = a168;
        if t167 < 0 {
            let sv171 = self.ast_checkpoint();
            let a170 = self.r_fragment(s, q165);
            if a170 < 0 { self.ast_restore(sv171); }
            t167 = a170;
        }
        q165 = t167;
        if q165 >= 0 {
            let mut r173: i32 = q165;
            let sa177 = self.ast_checkpoint();
            let mut k174: i32 = 0;
            loop {
                let sv176 = self.ast_checkpoint();
                let mut q178: i32 = r173;
                let sv179 = self.ast_checkpoint();
                let t180 = self.r_I_clause(s, q178);
                q178 = t180;
                if q178 >= 0 {
                    let sv183 = self.ast_checkpoint();
                    let sm184 = self.ast_mode;
                    self.ast_mode = false;
                    let l182 = self.r_jek(s, q178);
                    self.ast_mode = sm184;
                    self.ast_restore(sv183);
                    let t181 = if l182 < 0 { q178 } else { -1 };
                    q178 = t181;
                }
                if q178 >= 0 {
                    let sv187 = self.ast_checkpoint();
                    let sm188 = self.ast_mode;
                    self.ast_mode = false;
                    let l186 = self.r_joik(s, q178);
                    self.ast_mode = sm188;
                    self.ast_restore(sv187);
                    let t185 = if l186 < 0 { q178 } else { -1 };
                    q178 = t185;
                }
                if q178 >= 0 {
                    let sv191 = self.ast_checkpoint();
                    let sm192 = self.ast_mode;
                    self.ast_mode = false;
                    let l190 = self.r_joik_jek(s, q178);
                    self.ast_mode = sm192;
                    self.ast_restore(sv191);
                    let t189 = if l190 < 0 { q178 } else { -1 };
                    q178 = t189;
                }
                if q178 >= 0 {
                    let mut r194: i32 = q178;
                    let sa198 = self.ast_checkpoint();
                    let mut k195: i32 = 0;
                    loop {
                        let sv197 = self.ast_checkpoint();
                        let n196 = self.r_free(s, r194);
                        if n196 < 0 || n196 == r194 { self.ast_restore(sv197); break; }
                        r194 = n196; k195 += 1;
                    }
                    let t193 = r194;
                    q178 = t193;
                }
                if q178 >= 0 {
                    let mut r200: i32 = q178;
                    let sv203 = self.ast_checkpoint();
                    let mut n202: i32 = -1;
                    let sv205 = self.ast_checkpoint();
                    let a204 = self.r_statement(s, r200);
                    if a204 < 0 { self.ast_restore(sv205); }
                    n202 = a204;
                    if n202 < 0 {
                        let sv207 = self.ast_checkpoint();
                        let a206 = self.r_fragment(s, r200);
                        if a206 < 0 { self.ast_restore(sv207); }
                        n202 = a206;
                    }
                    if n202 < 0 { self.ast_restore(sv203); }
                    let t199 = if n202 >= 0 { n202 } else { r200 };
                    q178 = t199;
                }
                if q178 < 0 { self.ast_restore(sv179); }
                let n175 = q178;
                if n175 < 0 || n175 == r173 { self.ast_restore(sv176); break; }
                r173 = n175; k174 += 1;
            }
            let t172 = r173;
            q165 = t172;
        }
        if q165 < 0 { self.ast_restore(sv166); }
        let res = q165;
        if self.ast_mode {
            if res >= 0 { self.ast_push_exit(153, res); } else { self.ast_restore(ast_mark); }
        }
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline]
    fn r_statement(&mut self, s: &[u8], pos: i32) -> i32 {
        if !self.enter_recursive_rule() { return -1; }
        let res = self.r_statement_impl(s, pos);
        self.recursion_depth -= 1;
        res
    }
    fn r_statement_impl(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 245);
        let memo_key = self.memo_key(pos, 245);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let ast_mark = self.ast_checkpoint();
        if self.ast_mode { self.ast_push_enter(166, pos); }
        let mut res: i32 = -1;
        let sv209 = self.ast_checkpoint();
        let a208 = self.r_statement_1(s, pos);
        if a208 < 0 { self.ast_restore(sv209); }
        res = a208;
        if res < 0 {
            let sv211 = self.ast_checkpoint();
            let mut q212: i32 = pos;
            let sv213 = self.ast_checkpoint();
            let t214 = self.r_prenex(s, q212);
            q212 = t214;
            if q212 >= 0 {
                let t215 = self.r_statement(s, q212);
                q212 = t215;
            }
            if q212 < 0 { self.ast_restore(sv213); }
            let a210 = q212;
            if a210 < 0 { self.ast_restore(sv211); }
            res = a210;
        }
        if self.ast_mode {
            if res >= 0 { self.ast_push_exit(166, res); } else { self.ast_restore(ast_mark); }
        }
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline]
    fn r_statement_1(&mut self, s: &[u8], pos: i32) -> i32 {
        let mut q216: i32 = pos;
        let sv217 = self.ast_checkpoint();
        let t218 = self.r_statement_2(s, q216);
        q216 = t218;
        if q216 >= 0 {
            let mut r220: i32 = q216;
            let sa224 = self.ast_checkpoint();
            let mut k221: i32 = 0;
            loop {
                let sv223 = self.ast_checkpoint();
                let mut q225: i32 = r220;
                let sv226 = self.ast_checkpoint();
                let t227 = self.r_I_clause(s, q225);
                q225 = t227;
                if q225 >= 0 {
                    let t228 = self.r_joik_jek(s, q225);
                    q225 = t228;
                }
                if q225 >= 0 {
                    let mut r230: i32 = q225;
                    let sv233 = self.ast_checkpoint();
                    let n232 = self.r_statement_2(s, r230);
                    if n232 < 0 { self.ast_restore(sv233); }
                    let t229 = if n232 >= 0 { n232 } else { r230 };
                    q225 = t229;
                }
                if q225 < 0 { self.ast_restore(sv226); }
                let n222 = q225;
                if n222 < 0 || n222 == r220 { self.ast_restore(sv223); break; }
                r220 = n222; k221 += 1;
            }
            let t219 = r220;
            q216 = t219;
        }
        if q216 < 0 { self.ast_restore(sv217); }
        let res = q216;
        if res > self.max_pos { self.max_pos = res; }
        res
    }
    #[inline]
    fn r_statement_2(&mut self, s: &[u8], pos: i32) -> i32 {
        if !self.enter_recursive_rule() { return -1; }
        let res = self.r_statement_2_impl(s, pos);
        self.recursion_depth -= 1;
        res
    }
    #[inline]
    fn r_statement_2_impl(&mut self, s: &[u8], pos: i32) -> i32 {
        let mut q234: i32 = pos;
        let sv235 = self.ast_checkpoint();
        let t236 = self.r_statement_3(s, q234);
        q234 = t236;
        if q234 >= 0 {
            let mut r238: i32 = q234;
            let sv241 = self.ast_checkpoint();
            let mut q242: i32 = r238;
            let sv243 = self.ast_checkpoint();
            let t244 = self.r_I_clause(s, q242);
            q242 = t244;
            if q242 >= 0 {
                let mut r246: i32 = q242;
                let sv249 = self.ast_checkpoint();
                let mut n248: i32 = -1;
                let sv251 = self.ast_checkpoint();
                let a250 = self.r_jek(s, r246);
                if a250 < 0 { self.ast_restore(sv251); }
                n248 = a250;
                if n248 < 0 {
                    let sv253 = self.ast_checkpoint();
                    let a252 = self.r_joik(s, r246);
                    if a252 < 0 { self.ast_restore(sv253); }
                    n248 = a252;
                }
                if n248 < 0 { self.ast_restore(sv249); }
                let t245 = if n248 >= 0 { n248 } else { r246 };
                q242 = t245;
            }
            if q242 >= 0 {
                let mut r255: i32 = q242;
                let sv258 = self.ast_checkpoint();
                let n257 = self.r_stag(s, r255);
                if n257 < 0 { self.ast_restore(sv258); }
                let t254 = if n257 >= 0 { n257 } else { r255 };
                q242 = t254;
            }
            if q242 >= 0 {
                let t259 = self.r_BO_clause(s, q242);
                q242 = t259;
            }
            if q242 >= 0 {
                let mut r261: i32 = q242;
                let sa265 = self.ast_checkpoint();
                let mut k262: i32 = 0;
                loop {
                    let sv264 = self.ast_checkpoint();
                    let n263 = self.r_free(s, r261);
                    if n263 < 0 || n263 == r261 { self.ast_restore(sv264); break; }
                    r261 = n263; k262 += 1;
                }
                let t260 = r261;
                q242 = t260;
            }
            if q242 >= 0 {
                let t266 = self.r_statement_2(s, q242);
                q242 = t266;
            }
            if q242 < 0 { self.ast_restore(sv243); }
            let n240 = q242;
            if n240 < 0 { self.ast_restore(sv241); }
            let t237 = if n240 >= 0 { n240 } else { r238 };
            q234 = t237;
        }
        if q234 < 0 { self.ast_restore(sv235); }
        let res = q234;
        if res > self.max_pos { self.max_pos = res; }
        res
    }
    #[inline]
    fn r_statement_3(&mut self, s: &[u8], pos: i32) -> i32 {
        let mut res: i32 = -1;
        let sv268 = self.ast_checkpoint();
        let a267 = self.r_sentence(s, pos);
        if a267 < 0 { self.ast_restore(sv268); }
        res = a267;
        if res < 0 {
            let sv270 = self.ast_checkpoint();
            let mut q271: i32 = pos;
            let sv272 = self.ast_checkpoint();
            let mut r274: i32 = q271;
            let sv277 = self.ast_checkpoint();
            let n276 = self.r_tag(s, r274);
            if n276 < 0 { self.ast_restore(sv277); }
            let t273 = if n276 >= 0 { n276 } else { r274 };
            q271 = t273;
            if q271 >= 0 {
                let t278 = self.r_TUhE_clause(s, q271);
                q271 = t278;
            }
            if q271 >= 0 {
                let mut r280: i32 = q271;
                let sa284 = self.ast_checkpoint();
                let mut k281: i32 = 0;
                loop {
                    let sv283 = self.ast_checkpoint();
                    let n282 = self.r_free(s, r280);
                    if n282 < 0 || n282 == r280 { self.ast_restore(sv283); break; }
                    r280 = n282; k281 += 1;
                }
                let t279 = r280;
                q271 = t279;
            }
            if q271 >= 0 {
                let t285 = self.r_text_1(s, q271);
                q271 = t285;
            }
            if q271 >= 0 {
                let mut r287: i32 = q271;
                let sv290 = self.ast_checkpoint();
                let n289 = self.r_TUhU_elidable(s, r287);
                if n289 < 0 { self.ast_restore(sv290); }
                let t286 = if n289 >= 0 { n289 } else { r287 };
                q271 = t286;
            }
            if q271 >= 0 {
                let mut r292: i32 = q271;
                let sa296 = self.ast_checkpoint();
                let mut k293: i32 = 0;
                loop {
                    let sv295 = self.ast_checkpoint();
                    let n294 = self.r_free(s, r292);
                    if n294 < 0 || n294 == r292 { self.ast_restore(sv295); break; }
                    r292 = n294; k293 += 1;
                }
                let t291 = r292;
                q271 = t291;
            }
            if q271 < 0 { self.ast_restore(sv272); }
            let a269 = q271;
            if a269 < 0 { self.ast_restore(sv270); }
            res = a269;
        }
        if res > self.max_pos { self.max_pos = res; }
        res
    }
    #[inline(always)]
    fn r_fragment(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_guard {
            let sid = self.classify_selmao(s, pos).0;
            if !mask128_has(0x978C20CC2B105136u64, 0x01B45A0608948B01u64, sid) { return -1; }
        }
        self.r_fragment_fslow(s, pos)
    }
    #[inline(never)]
    fn r_fragment_fslow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 162);
        let memo_key = self.memo_key(pos, 162);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let ast_mark = self.ast_checkpoint();
        if self.ast_mode { self.ast_push_enter(130, pos); }
        let mut res: i32 = -1;
        let sv298 = self.ast_checkpoint();
        let mut q299: i32 = pos;
        let sv300 = self.ast_checkpoint();
        let t301 = self.r_ek(s, q299);
        q299 = t301;
        if q299 >= 0 {
            let mut r303: i32 = q299;
            let sa307 = self.ast_checkpoint();
            let mut k304: i32 = 0;
            loop {
                let sv306 = self.ast_checkpoint();
                let n305 = self.r_free(s, r303);
                if n305 < 0 || n305 == r303 { self.ast_restore(sv306); break; }
                r303 = n305; k304 += 1;
            }
            let t302 = r303;
            q299 = t302;
        }
        if q299 < 0 { self.ast_restore(sv300); }
        let a297 = q299;
        if a297 < 0 { self.ast_restore(sv298); }
        res = a297;
        if res < 0 {
            let sv309 = self.ast_checkpoint();
            let mut q310: i32 = pos;
            let sv311 = self.ast_checkpoint();
            let t312 = self.r_gihek(s, q310);
            q310 = t312;
            if q310 >= 0 {
                let mut r314: i32 = q310;
                let sa318 = self.ast_checkpoint();
                let mut k315: i32 = 0;
                loop {
                    let sv317 = self.ast_checkpoint();
                    let n316 = self.r_free(s, r314);
                    if n316 < 0 || n316 == r314 { self.ast_restore(sv317); break; }
                    r314 = n316; k315 += 1;
                }
                let t313 = r314;
                q310 = t313;
            }
            if q310 < 0 { self.ast_restore(sv311); }
            let a308 = q310;
            if a308 < 0 { self.ast_restore(sv309); }
            res = a308;
        }
        if res < 0 {
            let sv320 = self.ast_checkpoint();
            let a319 = self.r_quantifier(s, pos);
            if a319 < 0 { self.ast_restore(sv320); }
            res = a319;
        }
        if res < 0 {
            let sv322 = self.ast_checkpoint();
            let mut q323: i32 = pos;
            let sv324 = self.ast_checkpoint();
            let t325 = self.r_NA_clause(s, q323);
            q323 = t325;
            if q323 >= 0 {
                let sv328 = self.ast_checkpoint();
                let sm329 = self.ast_mode;
                self.ast_mode = false;
                let l327 = self.r_JA_clause(s, q323);
                self.ast_mode = sm329;
                self.ast_restore(sv328);
                let t326 = if l327 < 0 { q323 } else { -1 };
                q323 = t326;
            }
            if q323 >= 0 {
                let mut r331: i32 = q323;
                let sa335 = self.ast_checkpoint();
                let mut k332: i32 = 0;
                loop {
                    let sv334 = self.ast_checkpoint();
                    let n333 = self.r_free(s, r331);
                    if n333 < 0 || n333 == r331 { self.ast_restore(sv334); break; }
                    r331 = n333; k332 += 1;
                }
                let t330 = r331;
                q323 = t330;
            }
            if q323 < 0 { self.ast_restore(sv324); }
            let a321 = q323;
            if a321 < 0 { self.ast_restore(sv322); }
            res = a321;
        }
        if res < 0 {
            let sv337 = self.ast_checkpoint();
            let mut q338: i32 = pos;
            let sv339 = self.ast_checkpoint();
            let t340 = self.r_terms(s, q338);
            q338 = t340;
            if q338 >= 0 {
                let mut r342: i32 = q338;
                let sv345 = self.ast_checkpoint();
                let n344 = self.r_VAU_elidable(s, r342);
                if n344 < 0 { self.ast_restore(sv345); }
                let t341 = if n344 >= 0 { n344 } else { r342 };
                q338 = t341;
            }
            if q338 >= 0 {
                let mut r347: i32 = q338;
                let sa351 = self.ast_checkpoint();
                let mut k348: i32 = 0;
                loop {
                    let sv350 = self.ast_checkpoint();
                    let n349 = self.r_free(s, r347);
                    if n349 < 0 || n349 == r347 { self.ast_restore(sv350); break; }
                    r347 = n349; k348 += 1;
                }
                let t346 = r347;
                q338 = t346;
            }
            if q338 < 0 { self.ast_restore(sv339); }
            let a336 = q338;
            if a336 < 0 { self.ast_restore(sv337); }
            res = a336;
        }
        if res < 0 {
            let sv353 = self.ast_checkpoint();
            let a352 = self.r_prenex(s, pos);
            if a352 < 0 { self.ast_restore(sv353); }
            res = a352;
        }
        if res < 0 {
            let sv355 = self.ast_checkpoint();
            let a354 = self.r_relative_clauses(s, pos);
            if a354 < 0 { self.ast_restore(sv355); }
            res = a354;
        }
        if res < 0 {
            let sv357 = self.ast_checkpoint();
            let a356 = self.r_links(s, pos);
            if a356 < 0 { self.ast_restore(sv357); }
            res = a356;
        }
        if res < 0 {
            let sv359 = self.ast_checkpoint();
            let a358 = self.r_linkargs(s, pos);
            if a358 < 0 { self.ast_restore(sv359); }
            res = a358;
        }
        if self.ast_mode {
            if res >= 0 { self.ast_push_exit(130, res); } else { self.ast_restore(ast_mark); }
        }
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_prenex(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_zohu { return -1; }
        if pos > self.last_guard {
            let sid = self.classify_selmao(s, pos).0;
            if !mask128_has(0x978C200C2B105104u64, 0x01B45A0608940B01u64, sid) { return -1; }
        }
        self.r_prenex_fslow(s, pos)
    }
    #[inline(never)]
    fn r_prenex_fslow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 217);
        let memo_key = self.memo_key(pos, 217);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let ast_mark = self.ast_checkpoint();
        if self.ast_mode { self.ast_push_enter(155, pos); }
        let mut q360: i32 = pos;
        let sv361 = self.ast_checkpoint();
        let t362 = self.r_terms(s, q360);
        q360 = t362;
        if q360 >= 0 {
            let t363 = self.r_ZOhU_clause(s, q360);
            q360 = t363;
        }
        if q360 >= 0 {
            let mut r365: i32 = q360;
            let sa369 = self.ast_checkpoint();
            let mut k366: i32 = 0;
            loop {
                let sv368 = self.ast_checkpoint();
                let n367 = self.r_free(s, r365);
                if n367 < 0 || n367 == r365 { self.ast_restore(sv368); break; }
                r365 = n367; k366 += 1;
            }
            let t364 = r365;
            q360 = t364;
        }
        if q360 < 0 { self.ast_restore(sv361); }
        let res = q360;
        if self.ast_mode {
            if res >= 0 { self.ast_push_exit(155, res); } else { self.ast_restore(ast_mark); }
        }
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    fn r_sentence(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 234);
        let memo_key = self.memo_key(pos, 234);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let ast_mark = self.ast_checkpoint();
        if self.ast_mode { self.ast_push_enter(162, pos); }
        let mut q370: i32 = pos;
        let sv371 = self.ast_checkpoint();
        let mut r373: i32 = q370;
        let sv376 = self.ast_checkpoint();
        let mut q377: i32 = r373;
        let sv378 = self.ast_checkpoint();
        let t379 = self.r_terms(s, q377);
        q377 = t379;
        if q377 >= 0 {
            let mut r381: i32 = q377;
            let sv384 = self.ast_checkpoint();
            let n383 = self.r_CU_elidable(s, r381);
            if n383 < 0 { self.ast_restore(sv384); }
            let t380 = if n383 >= 0 { n383 } else { r381 };
            q377 = t380;
        }
        if q377 >= 0 {
            let mut r386: i32 = q377;
            let sa390 = self.ast_checkpoint();
            let mut k387: i32 = 0;
            loop {
                let sv389 = self.ast_checkpoint();
                let n388 = self.r_free(s, r386);
                if n388 < 0 || n388 == r386 { self.ast_restore(sv389); break; }
                r386 = n388; k387 += 1;
            }
            let t385 = r386;
            q377 = t385;
        }
        if q377 < 0 { self.ast_restore(sv378); }
        let n375 = q377;
        if n375 < 0 { self.ast_restore(sv376); }
        let t372 = if n375 >= 0 { n375 } else { r373 };
        q370 = t372;
        if q370 >= 0 {
            let t391 = self.r_bridi_tail(s, q370);
            q370 = t391;
        }
        if q370 < 0 { self.ast_restore(sv371); }
        let res = q370;
        if self.ast_mode {
            if res >= 0 { self.ast_push_exit(162, res); } else { self.ast_restore(ast_mark); }
        }
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline]
    fn r_subsentence(&mut self, s: &[u8], pos: i32) -> i32 {
        if !self.enter_recursive_rule() { return -1; }
        let res = self.r_subsentence_impl(s, pos);
        self.recursion_depth -= 1;
        res
    }
    fn r_subsentence_impl(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 261);
        let memo_key = self.memo_key(pos, 261);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let ast_mark = self.ast_checkpoint();
        if self.ast_mode { self.ast_push_enter(168, pos); }
        let mut res: i32 = -1;
        let sv393 = self.ast_checkpoint();
        let a392 = self.r_sentence(s, pos);
        if a392 < 0 { self.ast_restore(sv393); }
        res = a392;
        if res < 0 {
            let sv395 = self.ast_checkpoint();
            let mut q396: i32 = pos;
            let sv397 = self.ast_checkpoint();
            let t398 = self.r_prenex(s, q396);
            q396 = t398;
            if q396 >= 0 {
                let t399 = self.r_subsentence(s, q396);
                q396 = t399;
            }
            if q396 < 0 { self.ast_restore(sv397); }
            let a394 = q396;
            if a394 < 0 { self.ast_restore(sv395); }
            res = a394;
        }
        if self.ast_mode {
            if res >= 0 { self.ast_push_exit(168, res); } else { self.ast_restore(ast_mark); }
        }
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_bridi_tail(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_guard {
            let sid = self.classify_selmao(s, pos).0;
            if !mask128_has(0x0104B30C2A545105u64, 0x0036521698930B10u64, sid) { return -1; }
        }
        if !self.enter_recursive_rule() { return -1; }
        let res = self.r_bridi_tail_impl(s, pos);
        self.recursion_depth -= 1;
        res
    }
    fn r_bridi_tail_impl(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 136);
        let memo_key = self.memo_key(pos, 136);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let ast_mark = self.ast_checkpoint();
        if self.ast_mode { self.ast_push_enter(127, pos); }
        let mut q400: i32 = pos;
        let sv401 = self.ast_checkpoint();
        let t402 = self.r_bridi_tail_1(s, q400);
        q400 = t402;
        if q400 >= 0 {
            let mut r404: i32 = q400;
            let sv407 = self.ast_checkpoint();
            let mut q408: i32 = r404;
            let sv409 = self.ast_checkpoint();
            let t410 = self.r_gihek(s, q408);
            q408 = t410;
            if q408 >= 0 {
                let mut r412: i32 = q408;
                let sv415 = self.ast_checkpoint();
                let n414 = self.r_stag(s, r412);
                if n414 < 0 { self.ast_restore(sv415); }
                let t411 = if n414 >= 0 { n414 } else { r412 };
                q408 = t411;
            }
            if q408 >= 0 {
                let t416 = self.r_KE_clause(s, q408);
                q408 = t416;
            }
            if q408 >= 0 {
                let mut r418: i32 = q408;
                let sa422 = self.ast_checkpoint();
                let mut k419: i32 = 0;
                loop {
                    let sv421 = self.ast_checkpoint();
                    let n420 = self.r_free(s, r418);
                    if n420 < 0 || n420 == r418 { self.ast_restore(sv421); break; }
                    r418 = n420; k419 += 1;
                }
                let t417 = r418;
                q408 = t417;
            }
            if q408 >= 0 {
                let t423 = self.r_bridi_tail(s, q408);
                q408 = t423;
            }
            if q408 >= 0 {
                let mut r425: i32 = q408;
                let sv428 = self.ast_checkpoint();
                let n427 = self.r_KEhE_elidable(s, r425);
                if n427 < 0 { self.ast_restore(sv428); }
                let t424 = if n427 >= 0 { n427 } else { r425 };
                q408 = t424;
            }
            if q408 >= 0 {
                let mut r430: i32 = q408;
                let sa434 = self.ast_checkpoint();
                let mut k431: i32 = 0;
                loop {
                    let sv433 = self.ast_checkpoint();
                    let n432 = self.r_free(s, r430);
                    if n432 < 0 || n432 == r430 { self.ast_restore(sv433); break; }
                    r430 = n432; k431 += 1;
                }
                let t429 = r430;
                q408 = t429;
            }
            if q408 >= 0 {
                let t435 = self.r_tail_terms(s, q408);
                q408 = t435;
            }
            if q408 < 0 { self.ast_restore(sv409); }
            let n406 = q408;
            if n406 < 0 { self.ast_restore(sv407); }
            let t403 = if n406 >= 0 { n406 } else { r404 };
            q400 = t403;
        }
        if q400 < 0 { self.ast_restore(sv401); }
        let res = q400;
        if self.ast_mode {
            if res >= 0 { self.ast_push_exit(127, res); } else { self.ast_restore(ast_mark); }
        }
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline]
    fn r_bridi_tail_1(&mut self, s: &[u8], pos: i32) -> i32 {
        let mut q436: i32 = pos;
        let sv437 = self.ast_checkpoint();
        let t438 = self.r_bridi_tail_2(s, q436);
        q436 = t438;
        if q436 >= 0 {
            let mut r440: i32 = q436;
            let sa444 = self.ast_checkpoint();
            let mut k441: i32 = 0;
            loop {
                let sv443 = self.ast_checkpoint();
                let mut q445: i32 = r440;
                let sv446 = self.ast_checkpoint();
                let t447 = self.r_gihek(s, q445);
                q445 = t447;
                if q445 >= 0 {
                    let sv450 = self.ast_checkpoint();
                    let sm451 = self.ast_mode;
                    self.ast_mode = false;
                    let mut q452: i32 = q445;
                    let sv453 = self.ast_checkpoint();
                    let mut r455: i32 = q452;
                    let sv458 = self.ast_checkpoint();
                    let n457 = self.r_stag(s, r455);
                    if n457 < 0 { self.ast_restore(sv458); }
                    let t454 = if n457 >= 0 { n457 } else { r455 };
                    q452 = t454;
                    if q452 >= 0 {
                        let t459 = self.r_BO_clause(s, q452);
                        q452 = t459;
                    }
                    if q452 < 0 { self.ast_restore(sv453); }
                    let l449 = q452;
                    self.ast_mode = sm451;
                    self.ast_restore(sv450);
                    let t448 = if l449 < 0 { q445 } else { -1 };
                    q445 = t448;
                }
                if q445 >= 0 {
                    let sv462 = self.ast_checkpoint();
                    let sm463 = self.ast_mode;
                    self.ast_mode = false;
                    let mut q464: i32 = q445;
                    let sv465 = self.ast_checkpoint();
                    let mut r467: i32 = q464;
                    let sv470 = self.ast_checkpoint();
                    let n469 = self.r_stag(s, r467);
                    if n469 < 0 { self.ast_restore(sv470); }
                    let t466 = if n469 >= 0 { n469 } else { r467 };
                    q464 = t466;
                    if q464 >= 0 {
                        let t471 = self.r_KE_clause(s, q464);
                        q464 = t471;
                    }
                    if q464 < 0 { self.ast_restore(sv465); }
                    let l461 = q464;
                    self.ast_mode = sm463;
                    self.ast_restore(sv462);
                    let t460 = if l461 < 0 { q445 } else { -1 };
                    q445 = t460;
                }
                if q445 >= 0 {
                    let mut r473: i32 = q445;
                    let sa477 = self.ast_checkpoint();
                    let mut k474: i32 = 0;
                    loop {
                        let sv476 = self.ast_checkpoint();
                        let n475 = self.r_free(s, r473);
                        if n475 < 0 || n475 == r473 { self.ast_restore(sv476); break; }
                        r473 = n475; k474 += 1;
                    }
                    let t472 = r473;
                    q445 = t472;
                }
                if q445 >= 0 {
                    let t478 = self.r_bridi_tail_2(s, q445);
                    q445 = t478;
                }
                if q445 >= 0 {
                    let t479 = self.r_tail_terms(s, q445);
                    q445 = t479;
                }
                if q445 < 0 { self.ast_restore(sv446); }
                let n442 = q445;
                if n442 < 0 || n442 == r440 { self.ast_restore(sv443); break; }
                r440 = n442; k441 += 1;
            }
            let t439 = r440;
            q436 = t439;
        }
        if q436 < 0 { self.ast_restore(sv437); }
        let res = q436;
        if res > self.max_pos { self.max_pos = res; }
        res
    }
    #[inline(always)]
    fn r_bridi_tail_2(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_guard {
            let sid = self.classify_selmao(s, pos).0;
            if !mask128_has(0x0104B30C2A545105u64, 0x0036521698930B10u64, sid) { return -1; }
        }
        if !self.enter_recursive_rule() { return -1; }
        let res = self.r_bridi_tail_2_impl(s, pos);
        self.recursion_depth -= 1;
        res
    }
    #[inline]
    fn r_bridi_tail_2_impl(&mut self, s: &[u8], pos: i32) -> i32 {
        let mut q480: i32 = pos;
        let sv481 = self.ast_checkpoint();
        let t482 = self.r_bridi_tail_3(s, q480);
        q480 = t482;
        if q480 >= 0 {
            let mut r484: i32 = q480;
            let sv487 = self.ast_checkpoint();
            let mut q488: i32 = r484;
            let sv489 = self.ast_checkpoint();
            let t490 = self.r_gihek(s, q488);
            q488 = t490;
            if q488 >= 0 {
                let mut r492: i32 = q488;
                let sv495 = self.ast_checkpoint();
                let n494 = self.r_stag(s, r492);
                if n494 < 0 { self.ast_restore(sv495); }
                let t491 = if n494 >= 0 { n494 } else { r492 };
                q488 = t491;
            }
            if q488 >= 0 {
                let t496 = self.r_BO_clause(s, q488);
                q488 = t496;
            }
            if q488 >= 0 {
                let mut r498: i32 = q488;
                let sa502 = self.ast_checkpoint();
                let mut k499: i32 = 0;
                loop {
                    let sv501 = self.ast_checkpoint();
                    let n500 = self.r_free(s, r498);
                    if n500 < 0 || n500 == r498 { self.ast_restore(sv501); break; }
                    r498 = n500; k499 += 1;
                }
                let t497 = r498;
                q488 = t497;
            }
            if q488 >= 0 {
                let t503 = self.r_bridi_tail_2(s, q488);
                q488 = t503;
            }
            if q488 >= 0 {
                let t504 = self.r_tail_terms(s, q488);
                q488 = t504;
            }
            if q488 < 0 { self.ast_restore(sv489); }
            let n486 = q488;
            if n486 < 0 { self.ast_restore(sv487); }
            let t483 = if n486 >= 0 { n486 } else { r484 };
            q480 = t483;
        }
        if q480 < 0 { self.ast_restore(sv481); }
        let res = q480;
        if res > self.max_pos { self.max_pos = res; }
        res
    }
    #[inline]
    fn r_bridi_tail_3(&mut self, s: &[u8], pos: i32) -> i32 {
        let mut res: i32 = -1;
        let sv506 = self.ast_checkpoint();
        let mut q507: i32 = pos;
        let sv508 = self.ast_checkpoint();
        let t509 = self.r_selbri(s, q507);
        q507 = t509;
        if q507 >= 0 {
            let t510 = self.r_tail_terms(s, q507);
            q507 = t510;
        }
        if q507 < 0 { self.ast_restore(sv508); }
        let a505 = q507;
        if a505 < 0 { self.ast_restore(sv506); }
        res = a505;
        if res < 0 {
            let sv512 = self.ast_checkpoint();
            let a511 = self.r_gek_sentence(s, pos);
            if a511 < 0 { self.ast_restore(sv512); }
            res = a511;
        }
        if res > self.max_pos { self.max_pos = res; }
        res
    }
    #[inline(always)]
    fn r_gek_sentence(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_guard {
            let sid = self.classify_selmao(s, pos).0;
            if !mask128_has(0x0004A00C2A104104u64, 0x0034520208900B00u64, sid) { return -1; }
        }
        if !self.enter_recursive_rule() { return -1; }
        let res = self.r_gek_sentence_impl(s, pos);
        self.recursion_depth -= 1;
        res
    }
    fn r_gek_sentence_impl(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 167);
        let memo_key = self.memo_key(pos, 167);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let ast_mark = self.ast_checkpoint();
        if self.ast_mode { self.ast_push_enter(134, pos); }
        let mut res: i32 = -1;
        let sv514 = self.ast_checkpoint();
        let mut q515: i32 = pos;
        let sv516 = self.ast_checkpoint();
        let t517 = self.r_gek(s, q515);
        q515 = t517;
        if q515 >= 0 {
            let t518 = self.r_subsentence(s, q515);
            q515 = t518;
        }
        if q515 >= 0 {
            let t519 = self.r_gik(s, q515);
            q515 = t519;
        }
        if q515 >= 0 {
            let t520 = self.r_subsentence(s, q515);
            q515 = t520;
        }
        if q515 >= 0 {
            let t521 = self.r_tail_terms(s, q515);
            q515 = t521;
        }
        if q515 < 0 { self.ast_restore(sv516); }
        let a513 = q515;
        if a513 < 0 { self.ast_restore(sv514); }
        res = a513;
        if res < 0 {
            let sv523 = self.ast_checkpoint();
            let mut q524: i32 = pos;
            let sv525 = self.ast_checkpoint();
            let mut r527: i32 = q524;
            let sv530 = self.ast_checkpoint();
            let n529 = self.r_tag(s, r527);
            if n529 < 0 { self.ast_restore(sv530); }
            let t526 = if n529 >= 0 { n529 } else { r527 };
            q524 = t526;
            if q524 >= 0 {
                let t531 = self.r_KE_clause(s, q524);
                q524 = t531;
            }
            if q524 >= 0 {
                let mut r533: i32 = q524;
                let sa537 = self.ast_checkpoint();
                let mut k534: i32 = 0;
                loop {
                    let sv536 = self.ast_checkpoint();
                    let n535 = self.r_free(s, r533);
                    if n535 < 0 || n535 == r533 { self.ast_restore(sv536); break; }
                    r533 = n535; k534 += 1;
                }
                let t532 = r533;
                q524 = t532;
            }
            if q524 >= 0 {
                let t538 = self.r_gek_sentence(s, q524);
                q524 = t538;
            }
            if q524 >= 0 {
                let mut r540: i32 = q524;
                let sv543 = self.ast_checkpoint();
                let n542 = self.r_KEhE_elidable(s, r540);
                if n542 < 0 { self.ast_restore(sv543); }
                let t539 = if n542 >= 0 { n542 } else { r540 };
                q524 = t539;
            }
            if q524 >= 0 {
                let mut r545: i32 = q524;
                let sa549 = self.ast_checkpoint();
                let mut k546: i32 = 0;
                loop {
                    let sv548 = self.ast_checkpoint();
                    let n547 = self.r_free(s, r545);
                    if n547 < 0 || n547 == r545 { self.ast_restore(sv548); break; }
                    r545 = n547; k546 += 1;
                }
                let t544 = r545;
                q524 = t544;
            }
            if q524 < 0 { self.ast_restore(sv525); }
            let a522 = q524;
            if a522 < 0 { self.ast_restore(sv523); }
            res = a522;
        }
        if res < 0 {
            let sv551 = self.ast_checkpoint();
            let mut q552: i32 = pos;
            let sv553 = self.ast_checkpoint();
            let t554 = self.r_NA_clause(s, q552);
            q552 = t554;
            if q552 >= 0 {
                let mut r556: i32 = q552;
                let sa560 = self.ast_checkpoint();
                let mut k557: i32 = 0;
                loop {
                    let sv559 = self.ast_checkpoint();
                    let n558 = self.r_free(s, r556);
                    if n558 < 0 || n558 == r556 { self.ast_restore(sv559); break; }
                    r556 = n558; k557 += 1;
                }
                let t555 = r556;
                q552 = t555;
            }
            if q552 >= 0 {
                let t561 = self.r_gek_sentence(s, q552);
                q552 = t561;
            }
            if q552 < 0 { self.ast_restore(sv553); }
            let a550 = q552;
            if a550 < 0 { self.ast_restore(sv551); }
            res = a550;
        }
        if self.ast_mode {
            if res >= 0 { self.ast_push_exit(134, res); } else { self.ast_restore(ast_mark); }
        }
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline]
    fn r_tail_terms(&mut self, s: &[u8], pos: i32) -> i32 {
        let ast_mark = self.ast_checkpoint();
        if self.ast_mode { self.ast_push_enter(173, pos); }
        let mut q562: i32 = pos;
        let sv563 = self.ast_checkpoint();
        let mut r565: i32 = q562;
        let sv568 = self.ast_checkpoint();
        let n567 = self.r_terms(s, r565);
        if n567 < 0 { self.ast_restore(sv568); }
        let t564 = if n567 >= 0 { n567 } else { r565 };
        q562 = t564;
        if q562 >= 0 {
            let mut r570: i32 = q562;
            let sv573 = self.ast_checkpoint();
            let n572 = self.r_VAU_elidable(s, r570);
            if n572 < 0 { self.ast_restore(sv573); }
            let t569 = if n572 >= 0 { n572 } else { r570 };
            q562 = t569;
        }
        if q562 >= 0 {
            let mut r575: i32 = q562;
            let sa579 = self.ast_checkpoint();
            let mut k576: i32 = 0;
            loop {
                let sv578 = self.ast_checkpoint();
                let n577 = self.r_free(s, r575);
                if n577 < 0 || n577 == r575 { self.ast_restore(sv578); break; }
                r575 = n577; k576 += 1;
            }
            let t574 = r575;
            q562 = t574;
        }
        if q562 < 0 { self.ast_restore(sv563); }
        let res = q562;
        if self.ast_mode {
            if res >= 0 { self.ast_push_exit(173, res); } else { self.ast_restore(ast_mark); }
        }
        if res > self.max_pos { self.max_pos = res; }
        res
    }
    #[inline(always)]
    fn r_terms(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_guard {
            let sid = self.classify_selmao(s, pos).0;
            if !mask128_has(0x978C200C2B105104u64, 0x01B45A0608940B01u64, sid) { return -1; }
        }
        self.r_terms_fslow(s, pos)
    }
    #[inline(never)]
    fn r_terms_fslow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 280);
        let memo_key = self.memo_key(pos, 280);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let ast_mark = self.ast_checkpoint();
        if self.ast_mode { self.ast_push_enter(178, pos); }
        let mut r580: i32 = pos;
        let sa584 = self.ast_checkpoint();
        let mut k581: i32 = 0;
        loop {
            let sv583 = self.ast_checkpoint();
            let n582 = self.r_terms_1(s, r580);
            if n582 < 0 || n582 == r580 { self.ast_restore(sv583); break; }
            r580 = n582; k581 += 1;
        }
        if k581 < 1 { self.ast_restore(sa584); }
        let res = if k581 >= 1 { r580 } else { -1 };
        if self.ast_mode {
            if res >= 0 { self.ast_push_exit(178, res); } else { self.ast_restore(ast_mark); }
        }
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline]
    fn r_terms_1(&mut self, s: &[u8], pos: i32) -> i32 {
        let mut q585: i32 = pos;
        let sv586 = self.ast_checkpoint();
        let t587 = self.r_terms_2(s, q585);
        q585 = t587;
        if q585 >= 0 {
            let mut r589: i32 = q585;
            let sa593 = self.ast_checkpoint();
            let mut k590: i32 = 0;
            loop {
                let sv592 = self.ast_checkpoint();
                let mut q594: i32 = r589;
                let sv595 = self.ast_checkpoint();
                let t596 = self.r_PEhE_clause(s, q594);
                q594 = t596;
                if q594 >= 0 {
                    let mut r598: i32 = q594;
                    let sa602 = self.ast_checkpoint();
                    let mut k599: i32 = 0;
                    loop {
                        let sv601 = self.ast_checkpoint();
                        let n600 = self.r_free(s, r598);
                        if n600 < 0 || n600 == r598 { self.ast_restore(sv601); break; }
                        r598 = n600; k599 += 1;
                    }
                    let t597 = r598;
                    q594 = t597;
                }
                if q594 >= 0 {
                    let t603 = self.r_joik_jek(s, q594);
                    q594 = t603;
                }
                if q594 >= 0 {
                    let t604 = self.r_terms_2(s, q594);
                    q594 = t604;
                }
                if q594 < 0 { self.ast_restore(sv595); }
                let n591 = q594;
                if n591 < 0 || n591 == r589 { self.ast_restore(sv592); break; }
                r589 = n591; k590 += 1;
            }
            let t588 = r589;
            q585 = t588;
        }
        if q585 < 0 { self.ast_restore(sv586); }
        let res = q585;
        if res > self.max_pos { self.max_pos = res; }
        res
    }
    #[inline]
    fn r_terms_2(&mut self, s: &[u8], pos: i32) -> i32 {
        let mut q605: i32 = pos;
        let sv606 = self.ast_checkpoint();
        let t607 = self.r_term(s, q605);
        q605 = t607;
        if q605 >= 0 {
            let mut r609: i32 = q605;
            let sa613 = self.ast_checkpoint();
            let mut k610: i32 = 0;
            loop {
                let sv612 = self.ast_checkpoint();
                let mut q614: i32 = r609;
                let sv615 = self.ast_checkpoint();
                let t616 = self.r_CEhE_clause(s, q614);
                q614 = t616;
                if q614 >= 0 {
                    let mut r618: i32 = q614;
                    let sa622 = self.ast_checkpoint();
                    let mut k619: i32 = 0;
                    loop {
                        let sv621 = self.ast_checkpoint();
                        let n620 = self.r_free(s, r618);
                        if n620 < 0 || n620 == r618 { self.ast_restore(sv621); break; }
                        r618 = n620; k619 += 1;
                    }
                    let t617 = r618;
                    q614 = t617;
                }
                if q614 >= 0 {
                    let t623 = self.r_term(s, q614);
                    q614 = t623;
                }
                if q614 < 0 { self.ast_restore(sv615); }
                let n611 = q614;
                if n611 < 0 || n611 == r609 { self.ast_restore(sv612); break; }
                r609 = n611; k610 += 1;
            }
            let t608 = r609;
            q605 = t608;
        }
        if q605 < 0 { self.ast_restore(sv606); }
        let res = q605;
        if res > self.max_pos { self.max_pos = res; }
        res
    }
    #[inline(always)]
    fn r_term(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_guard {
            let sid = self.classify_selmao(s, pos).0;
            if !mask128_has(0x978C200C2B105104u64, 0x01B45A0608940B01u64, sid) { return -1; }
        }
        if !self.enter_recursive_rule() { return -1; }
        let res = self.r_term_impl(s, pos);
        self.recursion_depth -= 1;
        res
    }
    fn r_term_impl(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 278);
        let memo_key = self.memo_key(pos, 278);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let ast_mark = self.ast_checkpoint();
        if self.ast_mode { self.ast_push_enter(177, pos); }
        let res = self.r_term_1(s, pos);
        if self.ast_mode {
            if res >= 0 { self.ast_push_exit(177, res); } else { self.ast_restore(ast_mark); }
        }
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline]
    fn r_term_1(&mut self, s: &[u8], pos: i32) -> i32 {
        let mut res: i32 = -1;
        let sv625 = self.ast_checkpoint();
        let a624 = self.r_sumti(s, pos);
        if a624 < 0 { self.ast_restore(sv625); }
        res = a624;
        if res < 0 {
            let sv627 = self.ast_checkpoint();
            let mut q628: i32 = pos;
            let sv629 = self.ast_checkpoint();
            let sv632 = self.ast_checkpoint();
            let sm633 = self.ast_mode;
            self.ast_mode = false;
            let l631 = self.r_gek(s, q628);
            self.ast_mode = sm633;
            self.ast_restore(sv632);
            let t630 = if l631 < 0 { q628 } else { -1 };
            q628 = t630;
            if q628 >= 0 {
                let mut t634: i32 = -1;
                let sv636 = self.ast_checkpoint();
                let a635 = self.r_tag(s, q628);
                if a635 < 0 { self.ast_restore(sv636); }
                t634 = a635;
                if t634 < 0 {
                    let sv638 = self.ast_checkpoint();
                    let mut q639: i32 = q628;
                    let sv640 = self.ast_checkpoint();
                    let t641 = self.r_FA_clause(s, q639);
                    q639 = t641;
                    if q639 >= 0 {
                        let mut r643: i32 = q639;
                        let sa647 = self.ast_checkpoint();
                        let mut k644: i32 = 0;
                        loop {
                            let sv646 = self.ast_checkpoint();
                            let n645 = self.r_free(s, r643);
                            if n645 < 0 || n645 == r643 { self.ast_restore(sv646); break; }
                            r643 = n645; k644 += 1;
                        }
                        let t642 = r643;
                        q639 = t642;
                    }
                    if q639 < 0 { self.ast_restore(sv640); }
                    let a637 = q639;
                    if a637 < 0 { self.ast_restore(sv638); }
                    t634 = a637;
                }
                q628 = t634;
            }
            if q628 >= 0 {
                let mut t648: i32 = -1;
                let sv650 = self.ast_checkpoint();
                let a649 = self.r_sumti(s, q628);
                if a649 < 0 { self.ast_restore(sv650); }
                t648 = a649;
                if t648 < 0 {
                    let sv652 = self.ast_checkpoint();
                    let mut q653: i32 = q628;
                    let sv654 = self.ast_checkpoint();
                    let mut r656: i32 = q653;
                    let sv659 = self.ast_checkpoint();
                    let n658 = self.r_KU_elidable(s, r656);
                    if n658 < 0 { self.ast_restore(sv659); }
                    let t655 = if n658 >= 0 { n658 } else { r656 };
                    q653 = t655;
                    if q653 >= 0 {
                        let mut r661: i32 = q653;
                        let sa665 = self.ast_checkpoint();
                        let mut k662: i32 = 0;
                        loop {
                            let sv664 = self.ast_checkpoint();
                            let n663 = self.r_free(s, r661);
                            if n663 < 0 || n663 == r661 { self.ast_restore(sv664); break; }
                            r661 = n663; k662 += 1;
                        }
                        let t660 = r661;
                        q653 = t660;
                    }
                    if q653 < 0 { self.ast_restore(sv654); }
                    let a651 = q653;
                    if a651 < 0 { self.ast_restore(sv652); }
                    t648 = a651;
                }
                q628 = t648;
            }
            if q628 < 0 { self.ast_restore(sv629); }
            let a626 = q628;
            if a626 < 0 { self.ast_restore(sv627); }
            res = a626;
        }
        if res < 0 {
            let sv667 = self.ast_checkpoint();
            let a666 = self.r_termset(s, pos);
            if a666 < 0 { self.ast_restore(sv667); }
            res = a666;
        }
        if res < 0 {
            let sv669 = self.ast_checkpoint();
            let mut q670: i32 = pos;
            let sv671 = self.ast_checkpoint();
            let t672 = self.r_NA_clause(s, q670);
            q670 = t672;
            if q670 >= 0 {
                let t673 = self.r_KU_clause(s, q670);
                q670 = t673;
            }
            if q670 >= 0 {
                let mut r675: i32 = q670;
                let sa679 = self.ast_checkpoint();
                let mut k676: i32 = 0;
                loop {
                    let sv678 = self.ast_checkpoint();
                    let n677 = self.r_free(s, r675);
                    if n677 < 0 || n677 == r675 { self.ast_restore(sv678); break; }
                    r675 = n677; k676 += 1;
                }
                let t674 = r675;
                q670 = t674;
            }
            if q670 < 0 { self.ast_restore(sv671); }
            let a668 = q670;
            if a668 < 0 { self.ast_restore(sv669); }
            res = a668;
        }
        if res > self.max_pos { self.max_pos = res; }
        res
    }
    #[inline(always)]
    fn r_termset(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_guard {
            if self.classify_selmao(s, pos).0 != 82 { return -1; }
        }
        self.r_termset_fslow(s, pos)
    }
    #[inline(never)]
    fn r_termset_fslow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 283);
        let memo_key = self.memo_key(pos, 283);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let ast_mark = self.ast_checkpoint();
        if self.ast_mode { self.ast_push_enter(179, pos); }
        let mut res: i32 = -1;
        let sv681 = self.ast_checkpoint();
        let mut q682: i32 = pos;
        let sv683 = self.ast_checkpoint();
        let t684 = self.r_NUhI_clause(s, q682);
        q682 = t684;
        if q682 >= 0 {
            let mut r686: i32 = q682;
            let sa690 = self.ast_checkpoint();
            let mut k687: i32 = 0;
            loop {
                let sv689 = self.ast_checkpoint();
                let n688 = self.r_free(s, r686);
                if n688 < 0 || n688 == r686 { self.ast_restore(sv689); break; }
                r686 = n688; k687 += 1;
            }
            let t685 = r686;
            q682 = t685;
        }
        if q682 >= 0 {
            let t691 = self.r_gek(s, q682);
            q682 = t691;
        }
        if q682 >= 0 {
            let t692 = self.r_terms(s, q682);
            q682 = t692;
        }
        if q682 >= 0 {
            let mut r694: i32 = q682;
            let sv697 = self.ast_checkpoint();
            let n696 = self.r_NUhU_elidable(s, r694);
            if n696 < 0 { self.ast_restore(sv697); }
            let t693 = if n696 >= 0 { n696 } else { r694 };
            q682 = t693;
        }
        if q682 >= 0 {
            let mut r699: i32 = q682;
            let sa703 = self.ast_checkpoint();
            let mut k700: i32 = 0;
            loop {
                let sv702 = self.ast_checkpoint();
                let n701 = self.r_free(s, r699);
                if n701 < 0 || n701 == r699 { self.ast_restore(sv702); break; }
                r699 = n701; k700 += 1;
            }
            let t698 = r699;
            q682 = t698;
        }
        if q682 >= 0 {
            let t704 = self.r_gik(s, q682);
            q682 = t704;
        }
        if q682 >= 0 {
            let t705 = self.r_terms(s, q682);
            q682 = t705;
        }
        if q682 >= 0 {
            let mut r707: i32 = q682;
            let sv710 = self.ast_checkpoint();
            let n709 = self.r_NUhU_elidable(s, r707);
            if n709 < 0 { self.ast_restore(sv710); }
            let t706 = if n709 >= 0 { n709 } else { r707 };
            q682 = t706;
        }
        if q682 >= 0 {
            let mut r712: i32 = q682;
            let sa716 = self.ast_checkpoint();
            let mut k713: i32 = 0;
            loop {
                let sv715 = self.ast_checkpoint();
                let n714 = self.r_free(s, r712);
                if n714 < 0 || n714 == r712 { self.ast_restore(sv715); break; }
                r712 = n714; k713 += 1;
            }
            let t711 = r712;
            q682 = t711;
        }
        if q682 < 0 { self.ast_restore(sv683); }
        let a680 = q682;
        if a680 < 0 { self.ast_restore(sv681); }
        res = a680;
        if res < 0 {
            let sv718 = self.ast_checkpoint();
            let mut q719: i32 = pos;
            let sv720 = self.ast_checkpoint();
            let t721 = self.r_NUhI_clause(s, q719);
            q719 = t721;
            if q719 >= 0 {
                let mut r723: i32 = q719;
                let sa727 = self.ast_checkpoint();
                let mut k724: i32 = 0;
                loop {
                    let sv726 = self.ast_checkpoint();
                    let n725 = self.r_free(s, r723);
                    if n725 < 0 || n725 == r723 { self.ast_restore(sv726); break; }
                    r723 = n725; k724 += 1;
                }
                let t722 = r723;
                q719 = t722;
            }
            if q719 >= 0 {
                let t728 = self.r_terms(s, q719);
                q719 = t728;
            }
            if q719 >= 0 {
                let mut r730: i32 = q719;
                let sv733 = self.ast_checkpoint();
                let n732 = self.r_NUhU_elidable(s, r730);
                if n732 < 0 { self.ast_restore(sv733); }
                let t729 = if n732 >= 0 { n732 } else { r730 };
                q719 = t729;
            }
            if q719 >= 0 {
                let mut r735: i32 = q719;
                let sa739 = self.ast_checkpoint();
                let mut k736: i32 = 0;
                loop {
                    let sv738 = self.ast_checkpoint();
                    let n737 = self.r_free(s, r735);
                    if n737 < 0 || n737 == r735 { self.ast_restore(sv738); break; }
                    r735 = n737; k736 += 1;
                }
                let t734 = r735;
                q719 = t734;
            }
            if q719 < 0 { self.ast_restore(sv720); }
            let a717 = q719;
            if a717 < 0 { self.ast_restore(sv718); }
            res = a717;
        }
        if self.ast_mode {
            if res >= 0 { self.ast_push_exit(179, res); } else { self.ast_restore(ast_mark); }
        }
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_sumti(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_guard {
            let sid = self.classify_selmao(s, pos).0;
            if !mask128_has(0x978C200C2A105104u64, 0x01B45A0608900901u64, sid) { return -1; }
        }
        if !self.enter_recursive_rule() { return -1; }
        let res = self.r_sumti_impl(s, pos);
        self.recursion_depth -= 1;
        res
    }
    fn r_sumti_impl(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 262);
        let memo_key = self.memo_key(pos, 262);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let ast_mark = self.ast_checkpoint();
        if self.ast_mode { self.ast_push_enter(169, pos); }
        let mut q740: i32 = pos;
        let sv741 = self.ast_checkpoint();
        let t742 = self.r_sumti_1(s, q740);
        q740 = t742;
        if q740 >= 0 {
            let mut r744: i32 = q740;
            let sv747 = self.ast_checkpoint();
            let mut q748: i32 = r744;
            let sv749 = self.ast_checkpoint();
            let t750 = self.r_VUhO_clause(s, q748);
            q748 = t750;
            if q748 >= 0 {
                let mut r752: i32 = q748;
                let sa756 = self.ast_checkpoint();
                let mut k753: i32 = 0;
                loop {
                    let sv755 = self.ast_checkpoint();
                    let n754 = self.r_free(s, r752);
                    if n754 < 0 || n754 == r752 { self.ast_restore(sv755); break; }
                    r752 = n754; k753 += 1;
                }
                let t751 = r752;
                q748 = t751;
            }
            if q748 >= 0 {
                let t757 = self.r_relative_clauses(s, q748);
                q748 = t757;
            }
            if q748 < 0 { self.ast_restore(sv749); }
            let n746 = q748;
            if n746 < 0 { self.ast_restore(sv747); }
            let t743 = if n746 >= 0 { n746 } else { r744 };
            q740 = t743;
        }
        if q740 < 0 { self.ast_restore(sv741); }
        let res = q740;
        if self.ast_mode {
            if res >= 0 { self.ast_push_exit(169, res); } else { self.ast_restore(ast_mark); }
        }
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline]
    fn r_sumti_1(&mut self, s: &[u8], pos: i32) -> i32 {
        let mut q758: i32 = pos;
        let sv759 = self.ast_checkpoint();
        let t760 = self.r_sumti_2(s, q758);
        q758 = t760;
        if q758 >= 0 {
            let mut r762: i32 = q758;
            let sv765 = self.ast_checkpoint();
            let mut q766: i32 = r762;
            let sv767 = self.ast_checkpoint();
            let t768 = self.r_joik_ek(s, q766);
            q766 = t768;
            if q766 >= 0 {
                let mut r770: i32 = q766;
                let sv773 = self.ast_checkpoint();
                let n772 = self.r_stag(s, r770);
                if n772 < 0 { self.ast_restore(sv773); }
                let t769 = if n772 >= 0 { n772 } else { r770 };
                q766 = t769;
            }
            if q766 >= 0 {
                let t774 = self.r_KE_clause(s, q766);
                q766 = t774;
            }
            if q766 >= 0 {
                let mut r776: i32 = q766;
                let sa780 = self.ast_checkpoint();
                let mut k777: i32 = 0;
                loop {
                    let sv779 = self.ast_checkpoint();
                    let n778 = self.r_free(s, r776);
                    if n778 < 0 || n778 == r776 { self.ast_restore(sv779); break; }
                    r776 = n778; k777 += 1;
                }
                let t775 = r776;
                q766 = t775;
            }
            if q766 >= 0 {
                let t781 = self.r_sumti(s, q766);
                q766 = t781;
            }
            if q766 >= 0 {
                let mut r783: i32 = q766;
                let sv786 = self.ast_checkpoint();
                let n785 = self.r_KEhE_elidable(s, r783);
                if n785 < 0 { self.ast_restore(sv786); }
                let t782 = if n785 >= 0 { n785 } else { r783 };
                q766 = t782;
            }
            if q766 >= 0 {
                let mut r788: i32 = q766;
                let sa792 = self.ast_checkpoint();
                let mut k789: i32 = 0;
                loop {
                    let sv791 = self.ast_checkpoint();
                    let n790 = self.r_free(s, r788);
                    if n790 < 0 || n790 == r788 { self.ast_restore(sv791); break; }
                    r788 = n790; k789 += 1;
                }
                let t787 = r788;
                q766 = t787;
            }
            if q766 < 0 { self.ast_restore(sv767); }
            let n764 = q766;
            if n764 < 0 { self.ast_restore(sv765); }
            let t761 = if n764 >= 0 { n764 } else { r762 };
            q758 = t761;
        }
        if q758 < 0 { self.ast_restore(sv759); }
        let res = q758;
        if res > self.max_pos { self.max_pos = res; }
        res
    }
    #[inline]
    fn r_sumti_2(&mut self, s: &[u8], pos: i32) -> i32 {
        let mut q793: i32 = pos;
        let sv794 = self.ast_checkpoint();
        let t795 = self.r_sumti_3(s, q793);
        q793 = t795;
        if q793 >= 0 {
            let mut r797: i32 = q793;
            let sa801 = self.ast_checkpoint();
            let mut k798: i32 = 0;
            loop {
                let sv800 = self.ast_checkpoint();
                let mut q802: i32 = r797;
                let sv803 = self.ast_checkpoint();
                let t804 = self.r_joik_ek(s, q802);
                q802 = t804;
                if q802 >= 0 {
                    let t805 = self.r_sumti_3(s, q802);
                    q802 = t805;
                }
                if q802 < 0 { self.ast_restore(sv803); }
                let n799 = q802;
                if n799 < 0 || n799 == r797 { self.ast_restore(sv800); break; }
                r797 = n799; k798 += 1;
            }
            let t796 = r797;
            q793 = t796;
        }
        if q793 < 0 { self.ast_restore(sv794); }
        let res = q793;
        if res > self.max_pos { self.max_pos = res; }
        res
    }
    #[inline(always)]
    fn r_sumti_3(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_guard {
            let sid = self.classify_selmao(s, pos).0;
            if !mask128_has(0x978C200C2A105104u64, 0x01B45A0608900901u64, sid) { return -1; }
        }
        if !self.enter_recursive_rule() { return -1; }
        let res = self.r_sumti_3_impl(s, pos);
        self.recursion_depth -= 1;
        res
    }
    #[inline]
    fn r_sumti_3_impl(&mut self, s: &[u8], pos: i32) -> i32 {
        let mut q806: i32 = pos;
        let sv807 = self.ast_checkpoint();
        let t808 = self.r_sumti_4(s, q806);
        q806 = t808;
        if q806 >= 0 {
            let mut r810: i32 = q806;
            let sv813 = self.ast_checkpoint();
            let mut q814: i32 = r810;
            let sv815 = self.ast_checkpoint();
            let t816 = self.r_joik_ek(s, q814);
            q814 = t816;
            if q814 >= 0 {
                let mut r818: i32 = q814;
                let sv821 = self.ast_checkpoint();
                let n820 = self.r_stag(s, r818);
                if n820 < 0 { self.ast_restore(sv821); }
                let t817 = if n820 >= 0 { n820 } else { r818 };
                q814 = t817;
            }
            if q814 >= 0 {
                let t822 = self.r_BO_clause(s, q814);
                q814 = t822;
            }
            if q814 >= 0 {
                let mut r824: i32 = q814;
                let sa828 = self.ast_checkpoint();
                let mut k825: i32 = 0;
                loop {
                    let sv827 = self.ast_checkpoint();
                    let n826 = self.r_free(s, r824);
                    if n826 < 0 || n826 == r824 { self.ast_restore(sv827); break; }
                    r824 = n826; k825 += 1;
                }
                let t823 = r824;
                q814 = t823;
            }
            if q814 >= 0 {
                let t829 = self.r_sumti_3(s, q814);
                q814 = t829;
            }
            if q814 < 0 { self.ast_restore(sv815); }
            let n812 = q814;
            if n812 < 0 { self.ast_restore(sv813); }
            let t809 = if n812 >= 0 { n812 } else { r810 };
            q806 = t809;
        }
        if q806 < 0 { self.ast_restore(sv807); }
        let res = q806;
        if res > self.max_pos { self.max_pos = res; }
        res
    }
    #[inline(always)]
    fn r_sumti_4(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_guard {
            let sid = self.classify_selmao(s, pos).0;
            if !mask128_has(0x978C200C2A105104u64, 0x01B45A0608900901u64, sid) { return -1; }
        }
        if !self.enter_recursive_rule() { return -1; }
        let res = self.r_sumti_4_impl(s, pos);
        self.recursion_depth -= 1;
        res
    }
    #[inline]
    fn r_sumti_4_impl(&mut self, s: &[u8], pos: i32) -> i32 {
        let mut res: i32 = -1;
        let sv831 = self.ast_checkpoint();
        let a830 = self.r_sumti_5(s, pos);
        if a830 < 0 { self.ast_restore(sv831); }
        res = a830;
        if res < 0 {
            let sv833 = self.ast_checkpoint();
            let mut q834: i32 = pos;
            let sv835 = self.ast_checkpoint();
            let t836 = self.r_gek(s, q834);
            q834 = t836;
            if q834 >= 0 {
                let t837 = self.r_sumti(s, q834);
                q834 = t837;
            }
            if q834 >= 0 {
                let t838 = self.r_gik(s, q834);
                q834 = t838;
            }
            if q834 >= 0 {
                let t839 = self.r_sumti_4(s, q834);
                q834 = t839;
            }
            if q834 < 0 { self.ast_restore(sv835); }
            let a832 = q834;
            if a832 < 0 { self.ast_restore(sv833); }
            res = a832;
        }
        if res > self.max_pos { self.max_pos = res; }
        res
    }
    #[inline]
    fn r_sumti_5(&mut self, s: &[u8], pos: i32) -> i32 {
        let mut res: i32 = -1;
        let sv841 = self.ast_checkpoint();
        let mut q842: i32 = pos;
        let sv843 = self.ast_checkpoint();
        let mut r845: i32 = q842;
        let sv848 = self.ast_checkpoint();
        let n847 = self.r_quantifier(s, r845);
        if n847 < 0 { self.ast_restore(sv848); }
        let t844 = if n847 >= 0 { n847 } else { r845 };
        q842 = t844;
        if q842 >= 0 {
            let t849 = self.r_sumti_6(s, q842);
            q842 = t849;
        }
        if q842 >= 0 {
            let mut r851: i32 = q842;
            let sv854 = self.ast_checkpoint();
            let n853 = self.r_relative_clauses(s, r851);
            if n853 < 0 { self.ast_restore(sv854); }
            let t850 = if n853 >= 0 { n853 } else { r851 };
            q842 = t850;
        }
        if q842 < 0 { self.ast_restore(sv843); }
        let a840 = q842;
        if a840 < 0 { self.ast_restore(sv841); }
        res = a840;
        if res < 0 {
            let sv856 = self.ast_checkpoint();
            let mut q857: i32 = pos;
            let sv858 = self.ast_checkpoint();
            let t859 = self.r_quantifier(s, q857);
            q857 = t859;
            if q857 >= 0 {
                let t860 = self.r_selbri(s, q857);
                q857 = t860;
            }
            if q857 >= 0 {
                let mut r862: i32 = q857;
                let sv865 = self.ast_checkpoint();
                let n864 = self.r_KU_elidable(s, r862);
                if n864 < 0 { self.ast_restore(sv865); }
                let t861 = if n864 >= 0 { n864 } else { r862 };
                q857 = t861;
            }
            if q857 >= 0 {
                let mut r867: i32 = q857;
                let sa871 = self.ast_checkpoint();
                let mut k868: i32 = 0;
                loop {
                    let sv870 = self.ast_checkpoint();
                    let n869 = self.r_free(s, r867);
                    if n869 < 0 || n869 == r867 { self.ast_restore(sv870); break; }
                    r867 = n869; k868 += 1;
                }
                let t866 = r867;
                q857 = t866;
            }
            if q857 >= 0 {
                let mut r873: i32 = q857;
                let sv876 = self.ast_checkpoint();
                let n875 = self.r_relative_clauses(s, r873);
                if n875 < 0 { self.ast_restore(sv876); }
                let t872 = if n875 >= 0 { n875 } else { r873 };
                q857 = t872;
            }
            if q857 < 0 { self.ast_restore(sv858); }
            let a855 = q857;
            if a855 < 0 { self.ast_restore(sv856); }
            res = a855;
        }
        if res > self.max_pos { self.max_pos = res; }
        res
    }
    #[inline(always)]
    fn r_sumti_6(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_guard {
            let sid = self.classify_selmao(s, pos).0;
            if !mask128_has(0x9788000000001000u64, 0x0180000400000801u64, sid) { return -1; }
        }
        if !self.enter_recursive_rule() { return -1; }
        let res = self.r_sumti_6_impl(s, pos);
        self.recursion_depth -= 1;
        res
    }
    fn r_sumti_6_impl(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 268);
        let memo_key = self.memo_key(pos, 268);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let ast_mark = self.ast_checkpoint();
        if self.ast_mode { self.ast_push_enter(170, pos); }
        let mut res: i32 = -1;
        let sv878 = self.ast_checkpoint();
        let mut q879: i32 = pos;
        let sv880 = self.ast_checkpoint();
        let t881 = self.r_ZO_clause(s, q879);
        q879 = t881;
        if q879 >= 0 {
            let mut r883: i32 = q879;
            let sa887 = self.ast_checkpoint();
            let mut k884: i32 = 0;
            loop {
                let sv886 = self.ast_checkpoint();
                let n885 = self.r_free(s, r883);
                if n885 < 0 || n885 == r883 { self.ast_restore(sv886); break; }
                r883 = n885; k884 += 1;
            }
            let t882 = r883;
            q879 = t882;
        }
        if q879 < 0 { self.ast_restore(sv880); }
        let a877 = q879;
        if a877 < 0 { self.ast_restore(sv878); }
        res = a877;
        if res < 0 {
            let sv889 = self.ast_checkpoint();
            let mut q890: i32 = pos;
            let sv891 = self.ast_checkpoint();
            let t892 = self.r_ZOI_clause(s, q890);
            q890 = t892;
            if q890 >= 0 {
                let mut r894: i32 = q890;
                let sa898 = self.ast_checkpoint();
                let mut k895: i32 = 0;
                loop {
                    let sv897 = self.ast_checkpoint();
                    let n896 = self.r_free(s, r894);
                    if n896 < 0 || n896 == r894 { self.ast_restore(sv897); break; }
                    r894 = n896; k895 += 1;
                }
                let t893 = r894;
                q890 = t893;
            }
            if q890 < 0 { self.ast_restore(sv891); }
            let a888 = q890;
            if a888 < 0 { self.ast_restore(sv889); }
            res = a888;
        }
        if res < 0 {
            let sv900 = self.ast_checkpoint();
            let mut q901: i32 = pos;
            let sv902 = self.ast_checkpoint();
            let t903 = self.r_LOhU_clause(s, q901);
            q901 = t903;
            if q901 >= 0 {
                let mut r905: i32 = q901;
                let sa909 = self.ast_checkpoint();
                let mut k906: i32 = 0;
                loop {
                    let sv908 = self.ast_checkpoint();
                    let n907 = self.r_free(s, r905);
                    if n907 < 0 || n907 == r905 { self.ast_restore(sv908); break; }
                    r905 = n907; k906 += 1;
                }
                let t904 = r905;
                q901 = t904;
            }
            if q901 < 0 { self.ast_restore(sv902); }
            let a899 = q901;
            if a899 < 0 { self.ast_restore(sv900); }
            res = a899;
        }
        if res < 0 {
            let sv911 = self.ast_checkpoint();
            let mut q912: i32 = pos;
            let sv913 = self.ast_checkpoint();
            let t914 = self.r_lerfu_string(s, q912);
            q912 = t914;
            if q912 >= 0 {
                let sv917 = self.ast_checkpoint();
                let sm918 = self.ast_mode;
                self.ast_mode = false;
                let l916 = self.r_MOI_clause(s, q912);
                self.ast_mode = sm918;
                self.ast_restore(sv917);
                let t915 = if l916 < 0 { q912 } else { -1 };
                q912 = t915;
            }
            if q912 >= 0 {
                let mut r920: i32 = q912;
                let sv923 = self.ast_checkpoint();
                let n922 = self.r_BOI_elidable(s, r920);
                if n922 < 0 { self.ast_restore(sv923); }
                let t919 = if n922 >= 0 { n922 } else { r920 };
                q912 = t919;
            }
            if q912 >= 0 {
                let mut r925: i32 = q912;
                let sa929 = self.ast_checkpoint();
                let mut k926: i32 = 0;
                loop {
                    let sv928 = self.ast_checkpoint();
                    let n927 = self.r_free(s, r925);
                    if n927 < 0 || n927 == r925 { self.ast_restore(sv928); break; }
                    r925 = n927; k926 += 1;
                }
                let t924 = r925;
                q912 = t924;
            }
            if q912 < 0 { self.ast_restore(sv913); }
            let a910 = q912;
            if a910 < 0 { self.ast_restore(sv911); }
            res = a910;
        }
        if res < 0 {
            let sv931 = self.ast_checkpoint();
            let mut q932: i32 = pos;
            let sv933 = self.ast_checkpoint();
            let t934 = self.r_LU_clause(s, q932);
            q932 = t934;
            if q932 >= 0 {
                let t935 = self.r_text(s, q932);
                q932 = t935;
            }
            if q932 >= 0 {
                let mut r937: i32 = q932;
                let sv940 = self.ast_checkpoint();
                let n939 = self.r_LIhU_elidable(s, r937);
                if n939 < 0 { self.ast_restore(sv940); }
                let t936 = if n939 >= 0 { n939 } else { r937 };
                q932 = t936;
            }
            if q932 >= 0 {
                let mut r942: i32 = q932;
                let sa946 = self.ast_checkpoint();
                let mut k943: i32 = 0;
                loop {
                    let sv945 = self.ast_checkpoint();
                    let n944 = self.r_free(s, r942);
                    if n944 < 0 || n944 == r942 { self.ast_restore(sv945); break; }
                    r942 = n944; k943 += 1;
                }
                let t941 = r942;
                q932 = t941;
            }
            if q932 < 0 { self.ast_restore(sv933); }
            let a930 = q932;
            if a930 < 0 { self.ast_restore(sv931); }
            res = a930;
        }
        if res < 0 {
            let sv948 = self.ast_checkpoint();
            let mut q949: i32 = pos;
            let sv950 = self.ast_checkpoint();
            let mut t951: i32 = -1;
            let sv953 = self.ast_checkpoint();
            let mut q954: i32 = q949;
            let sv955 = self.ast_checkpoint();
            let t956 = self.r_LAhE_clause(s, q954);
            q954 = t956;
            if q954 >= 0 {
                let mut r958: i32 = q954;
                let sa962 = self.ast_checkpoint();
                let mut k959: i32 = 0;
                loop {
                    let sv961 = self.ast_checkpoint();
                    let n960 = self.r_free(s, r958);
                    if n960 < 0 || n960 == r958 { self.ast_restore(sv961); break; }
                    r958 = n960; k959 += 1;
                }
                let t957 = r958;
                q954 = t957;
            }
            if q954 < 0 { self.ast_restore(sv955); }
            let a952 = q954;
            if a952 < 0 { self.ast_restore(sv953); }
            t951 = a952;
            if t951 < 0 {
                let sv964 = self.ast_checkpoint();
                let mut q965: i32 = q949;
                let sv966 = self.ast_checkpoint();
                let t967 = self.r_NAhE_clause(s, q965);
                q965 = t967;
                if q965 >= 0 {
                    let t968 = self.r_BO_clause(s, q965);
                    q965 = t968;
                }
                if q965 >= 0 {
                    let mut r970: i32 = q965;
                    let sa974 = self.ast_checkpoint();
                    let mut k971: i32 = 0;
                    loop {
                        let sv973 = self.ast_checkpoint();
                        let n972 = self.r_free(s, r970);
                        if n972 < 0 || n972 == r970 { self.ast_restore(sv973); break; }
                        r970 = n972; k971 += 1;
                    }
                    let t969 = r970;
                    q965 = t969;
                }
                if q965 < 0 { self.ast_restore(sv966); }
                let a963 = q965;
                if a963 < 0 { self.ast_restore(sv964); }
                t951 = a963;
            }
            q949 = t951;
            if q949 >= 0 {
                let mut r976: i32 = q949;
                let sv979 = self.ast_checkpoint();
                let n978 = self.r_relative_clauses(s, r976);
                if n978 < 0 { self.ast_restore(sv979); }
                let t975 = if n978 >= 0 { n978 } else { r976 };
                q949 = t975;
            }
            if q949 >= 0 {
                let t980 = self.r_sumti(s, q949);
                q949 = t980;
            }
            if q949 >= 0 {
                let mut r982: i32 = q949;
                let sv985 = self.ast_checkpoint();
                let n984 = self.r_LUhU_elidable(s, r982);
                if n984 < 0 { self.ast_restore(sv985); }
                let t981 = if n984 >= 0 { n984 } else { r982 };
                q949 = t981;
            }
            if q949 >= 0 {
                let mut r987: i32 = q949;
                let sa991 = self.ast_checkpoint();
                let mut k988: i32 = 0;
                loop {
                    let sv990 = self.ast_checkpoint();
                    let n989 = self.r_free(s, r987);
                    if n989 < 0 || n989 == r987 { self.ast_restore(sv990); break; }
                    r987 = n989; k988 += 1;
                }
                let t986 = r987;
                q949 = t986;
            }
            if q949 < 0 { self.ast_restore(sv950); }
            let a947 = q949;
            if a947 < 0 { self.ast_restore(sv948); }
            res = a947;
        }
        if res < 0 {
            let sv993 = self.ast_checkpoint();
            let mut q994: i32 = pos;
            let sv995 = self.ast_checkpoint();
            let t996 = self.r_KOhA_clause(s, q994);
            q994 = t996;
            if q994 >= 0 {
                let mut r998: i32 = q994;
                let sa1002 = self.ast_checkpoint();
                let mut k999: i32 = 0;
                loop {
                    let sv1001 = self.ast_checkpoint();
                    let n1000 = self.r_free(s, r998);
                    if n1000 < 0 || n1000 == r998 { self.ast_restore(sv1001); break; }
                    r998 = n1000; k999 += 1;
                }
                let t997 = r998;
                q994 = t997;
            }
            if q994 < 0 { self.ast_restore(sv995); }
            let a992 = q994;
            if a992 < 0 { self.ast_restore(sv993); }
            res = a992;
        }
        if res < 0 {
            let sv1004 = self.ast_checkpoint();
            let mut q1005: i32 = pos;
            let sv1006 = self.ast_checkpoint();
            let t1007 = self.r_LA_clause(s, q1005);
            q1005 = t1007;
            if q1005 >= 0 {
                let mut r1009: i32 = q1005;
                let sa1013 = self.ast_checkpoint();
                let mut k1010: i32 = 0;
                loop {
                    let sv1012 = self.ast_checkpoint();
                    let n1011 = self.r_free(s, r1009);
                    if n1011 < 0 || n1011 == r1009 { self.ast_restore(sv1012); break; }
                    r1009 = n1011; k1010 += 1;
                }
                let t1008 = r1009;
                q1005 = t1008;
            }
            if q1005 >= 0 {
                let mut r1015: i32 = q1005;
                let sv1018 = self.ast_checkpoint();
                let n1017 = self.r_relative_clauses(s, r1015);
                if n1017 < 0 { self.ast_restore(sv1018); }
                let t1014 = if n1017 >= 0 { n1017 } else { r1015 };
                q1005 = t1014;
            }
            if q1005 >= 0 {
                let mut r1020: i32 = q1005;
                let sa1024 = self.ast_checkpoint();
                let mut k1021: i32 = 0;
                loop {
                    let sv1023 = self.ast_checkpoint();
                    let n1022 = self.r_CMENE_clause(s, r1020);
                    if n1022 < 0 || n1022 == r1020 { self.ast_restore(sv1023); break; }
                    r1020 = n1022; k1021 += 1;
                }
                if k1021 < 1 { self.ast_restore(sa1024); }
                let t1019 = if k1021 >= 1 { r1020 } else { -1 };
                q1005 = t1019;
            }
            if q1005 >= 0 {
                let mut r1026: i32 = q1005;
                let sa1030 = self.ast_checkpoint();
                let mut k1027: i32 = 0;
                loop {
                    let sv1029 = self.ast_checkpoint();
                    let n1028 = self.r_free(s, r1026);
                    if n1028 < 0 || n1028 == r1026 { self.ast_restore(sv1029); break; }
                    r1026 = n1028; k1027 += 1;
                }
                let t1025 = r1026;
                q1005 = t1025;
            }
            if q1005 < 0 { self.ast_restore(sv1006); }
            let a1003 = q1005;
            if a1003 < 0 { self.ast_restore(sv1004); }
            res = a1003;
        }
        if res < 0 {
            let sv1032 = self.ast_checkpoint();
            let mut q1033: i32 = pos;
            let sv1034 = self.ast_checkpoint();
            let mut t1035: i32 = -1;
            let sv1037 = self.ast_checkpoint();
            let a1036 = self.r_LA_clause(s, q1033);
            if a1036 < 0 { self.ast_restore(sv1037); }
            t1035 = a1036;
            if t1035 < 0 {
                let sv1039 = self.ast_checkpoint();
                let a1038 = self.r_LE_clause(s, q1033);
                if a1038 < 0 { self.ast_restore(sv1039); }
                t1035 = a1038;
            }
            q1033 = t1035;
            if q1033 >= 0 {
                let mut r1041: i32 = q1033;
                let sa1045 = self.ast_checkpoint();
                let mut k1042: i32 = 0;
                loop {
                    let sv1044 = self.ast_checkpoint();
                    let n1043 = self.r_free(s, r1041);
                    if n1043 < 0 || n1043 == r1041 { self.ast_restore(sv1044); break; }
                    r1041 = n1043; k1042 += 1;
                }
                let t1040 = r1041;
                q1033 = t1040;
            }
            if q1033 >= 0 {
                let t1046 = self.r_sumti_tail(s, q1033);
                q1033 = t1046;
            }
            if q1033 >= 0 {
                let mut r1048: i32 = q1033;
                let sv1051 = self.ast_checkpoint();
                let n1050 = self.r_KU_elidable(s, r1048);
                if n1050 < 0 { self.ast_restore(sv1051); }
                let t1047 = if n1050 >= 0 { n1050 } else { r1048 };
                q1033 = t1047;
            }
            if q1033 >= 0 {
                let mut r1053: i32 = q1033;
                let sa1057 = self.ast_checkpoint();
                let mut k1054: i32 = 0;
                loop {
                    let sv1056 = self.ast_checkpoint();
                    let n1055 = self.r_free(s, r1053);
                    if n1055 < 0 || n1055 == r1053 { self.ast_restore(sv1056); break; }
                    r1053 = n1055; k1054 += 1;
                }
                let t1052 = r1053;
                q1033 = t1052;
            }
            if q1033 < 0 { self.ast_restore(sv1034); }
            let a1031 = q1033;
            if a1031 < 0 { self.ast_restore(sv1032); }
            res = a1031;
        }
        if res < 0 {
            let sv1059 = self.ast_checkpoint();
            let mut q1060: i32 = pos;
            let sv1061 = self.ast_checkpoint();
            let t1062 = self.r_LI_clause(s, q1060);
            q1060 = t1062;
            if q1060 >= 0 {
                let mut r1064: i32 = q1060;
                let sa1068 = self.ast_checkpoint();
                let mut k1065: i32 = 0;
                loop {
                    let sv1067 = self.ast_checkpoint();
                    let n1066 = self.r_free(s, r1064);
                    if n1066 < 0 || n1066 == r1064 { self.ast_restore(sv1067); break; }
                    r1064 = n1066; k1065 += 1;
                }
                let t1063 = r1064;
                q1060 = t1063;
            }
            if q1060 >= 0 {
                let t1069 = self.r_mex(s, q1060);
                q1060 = t1069;
            }
            if q1060 >= 0 {
                let mut r1071: i32 = q1060;
                let sv1074 = self.ast_checkpoint();
                let n1073 = self.r_LOhO_elidable(s, r1071);
                if n1073 < 0 { self.ast_restore(sv1074); }
                let t1070 = if n1073 >= 0 { n1073 } else { r1071 };
                q1060 = t1070;
            }
            if q1060 >= 0 {
                let mut r1076: i32 = q1060;
                let sa1080 = self.ast_checkpoint();
                let mut k1077: i32 = 0;
                loop {
                    let sv1079 = self.ast_checkpoint();
                    let n1078 = self.r_free(s, r1076);
                    if n1078 < 0 || n1078 == r1076 { self.ast_restore(sv1079); break; }
                    r1076 = n1078; k1077 += 1;
                }
                let t1075 = r1076;
                q1060 = t1075;
            }
            if q1060 < 0 { self.ast_restore(sv1061); }
            let a1058 = q1060;
            if a1058 < 0 { self.ast_restore(sv1059); }
            res = a1058;
        }
        if self.ast_mode {
            if res >= 0 { self.ast_push_exit(170, res); } else { self.ast_restore(ast_mark); }
        }
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    fn r_sumti_tail(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 269);
        let memo_key = self.memo_key(pos, 269);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let ast_mark = self.ast_checkpoint();
        if self.ast_mode { self.ast_push_enter(171, pos); }
        let mut res: i32 = -1;
        let sv1082 = self.ast_checkpoint();
        let mut q1083: i32 = pos;
        let sv1084 = self.ast_checkpoint();
        let mut r1086: i32 = q1083;
        let sv1089 = self.ast_checkpoint();
        let mut q1090: i32 = r1086;
        let sv1091 = self.ast_checkpoint();
        let t1092 = self.r_sumti_6(s, q1090);
        q1090 = t1092;
        if q1090 >= 0 {
            let mut r1094: i32 = q1090;
            let sv1097 = self.ast_checkpoint();
            let n1096 = self.r_relative_clauses(s, r1094);
            if n1096 < 0 { self.ast_restore(sv1097); }
            let t1093 = if n1096 >= 0 { n1096 } else { r1094 };
            q1090 = t1093;
        }
        if q1090 < 0 { self.ast_restore(sv1091); }
        let n1088 = q1090;
        if n1088 < 0 { self.ast_restore(sv1089); }
        let t1085 = if n1088 >= 0 { n1088 } else { r1086 };
        q1083 = t1085;
        if q1083 >= 0 {
            let t1098 = self.r_sumti_tail_1(s, q1083);
            q1083 = t1098;
        }
        if q1083 < 0 { self.ast_restore(sv1084); }
        let a1081 = q1083;
        if a1081 < 0 { self.ast_restore(sv1082); }
        res = a1081;
        if res < 0 {
            let sv1100 = self.ast_checkpoint();
            let mut q1101: i32 = pos;
            let sv1102 = self.ast_checkpoint();
            let t1103 = self.r_relative_clauses(s, q1101);
            q1101 = t1103;
            if q1101 >= 0 {
                let t1104 = self.r_sumti_tail_1(s, q1101);
                q1101 = t1104;
            }
            if q1101 < 0 { self.ast_restore(sv1102); }
            let a1099 = q1101;
            if a1099 < 0 { self.ast_restore(sv1100); }
            res = a1099;
        }
        if self.ast_mode {
            if res >= 0 { self.ast_push_exit(171, res); } else { self.ast_restore(ast_mark); }
        }
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline]
    fn r_sumti_tail_1(&mut self, s: &[u8], pos: i32) -> i32 {
        let mut res: i32 = -1;
        let sv1106 = self.ast_checkpoint();
        let mut q1107: i32 = pos;
        let sv1108 = self.ast_checkpoint();
        let t1109 = self.r_selbri(s, q1107);
        q1107 = t1109;
        if q1107 >= 0 {
            let mut r1111: i32 = q1107;
            let sv1114 = self.ast_checkpoint();
            let n1113 = self.r_relative_clauses(s, r1111);
            if n1113 < 0 { self.ast_restore(sv1114); }
            let t1110 = if n1113 >= 0 { n1113 } else { r1111 };
            q1107 = t1110;
        }
        if q1107 < 0 { self.ast_restore(sv1108); }
        let a1105 = q1107;
        if a1105 < 0 { self.ast_restore(sv1106); }
        res = a1105;
        if res < 0 {
            let sv1116 = self.ast_checkpoint();
            let mut q1117: i32 = pos;
            let sv1118 = self.ast_checkpoint();
            let t1119 = self.r_quantifier(s, q1117);
            q1117 = t1119;
            if q1117 >= 0 {
                let t1120 = self.r_selbri(s, q1117);
                q1117 = t1120;
            }
            if q1117 >= 0 {
                let mut r1122: i32 = q1117;
                let sv1125 = self.ast_checkpoint();
                let n1124 = self.r_relative_clauses(s, r1122);
                if n1124 < 0 { self.ast_restore(sv1125); }
                let t1121 = if n1124 >= 0 { n1124 } else { r1122 };
                q1117 = t1121;
            }
            if q1117 < 0 { self.ast_restore(sv1118); }
            let a1115 = q1117;
            if a1115 < 0 { self.ast_restore(sv1116); }
            res = a1115;
        }
        if res < 0 {
            let sv1127 = self.ast_checkpoint();
            let mut q1128: i32 = pos;
            let sv1129 = self.ast_checkpoint();
            let t1130 = self.r_quantifier(s, q1128);
            q1128 = t1130;
            if q1128 >= 0 {
                let t1131 = self.r_sumti(s, q1128);
                q1128 = t1131;
            }
            if q1128 < 0 { self.ast_restore(sv1129); }
            let a1126 = q1128;
            if a1126 < 0 { self.ast_restore(sv1127); }
            res = a1126;
        }
        if res > self.max_pos { self.max_pos = res; }
        res
    }
    #[inline(always)]
    fn r_relative_clauses(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_guard {
            let sid = self.classify_selmao(s, pos).0;
            if !mask128_has(0x0000008000000000u64, 0x0000000000008000u64, sid) { return -1; }
        }
        self.r_relative_clauses_fslow(s, pos)
    }
    #[inline(never)]
    fn r_relative_clauses_fslow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 222);
        let memo_key = self.memo_key(pos, 222);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let ast_mark = self.ast_checkpoint();
        if self.ast_mode { self.ast_push_enter(158, pos); }
        let mut q1132: i32 = pos;
        let sv1133 = self.ast_checkpoint();
        let t1134 = self.r_relative_clause(s, q1132);
        q1132 = t1134;
        if q1132 >= 0 {
            let mut r1136: i32 = q1132;
            let sa1140 = self.ast_checkpoint();
            let mut k1137: i32 = 0;
            loop {
                let sv1139 = self.ast_checkpoint();
                let mut q1141: i32 = r1136;
                let sv1142 = self.ast_checkpoint();
                let t1143 = self.r_ZIhE_clause(s, q1141);
                q1141 = t1143;
                if q1141 >= 0 {
                    let mut r1145: i32 = q1141;
                    let sa1149 = self.ast_checkpoint();
                    let mut k1146: i32 = 0;
                    loop {
                        let sv1148 = self.ast_checkpoint();
                        let n1147 = self.r_free(s, r1145);
                        if n1147 < 0 || n1147 == r1145 { self.ast_restore(sv1148); break; }
                        r1145 = n1147; k1146 += 1;
                    }
                    let t1144 = r1145;
                    q1141 = t1144;
                }
                if q1141 >= 0 {
                    let t1150 = self.r_relative_clause(s, q1141);
                    q1141 = t1150;
                }
                if q1141 < 0 { self.ast_restore(sv1142); }
                let n1138 = q1141;
                if n1138 < 0 || n1138 == r1136 { self.ast_restore(sv1139); break; }
                r1136 = n1138; k1137 += 1;
            }
            let t1135 = r1136;
            q1132 = t1135;
        }
        if q1132 < 0 { self.ast_restore(sv1133); }
        let res = q1132;
        if self.ast_mode {
            if res >= 0 { self.ast_push_exit(158, res); } else { self.ast_restore(ast_mark); }
        }
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_relative_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_guard {
            let sid = self.classify_selmao(s, pos).0;
            if !mask128_has(0x0000008000000000u64, 0x0000000000008000u64, sid) { return -1; }
        }
        self.r_relative_clause_fslow(s, pos)
    }
    #[inline(never)]
    fn r_relative_clause_fslow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 221);
        let memo_key = self.memo_key(pos, 221);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let ast_mark = self.ast_checkpoint();
        if self.ast_mode { self.ast_push_enter(157, pos); }
        let mut res: i32 = -1;
        let sv1152 = self.ast_checkpoint();
        let mut q1153: i32 = pos;
        let sv1154 = self.ast_checkpoint();
        let t1155 = self.r_GOI_clause(s, q1153);
        q1153 = t1155;
        if q1153 >= 0 {
            let mut r1157: i32 = q1153;
            let sa1161 = self.ast_checkpoint();
            let mut k1158: i32 = 0;
            loop {
                let sv1160 = self.ast_checkpoint();
                let n1159 = self.r_free(s, r1157);
                if n1159 < 0 || n1159 == r1157 { self.ast_restore(sv1160); break; }
                r1157 = n1159; k1158 += 1;
            }
            let t1156 = r1157;
            q1153 = t1156;
        }
        if q1153 >= 0 {
            let t1162 = self.r_term(s, q1153);
            q1153 = t1162;
        }
        if q1153 >= 0 {
            let mut r1164: i32 = q1153;
            let sv1167 = self.ast_checkpoint();
            let n1166 = self.r_GEhU_elidable(s, r1164);
            if n1166 < 0 { self.ast_restore(sv1167); }
            let t1163 = if n1166 >= 0 { n1166 } else { r1164 };
            q1153 = t1163;
        }
        if q1153 >= 0 {
            let mut r1169: i32 = q1153;
            let sa1173 = self.ast_checkpoint();
            let mut k1170: i32 = 0;
            loop {
                let sv1172 = self.ast_checkpoint();
                let n1171 = self.r_free(s, r1169);
                if n1171 < 0 || n1171 == r1169 { self.ast_restore(sv1172); break; }
                r1169 = n1171; k1170 += 1;
            }
            let t1168 = r1169;
            q1153 = t1168;
        }
        if q1153 < 0 { self.ast_restore(sv1154); }
        let a1151 = q1153;
        if a1151 < 0 { self.ast_restore(sv1152); }
        res = a1151;
        if res < 0 {
            let sv1175 = self.ast_checkpoint();
            let mut q1176: i32 = pos;
            let sv1177 = self.ast_checkpoint();
            let t1178 = self.r_NOI_clause(s, q1176);
            q1176 = t1178;
            if q1176 >= 0 {
                let mut r1180: i32 = q1176;
                let sa1184 = self.ast_checkpoint();
                let mut k1181: i32 = 0;
                loop {
                    let sv1183 = self.ast_checkpoint();
                    let n1182 = self.r_free(s, r1180);
                    if n1182 < 0 || n1182 == r1180 { self.ast_restore(sv1183); break; }
                    r1180 = n1182; k1181 += 1;
                }
                let t1179 = r1180;
                q1176 = t1179;
            }
            if q1176 >= 0 {
                let t1185 = self.r_subsentence(s, q1176);
                q1176 = t1185;
            }
            if q1176 >= 0 {
                let mut r1187: i32 = q1176;
                let sv1190 = self.ast_checkpoint();
                let n1189 = self.r_KUhO_elidable(s, r1187);
                if n1189 < 0 { self.ast_restore(sv1190); }
                let t1186 = if n1189 >= 0 { n1189 } else { r1187 };
                q1176 = t1186;
            }
            if q1176 >= 0 {
                let mut r1192: i32 = q1176;
                let sa1196 = self.ast_checkpoint();
                let mut k1193: i32 = 0;
                loop {
                    let sv1195 = self.ast_checkpoint();
                    let n1194 = self.r_free(s, r1192);
                    if n1194 < 0 || n1194 == r1192 { self.ast_restore(sv1195); break; }
                    r1192 = n1194; k1193 += 1;
                }
                let t1191 = r1192;
                q1176 = t1191;
            }
            if q1176 < 0 { self.ast_restore(sv1177); }
            let a1174 = q1176;
            if a1174 < 0 { self.ast_restore(sv1175); }
            res = a1174;
        }
        if self.ast_mode {
            if res >= 0 { self.ast_push_exit(157, res); } else { self.ast_restore(ast_mark); }
        }
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_selbri(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_guard {
            let sid = self.classify_selmao(s, pos).0;
            if !mask128_has(0x010493002A545005u64, 0x0036521698930B10u64, sid) { return -1; }
        }
        if !self.enter_recursive_rule() { return -1; }
        let res = self.r_selbri_impl(s, pos);
        self.recursion_depth -= 1;
        res
    }
    fn r_selbri_impl(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 227);
        let memo_key = self.memo_key(pos, 227);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let ast_mark = self.ast_checkpoint();
        if self.ast_mode { self.ast_push_enter(161, pos); }
        let mut q1197: i32 = pos;
        let sv1198 = self.ast_checkpoint();
        let mut r1200: i32 = q1197;
        let sv1203 = self.ast_checkpoint();
        let n1202 = self.r_tag(s, r1200);
        if n1202 < 0 { self.ast_restore(sv1203); }
        let t1199 = if n1202 >= 0 { n1202 } else { r1200 };
        q1197 = t1199;
        if q1197 >= 0 {
            let t1204 = self.r_selbri_1(s, q1197);
            q1197 = t1204;
        }
        if q1197 < 0 { self.ast_restore(sv1198); }
        let res = q1197;
        if self.ast_mode {
            if res >= 0 { self.ast_push_exit(161, res); } else { self.ast_restore(ast_mark); }
        }
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline]
    fn r_selbri_1(&mut self, s: &[u8], pos: i32) -> i32 {
        let mut res: i32 = -1;
        let sv1206 = self.ast_checkpoint();
        let a1205 = self.r_selbri_2(s, pos);
        if a1205 < 0 { self.ast_restore(sv1206); }
        res = a1205;
        if res < 0 {
            let sv1208 = self.ast_checkpoint();
            let mut q1209: i32 = pos;
            let sv1210 = self.ast_checkpoint();
            let t1211 = self.r_NA_clause(s, q1209);
            q1209 = t1211;
            if q1209 >= 0 {
                let mut r1213: i32 = q1209;
                let sa1217 = self.ast_checkpoint();
                let mut k1214: i32 = 0;
                loop {
                    let sv1216 = self.ast_checkpoint();
                    let n1215 = self.r_free(s, r1213);
                    if n1215 < 0 || n1215 == r1213 { self.ast_restore(sv1216); break; }
                    r1213 = n1215; k1214 += 1;
                }
                let t1212 = r1213;
                q1209 = t1212;
            }
            if q1209 >= 0 {
                let t1218 = self.r_selbri(s, q1209);
                q1209 = t1218;
            }
            if q1209 < 0 { self.ast_restore(sv1210); }
            let a1207 = q1209;
            if a1207 < 0 { self.ast_restore(sv1208); }
            res = a1207;
        }
        if res > self.max_pos { self.max_pos = res; }
        res
    }
    #[inline(always)]
    fn r_selbri_2(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_guard {
            let sid = self.classify_selmao(s, pos).0;
            if !mask128_has(0x0100930000441001u64, 0x0002001498130810u64, sid) { return -1; }
        }
        if !self.enter_recursive_rule() { return -1; }
        let res = self.r_selbri_2_impl(s, pos);
        self.recursion_depth -= 1;
        res
    }
    #[inline]
    fn r_selbri_2_impl(&mut self, s: &[u8], pos: i32) -> i32 {
        let mut q1219: i32 = pos;
        let sv1220 = self.ast_checkpoint();
        let t1221 = self.r_selbri_3(s, q1219);
        q1219 = t1221;
        if q1219 >= 0 {
            let mut r1223: i32 = q1219;
            let sv1226 = self.ast_checkpoint();
            let mut q1227: i32 = r1223;
            let sv1228 = self.ast_checkpoint();
            let t1229 = self.r_CO_clause(s, q1227);
            q1227 = t1229;
            if q1227 >= 0 {
                let mut r1231: i32 = q1227;
                let sa1235 = self.ast_checkpoint();
                let mut k1232: i32 = 0;
                loop {
                    let sv1234 = self.ast_checkpoint();
                    let n1233 = self.r_free(s, r1231);
                    if n1233 < 0 || n1233 == r1231 { self.ast_restore(sv1234); break; }
                    r1231 = n1233; k1232 += 1;
                }
                let t1230 = r1231;
                q1227 = t1230;
            }
            if q1227 >= 0 {
                let t1236 = self.r_selbri_2(s, q1227);
                q1227 = t1236;
            }
            if q1227 < 0 { self.ast_restore(sv1228); }
            let n1225 = q1227;
            if n1225 < 0 { self.ast_restore(sv1226); }
            let t1222 = if n1225 >= 0 { n1225 } else { r1223 };
            q1219 = t1222;
        }
        if q1219 < 0 { self.ast_restore(sv1220); }
        let res = q1219;
        if res > self.max_pos { self.max_pos = res; }
        res
    }
    #[inline(always)]
    fn r_selbri_3(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_guard {
            let sid = self.classify_selmao(s, pos).0;
            if !mask128_has(0x0100930000441001u64, 0x0002001498130810u64, sid) { return -1; }
        }
        if !self.enter_recursive_rule() { return -1; }
        let res = self.r_selbri_3_impl(s, pos);
        self.recursion_depth -= 1;
        res
    }
    #[inline]
    fn r_selbri_3_impl(&mut self, s: &[u8], pos: i32) -> i32 {
        let mut r1237: i32 = pos;
        let sa1241 = self.ast_checkpoint();
        let mut k1238: i32 = 0;
        loop {
            let sv1240 = self.ast_checkpoint();
            let n1239 = self.r_selbri_4(s, r1237);
            if n1239 < 0 || n1239 == r1237 { self.ast_restore(sv1240); break; }
            r1237 = n1239; k1238 += 1;
        }
        if k1238 < 1 { self.ast_restore(sa1241); }
        let res = if k1238 >= 1 { r1237 } else { -1 };
        if res > self.max_pos { self.max_pos = res; }
        res
    }
    #[inline]
    fn r_selbri_4(&mut self, s: &[u8], pos: i32) -> i32 {
        let mut q1242: i32 = pos;
        let sv1243 = self.ast_checkpoint();
        let t1244 = self.r_selbri_5(s, q1242);
        q1242 = t1244;
        if q1242 >= 0 {
            let mut r1246: i32 = q1242;
            let sa1250 = self.ast_checkpoint();
            let mut k1247: i32 = 0;
            loop {
                let sv1249 = self.ast_checkpoint();
                let mut n1248: i32 = -1;
                let sv1252 = self.ast_checkpoint();
                let mut q1253: i32 = r1246;
                let sv1254 = self.ast_checkpoint();
                let t1255 = self.r_joik_jek(s, q1253);
                q1253 = t1255;
                if q1253 >= 0 {
                    let t1256 = self.r_selbri_5(s, q1253);
                    q1253 = t1256;
                }
                if q1253 < 0 { self.ast_restore(sv1254); }
                let a1251 = q1253;
                if a1251 < 0 { self.ast_restore(sv1252); }
                n1248 = a1251;
                if n1248 < 0 {
                    let sv1258 = self.ast_checkpoint();
                    let mut q1259: i32 = r1246;
                    let sv1260 = self.ast_checkpoint();
                    let t1261 = self.r_joik(s, q1259);
                    q1259 = t1261;
                    if q1259 >= 0 {
                        let mut r1263: i32 = q1259;
                        let sv1266 = self.ast_checkpoint();
                        let n1265 = self.r_stag(s, r1263);
                        if n1265 < 0 { self.ast_restore(sv1266); }
                        let t1262 = if n1265 >= 0 { n1265 } else { r1263 };
                        q1259 = t1262;
                    }
                    if q1259 >= 0 {
                        let t1267 = self.r_KE_clause(s, q1259);
                        q1259 = t1267;
                    }
                    if q1259 >= 0 {
                        let mut r1269: i32 = q1259;
                        let sa1273 = self.ast_checkpoint();
                        let mut k1270: i32 = 0;
                        loop {
                            let sv1272 = self.ast_checkpoint();
                            let n1271 = self.r_free(s, r1269);
                            if n1271 < 0 || n1271 == r1269 { self.ast_restore(sv1272); break; }
                            r1269 = n1271; k1270 += 1;
                        }
                        let t1268 = r1269;
                        q1259 = t1268;
                    }
                    if q1259 >= 0 {
                        let t1274 = self.r_selbri_3(s, q1259);
                        q1259 = t1274;
                    }
                    if q1259 >= 0 {
                        let mut r1276: i32 = q1259;
                        let sv1279 = self.ast_checkpoint();
                        let n1278 = self.r_KEhE_elidable(s, r1276);
                        if n1278 < 0 { self.ast_restore(sv1279); }
                        let t1275 = if n1278 >= 0 { n1278 } else { r1276 };
                        q1259 = t1275;
                    }
                    if q1259 >= 0 {
                        let mut r1281: i32 = q1259;
                        let sa1285 = self.ast_checkpoint();
                        let mut k1282: i32 = 0;
                        loop {
                            let sv1284 = self.ast_checkpoint();
                            let n1283 = self.r_free(s, r1281);
                            if n1283 < 0 || n1283 == r1281 { self.ast_restore(sv1284); break; }
                            r1281 = n1283; k1282 += 1;
                        }
                        let t1280 = r1281;
                        q1259 = t1280;
                    }
                    if q1259 < 0 { self.ast_restore(sv1260); }
                    let a1257 = q1259;
                    if a1257 < 0 { self.ast_restore(sv1258); }
                    n1248 = a1257;
                }
                if n1248 < 0 || n1248 == r1246 { self.ast_restore(sv1249); break; }
                r1246 = n1248; k1247 += 1;
            }
            let t1245 = r1246;
            q1242 = t1245;
        }
        if q1242 < 0 { self.ast_restore(sv1243); }
        let res = q1242;
        if res > self.max_pos { self.max_pos = res; }
        res
    }
    #[inline(always)]
    fn r_selbri_5(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_guard {
            let sid = self.classify_selmao(s, pos).0;
            if !mask128_has(0x0100930000441001u64, 0x0002001498130810u64, sid) { return -1; }
        }
        if !self.enter_recursive_rule() { return -1; }
        let res = self.r_selbri_5_impl(s, pos);
        self.recursion_depth -= 1;
        res
    }
    #[inline]
    fn r_selbri_5_impl(&mut self, s: &[u8], pos: i32) -> i32 {
        let mut q1286: i32 = pos;
        let sv1287 = self.ast_checkpoint();
        let t1288 = self.r_selbri_6(s, q1286);
        q1286 = t1288;
        if q1286 >= 0 {
            let mut r1290: i32 = q1286;
            let sv1293 = self.ast_checkpoint();
            let mut q1294: i32 = r1290;
            let sv1295 = self.ast_checkpoint();
            let mut t1296: i32 = -1;
            let sv1298 = self.ast_checkpoint();
            let a1297 = self.r_jek(s, q1294);
            if a1297 < 0 { self.ast_restore(sv1298); }
            t1296 = a1297;
            if t1296 < 0 {
                let sv1300 = self.ast_checkpoint();
                let a1299 = self.r_joik(s, q1294);
                if a1299 < 0 { self.ast_restore(sv1300); }
                t1296 = a1299;
            }
            q1294 = t1296;
            if q1294 >= 0 {
                let mut r1302: i32 = q1294;
                let sv1305 = self.ast_checkpoint();
                let n1304 = self.r_stag(s, r1302);
                if n1304 < 0 { self.ast_restore(sv1305); }
                let t1301 = if n1304 >= 0 { n1304 } else { r1302 };
                q1294 = t1301;
            }
            if q1294 >= 0 {
                let t1306 = self.r_BO_clause(s, q1294);
                q1294 = t1306;
            }
            if q1294 >= 0 {
                let mut r1308: i32 = q1294;
                let sa1312 = self.ast_checkpoint();
                let mut k1309: i32 = 0;
                loop {
                    let sv1311 = self.ast_checkpoint();
                    let n1310 = self.r_free(s, r1308);
                    if n1310 < 0 || n1310 == r1308 { self.ast_restore(sv1311); break; }
                    r1308 = n1310; k1309 += 1;
                }
                let t1307 = r1308;
                q1294 = t1307;
            }
            if q1294 >= 0 {
                let t1313 = self.r_selbri_5(s, q1294);
                q1294 = t1313;
            }
            if q1294 < 0 { self.ast_restore(sv1295); }
            let n1292 = q1294;
            if n1292 < 0 { self.ast_restore(sv1293); }
            let t1289 = if n1292 >= 0 { n1292 } else { r1290 };
            q1286 = t1289;
        }
        if q1286 < 0 { self.ast_restore(sv1287); }
        let res = q1286;
        if res > self.max_pos { self.max_pos = res; }
        res
    }
    #[inline(always)]
    fn r_selbri_6(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_guard {
            let sid = self.classify_selmao(s, pos).0;
            if !mask128_has(0x0100930000441001u64, 0x0002001498130810u64, sid) { return -1; }
        }
        if !self.enter_recursive_rule() { return -1; }
        let res = self.r_selbri_6_impl(s, pos);
        self.recursion_depth -= 1;
        res
    }
    #[inline]
    fn r_selbri_6_impl(&mut self, s: &[u8], pos: i32) -> i32 {
        let mut res: i32 = -1;
        let sv1315 = self.ast_checkpoint();
        let mut q1316: i32 = pos;
        let sv1317 = self.ast_checkpoint();
        let t1318 = self.r_tanru_unit(s, q1316);
        q1316 = t1318;
        if q1316 >= 0 {
            let mut r1320: i32 = q1316;
            let sv1323 = self.ast_checkpoint();
            let mut q1324: i32 = r1320;
            let sv1325 = self.ast_checkpoint();
            let t1326 = self.r_BO_clause(s, q1324);
            q1324 = t1326;
            if q1324 >= 0 {
                let mut r1328: i32 = q1324;
                let sa1332 = self.ast_checkpoint();
                let mut k1329: i32 = 0;
                loop {
                    let sv1331 = self.ast_checkpoint();
                    let n1330 = self.r_free(s, r1328);
                    if n1330 < 0 || n1330 == r1328 { self.ast_restore(sv1331); break; }
                    r1328 = n1330; k1329 += 1;
                }
                let t1327 = r1328;
                q1324 = t1327;
            }
            if q1324 >= 0 {
                let t1333 = self.r_selbri_6(s, q1324);
                q1324 = t1333;
            }
            if q1324 < 0 { self.ast_restore(sv1325); }
            let n1322 = q1324;
            if n1322 < 0 { self.ast_restore(sv1323); }
            let t1319 = if n1322 >= 0 { n1322 } else { r1320 };
            q1316 = t1319;
        }
        if q1316 < 0 { self.ast_restore(sv1317); }
        let a1314 = q1316;
        if a1314 < 0 { self.ast_restore(sv1315); }
        res = a1314;
        if res < 0 {
            let sv1335 = self.ast_checkpoint();
            let mut q1336: i32 = pos;
            let sv1337 = self.ast_checkpoint();
            let mut r1339: i32 = q1336;
            let sv1342 = self.ast_checkpoint();
            let n1341 = self.r_NAhE_clause(s, r1339);
            if n1341 < 0 { self.ast_restore(sv1342); }
            let t1338 = if n1341 >= 0 { n1341 } else { r1339 };
            q1336 = t1338;
            if q1336 >= 0 {
                let mut r1344: i32 = q1336;
                let sa1348 = self.ast_checkpoint();
                let mut k1345: i32 = 0;
                loop {
                    let sv1347 = self.ast_checkpoint();
                    let n1346 = self.r_free(s, r1344);
                    if n1346 < 0 || n1346 == r1344 { self.ast_restore(sv1347); break; }
                    r1344 = n1346; k1345 += 1;
                }
                let t1343 = r1344;
                q1336 = t1343;
            }
            if q1336 >= 0 {
                let t1349 = self.r_guhek(s, q1336);
                q1336 = t1349;
            }
            if q1336 >= 0 {
                let t1350 = self.r_selbri(s, q1336);
                q1336 = t1350;
            }
            if q1336 >= 0 {
                let t1351 = self.r_gik(s, q1336);
                q1336 = t1351;
            }
            if q1336 >= 0 {
                let t1352 = self.r_selbri_6(s, q1336);
                q1336 = t1352;
            }
            if q1336 < 0 { self.ast_restore(sv1337); }
            let a1334 = q1336;
            if a1334 < 0 { self.ast_restore(sv1335); }
            res = a1334;
        }
        if res > self.max_pos { self.max_pos = res; }
        res
    }
    #[inline]
    fn r_tanru_unit(&mut self, s: &[u8], pos: i32) -> i32 {
        let ast_mark = self.ast_checkpoint();
        if self.ast_mode { self.ast_push_enter(174, pos); }
        let mut q1353: i32 = pos;
        let sv1354 = self.ast_checkpoint();
        let t1355 = self.r_tanru_unit_1(s, q1353);
        q1353 = t1355;
        if q1353 >= 0 {
            let mut r1357: i32 = q1353;
            let sa1361 = self.ast_checkpoint();
            let mut k1358: i32 = 0;
            loop {
                let sv1360 = self.ast_checkpoint();
                let mut q1362: i32 = r1357;
                let sv1363 = self.ast_checkpoint();
                let t1364 = self.r_CEI_clause(s, q1362);
                q1362 = t1364;
                if q1362 >= 0 {
                    let mut r1366: i32 = q1362;
                    let sa1370 = self.ast_checkpoint();
                    let mut k1367: i32 = 0;
                    loop {
                        let sv1369 = self.ast_checkpoint();
                        let n1368 = self.r_free(s, r1366);
                        if n1368 < 0 || n1368 == r1366 { self.ast_restore(sv1369); break; }
                        r1366 = n1368; k1367 += 1;
                    }
                    let t1365 = r1366;
                    q1362 = t1365;
                }
                if q1362 >= 0 {
                    let t1371 = self.r_tanru_unit_1(s, q1362);
                    q1362 = t1371;
                }
                if q1362 < 0 { self.ast_restore(sv1363); }
                let n1359 = q1362;
                if n1359 < 0 || n1359 == r1357 { self.ast_restore(sv1360); break; }
                r1357 = n1359; k1358 += 1;
            }
            let t1356 = r1357;
            q1353 = t1356;
        }
        if q1353 < 0 { self.ast_restore(sv1354); }
        let res = q1353;
        if self.ast_mode {
            if res >= 0 { self.ast_push_exit(174, res); } else { self.ast_restore(ast_mark); }
        }
        if res > self.max_pos { self.max_pos = res; }
        res
    }
    #[inline]
    fn r_tanru_unit_1(&mut self, s: &[u8], pos: i32) -> i32 {
        let mut q1372: i32 = pos;
        let sv1373 = self.ast_checkpoint();
        let t1374 = self.r_tanru_unit_2(s, q1372);
        q1372 = t1374;
        if q1372 >= 0 {
            let mut r1376: i32 = q1372;
            let sv1379 = self.ast_checkpoint();
            let n1378 = self.r_linkargs(s, r1376);
            if n1378 < 0 { self.ast_restore(sv1379); }
            let t1375 = if n1378 >= 0 { n1378 } else { r1376 };
            q1372 = t1375;
        }
        if q1372 < 0 { self.ast_restore(sv1373); }
        let res = q1372;
        if res > self.max_pos { self.max_pos = res; }
        res
    }
    #[inline(always)]
    fn r_tanru_unit_2(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_guard {
            let sid = self.classify_selmao(s, pos).0;
            if !mask128_has(0x0100910000001001u64, 0x0000000408130810u64, sid) { return -1; }
        }
        if !self.enter_recursive_rule() { return -1; }
        let res = self.r_tanru_unit_2_impl(s, pos);
        self.recursion_depth -= 1;
        res
    }
    fn r_tanru_unit_2_impl(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 276);
        let memo_key = self.memo_key(pos, 276);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let ast_mark = self.ast_checkpoint();
        if self.ast_mode { self.ast_push_enter(175, pos); }
        let mut res: i32 = -1;
        let sv1381 = self.ast_checkpoint();
        let mut q1382: i32 = pos;
        let sv1383 = self.ast_checkpoint();
        let t1384 = self.r_GOhA_clause(s, q1382);
        q1382 = t1384;
        if q1382 >= 0 {
            let mut r1386: i32 = q1382;
            let sv1389 = self.ast_checkpoint();
            let n1388 = self.r_RAhO_clause(s, r1386);
            if n1388 < 0 { self.ast_restore(sv1389); }
            let t1385 = if n1388 >= 0 { n1388 } else { r1386 };
            q1382 = t1385;
        }
        if q1382 >= 0 {
            let mut r1391: i32 = q1382;
            let sa1395 = self.ast_checkpoint();
            let mut k1392: i32 = 0;
            loop {
                let sv1394 = self.ast_checkpoint();
                let n1393 = self.r_free(s, r1391);
                if n1393 < 0 || n1393 == r1391 { self.ast_restore(sv1394); break; }
                r1391 = n1393; k1392 += 1;
            }
            let t1390 = r1391;
            q1382 = t1390;
        }
        if q1382 < 0 { self.ast_restore(sv1383); }
        let a1380 = q1382;
        if a1380 < 0 { self.ast_restore(sv1381); }
        res = a1380;
        if res < 0 {
            let sv1397 = self.ast_checkpoint();
            let mut q1398: i32 = pos;
            let sv1399 = self.ast_checkpoint();
            let t1400 = self.r_BRIVLA_clause(s, q1398);
            q1398 = t1400;
            if q1398 >= 0 {
                let mut r1402: i32 = q1398;
                let sa1406 = self.ast_checkpoint();
                let mut k1403: i32 = 0;
                loop {
                    let sv1405 = self.ast_checkpoint();
                    let n1404 = self.r_free(s, r1402);
                    if n1404 < 0 || n1404 == r1402 { self.ast_restore(sv1405); break; }
                    r1402 = n1404; k1403 += 1;
                }
                let t1401 = r1402;
                q1398 = t1401;
            }
            if q1398 < 0 { self.ast_restore(sv1399); }
            let a1396 = q1398;
            if a1396 < 0 { self.ast_restore(sv1397); }
            res = a1396;
        }
        if res < 0 {
            let sv1408 = self.ast_checkpoint();
            let mut q1409: i32 = pos;
            let sv1410 = self.ast_checkpoint();
            let t1411 = self.r_KE_clause(s, q1409);
            q1409 = t1411;
            if q1409 >= 0 {
                let mut r1413: i32 = q1409;
                let sa1417 = self.ast_checkpoint();
                let mut k1414: i32 = 0;
                loop {
                    let sv1416 = self.ast_checkpoint();
                    let n1415 = self.r_free(s, r1413);
                    if n1415 < 0 || n1415 == r1413 { self.ast_restore(sv1416); break; }
                    r1413 = n1415; k1414 += 1;
                }
                let t1412 = r1413;
                q1409 = t1412;
            }
            if q1409 >= 0 {
                let t1418 = self.r_selbri_3(s, q1409);
                q1409 = t1418;
            }
            if q1409 >= 0 {
                let mut r1420: i32 = q1409;
                let sv1423 = self.ast_checkpoint();
                let n1422 = self.r_KEhE_elidable(s, r1420);
                if n1422 < 0 { self.ast_restore(sv1423); }
                let t1419 = if n1422 >= 0 { n1422 } else { r1420 };
                q1409 = t1419;
            }
            if q1409 >= 0 {
                let mut r1425: i32 = q1409;
                let sa1429 = self.ast_checkpoint();
                let mut k1426: i32 = 0;
                loop {
                    let sv1428 = self.ast_checkpoint();
                    let n1427 = self.r_free(s, r1425);
                    if n1427 < 0 || n1427 == r1425 { self.ast_restore(sv1428); break; }
                    r1425 = n1427; k1426 += 1;
                }
                let t1424 = r1425;
                q1409 = t1424;
            }
            if q1409 < 0 { self.ast_restore(sv1410); }
            let a1407 = q1409;
            if a1407 < 0 { self.ast_restore(sv1408); }
            res = a1407;
        }
        if res < 0 {
            let sv1431 = self.ast_checkpoint();
            let mut q1432: i32 = pos;
            let sv1433 = self.ast_checkpoint();
            let t1434 = self.r_ME_clause(s, q1432);
            q1432 = t1434;
            if q1432 >= 0 {
                let mut r1436: i32 = q1432;
                let sa1440 = self.ast_checkpoint();
                let mut k1437: i32 = 0;
                loop {
                    let sv1439 = self.ast_checkpoint();
                    let n1438 = self.r_free(s, r1436);
                    if n1438 < 0 || n1438 == r1436 { self.ast_restore(sv1439); break; }
                    r1436 = n1438; k1437 += 1;
                }
                let t1435 = r1436;
                q1432 = t1435;
            }
            if q1432 >= 0 {
                let mut t1441: i32 = -1;
                let sv1443 = self.ast_checkpoint();
                let a1442 = self.r_sumti(s, q1432);
                if a1442 < 0 { self.ast_restore(sv1443); }
                t1441 = a1442;
                if t1441 < 0 {
                    let sv1445 = self.ast_checkpoint();
                    let a1444 = self.r_lerfu_string(s, q1432);
                    if a1444 < 0 { self.ast_restore(sv1445); }
                    t1441 = a1444;
                }
                q1432 = t1441;
            }
            if q1432 >= 0 {
                let mut r1447: i32 = q1432;
                let sv1450 = self.ast_checkpoint();
                let n1449 = self.r_MEhU_elidable(s, r1447);
                if n1449 < 0 { self.ast_restore(sv1450); }
                let t1446 = if n1449 >= 0 { n1449 } else { r1447 };
                q1432 = t1446;
            }
            if q1432 >= 0 {
                let mut r1452: i32 = q1432;
                let sa1456 = self.ast_checkpoint();
                let mut k1453: i32 = 0;
                loop {
                    let sv1455 = self.ast_checkpoint();
                    let n1454 = self.r_free(s, r1452);
                    if n1454 < 0 || n1454 == r1452 { self.ast_restore(sv1455); break; }
                    r1452 = n1454; k1453 += 1;
                }
                let t1451 = r1452;
                q1432 = t1451;
            }
            if q1432 >= 0 {
                let mut r1458: i32 = q1432;
                let sv1461 = self.ast_checkpoint();
                let n1460 = self.r_MOI_clause(s, r1458);
                if n1460 < 0 { self.ast_restore(sv1461); }
                let t1457 = if n1460 >= 0 { n1460 } else { r1458 };
                q1432 = t1457;
            }
            if q1432 >= 0 {
                let mut r1463: i32 = q1432;
                let sa1467 = self.ast_checkpoint();
                let mut k1464: i32 = 0;
                loop {
                    let sv1466 = self.ast_checkpoint();
                    let n1465 = self.r_free(s, r1463);
                    if n1465 < 0 || n1465 == r1463 { self.ast_restore(sv1466); break; }
                    r1463 = n1465; k1464 += 1;
                }
                let t1462 = r1463;
                q1432 = t1462;
            }
            if q1432 < 0 { self.ast_restore(sv1433); }
            let a1430 = q1432;
            if a1430 < 0 { self.ast_restore(sv1431); }
            res = a1430;
        }
        if res < 0 {
            let sv1469 = self.ast_checkpoint();
            let mut q1470: i32 = pos;
            let sv1471 = self.ast_checkpoint();
            let mut t1472: i32 = -1;
            let sv1474 = self.ast_checkpoint();
            let a1473 = self.r_number(s, q1470);
            if a1473 < 0 { self.ast_restore(sv1474); }
            t1472 = a1473;
            if t1472 < 0 {
                let sv1476 = self.ast_checkpoint();
                let a1475 = self.r_lerfu_string(s, q1470);
                if a1475 < 0 { self.ast_restore(sv1476); }
                t1472 = a1475;
            }
            q1470 = t1472;
            if q1470 >= 0 {
                let t1477 = self.r_MOI_clause(s, q1470);
                q1470 = t1477;
            }
            if q1470 >= 0 {
                let mut r1479: i32 = q1470;
                let sa1483 = self.ast_checkpoint();
                let mut k1480: i32 = 0;
                loop {
                    let sv1482 = self.ast_checkpoint();
                    let n1481 = self.r_free(s, r1479);
                    if n1481 < 0 || n1481 == r1479 { self.ast_restore(sv1482); break; }
                    r1479 = n1481; k1480 += 1;
                }
                let t1478 = r1479;
                q1470 = t1478;
            }
            if q1470 < 0 { self.ast_restore(sv1471); }
            let a1468 = q1470;
            if a1468 < 0 { self.ast_restore(sv1469); }
            res = a1468;
        }
        if res < 0 {
            let sv1485 = self.ast_checkpoint();
            let mut q1486: i32 = pos;
            let sv1487 = self.ast_checkpoint();
            let t1488 = self.r_NUhA_clause(s, q1486);
            q1486 = t1488;
            if q1486 >= 0 {
                let mut r1490: i32 = q1486;
                let sa1494 = self.ast_checkpoint();
                let mut k1491: i32 = 0;
                loop {
                    let sv1493 = self.ast_checkpoint();
                    let n1492 = self.r_free(s, r1490);
                    if n1492 < 0 || n1492 == r1490 { self.ast_restore(sv1493); break; }
                    r1490 = n1492; k1491 += 1;
                }
                let t1489 = r1490;
                q1486 = t1489;
            }
            if q1486 >= 0 {
                let t1495 = self.r_mex_operator(s, q1486);
                q1486 = t1495;
            }
            if q1486 < 0 { self.ast_restore(sv1487); }
            let a1484 = q1486;
            if a1484 < 0 { self.ast_restore(sv1485); }
            res = a1484;
        }
        if res < 0 {
            let sv1497 = self.ast_checkpoint();
            let mut q1498: i32 = pos;
            let sv1499 = self.ast_checkpoint();
            let t1500 = self.r_SE_clause(s, q1498);
            q1498 = t1500;
            if q1498 >= 0 {
                let mut r1502: i32 = q1498;
                let sa1506 = self.ast_checkpoint();
                let mut k1503: i32 = 0;
                loop {
                    let sv1505 = self.ast_checkpoint();
                    let n1504 = self.r_free(s, r1502);
                    if n1504 < 0 || n1504 == r1502 { self.ast_restore(sv1505); break; }
                    r1502 = n1504; k1503 += 1;
                }
                let t1501 = r1502;
                q1498 = t1501;
            }
            if q1498 >= 0 {
                let t1507 = self.r_tanru_unit_2(s, q1498);
                q1498 = t1507;
            }
            if q1498 < 0 { self.ast_restore(sv1499); }
            let a1496 = q1498;
            if a1496 < 0 { self.ast_restore(sv1497); }
            res = a1496;
        }
        if res < 0 {
            let sv1509 = self.ast_checkpoint();
            let mut q1510: i32 = pos;
            let sv1511 = self.ast_checkpoint();
            let t1512 = self.r_JAI_clause(s, q1510);
            q1510 = t1512;
            if q1510 >= 0 {
                let mut r1514: i32 = q1510;
                let sa1518 = self.ast_checkpoint();
                let mut k1515: i32 = 0;
                loop {
                    let sv1517 = self.ast_checkpoint();
                    let n1516 = self.r_free(s, r1514);
                    if n1516 < 0 || n1516 == r1514 { self.ast_restore(sv1517); break; }
                    r1514 = n1516; k1515 += 1;
                }
                let t1513 = r1514;
                q1510 = t1513;
            }
            if q1510 >= 0 {
                let mut r1520: i32 = q1510;
                let sv1523 = self.ast_checkpoint();
                let n1522 = self.r_tag(s, r1520);
                if n1522 < 0 { self.ast_restore(sv1523); }
                let t1519 = if n1522 >= 0 { n1522 } else { r1520 };
                q1510 = t1519;
            }
            if q1510 >= 0 {
                let t1524 = self.r_tanru_unit_2(s, q1510);
                q1510 = t1524;
            }
            if q1510 < 0 { self.ast_restore(sv1511); }
            let a1508 = q1510;
            if a1508 < 0 { self.ast_restore(sv1509); }
            res = a1508;
        }
        if res < 0 {
            let sv1526 = self.ast_checkpoint();
            let mut q1527: i32 = pos;
            let sv1528 = self.ast_checkpoint();
            let t1529 = self.r_NAhE_clause(s, q1527);
            q1527 = t1529;
            if q1527 >= 0 {
                let mut r1531: i32 = q1527;
                let sa1535 = self.ast_checkpoint();
                let mut k1532: i32 = 0;
                loop {
                    let sv1534 = self.ast_checkpoint();
                    let n1533 = self.r_free(s, r1531);
                    if n1533 < 0 || n1533 == r1531 { self.ast_restore(sv1534); break; }
                    r1531 = n1533; k1532 += 1;
                }
                let t1530 = r1531;
                q1527 = t1530;
            }
            if q1527 >= 0 {
                let t1536 = self.r_tanru_unit_2(s, q1527);
                q1527 = t1536;
            }
            if q1527 < 0 { self.ast_restore(sv1528); }
            let a1525 = q1527;
            if a1525 < 0 { self.ast_restore(sv1526); }
            res = a1525;
        }
        if res < 0 {
            let sv1538 = self.ast_checkpoint();
            let mut q1539: i32 = pos;
            let sv1540 = self.ast_checkpoint();
            let t1541 = self.r_NU_clause(s, q1539);
            q1539 = t1541;
            if q1539 >= 0 {
                let mut r1543: i32 = q1539;
                let sv1546 = self.ast_checkpoint();
                let n1545 = self.r_NAI_clause(s, r1543);
                if n1545 < 0 { self.ast_restore(sv1546); }
                let t1542 = if n1545 >= 0 { n1545 } else { r1543 };
                q1539 = t1542;
            }
            if q1539 >= 0 {
                let mut r1548: i32 = q1539;
                let sa1552 = self.ast_checkpoint();
                let mut k1549: i32 = 0;
                loop {
                    let sv1551 = self.ast_checkpoint();
                    let n1550 = self.r_free(s, r1548);
                    if n1550 < 0 || n1550 == r1548 { self.ast_restore(sv1551); break; }
                    r1548 = n1550; k1549 += 1;
                }
                let t1547 = r1548;
                q1539 = t1547;
            }
            if q1539 >= 0 {
                let mut r1554: i32 = q1539;
                let sa1558 = self.ast_checkpoint();
                let mut k1555: i32 = 0;
                loop {
                    let sv1557 = self.ast_checkpoint();
                    let mut q1559: i32 = r1554;
                    let sv1560 = self.ast_checkpoint();
                    let t1561 = self.r_joik_jek(s, q1559);
                    q1559 = t1561;
                    if q1559 >= 0 {
                        let t1562 = self.r_NU_clause(s, q1559);
                        q1559 = t1562;
                    }
                    if q1559 >= 0 {
                        let mut r1564: i32 = q1559;
                        let sv1567 = self.ast_checkpoint();
                        let n1566 = self.r_NAI_clause(s, r1564);
                        if n1566 < 0 { self.ast_restore(sv1567); }
                        let t1563 = if n1566 >= 0 { n1566 } else { r1564 };
                        q1559 = t1563;
                    }
                    if q1559 >= 0 {
                        let mut r1569: i32 = q1559;
                        let sa1573 = self.ast_checkpoint();
                        let mut k1570: i32 = 0;
                        loop {
                            let sv1572 = self.ast_checkpoint();
                            let n1571 = self.r_free(s, r1569);
                            if n1571 < 0 || n1571 == r1569 { self.ast_restore(sv1572); break; }
                            r1569 = n1571; k1570 += 1;
                        }
                        let t1568 = r1569;
                        q1559 = t1568;
                    }
                    if q1559 < 0 { self.ast_restore(sv1560); }
                    let n1556 = q1559;
                    if n1556 < 0 || n1556 == r1554 { self.ast_restore(sv1557); break; }
                    r1554 = n1556; k1555 += 1;
                }
                let t1553 = r1554;
                q1539 = t1553;
            }
            if q1539 >= 0 {
                let t1574 = self.r_subsentence(s, q1539);
                q1539 = t1574;
            }
            if q1539 >= 0 {
                let mut r1576: i32 = q1539;
                let sv1579 = self.ast_checkpoint();
                let n1578 = self.r_KEI_elidable(s, r1576);
                if n1578 < 0 { self.ast_restore(sv1579); }
                let t1575 = if n1578 >= 0 { n1578 } else { r1576 };
                q1539 = t1575;
            }
            if q1539 >= 0 {
                let mut r1581: i32 = q1539;
                let sa1585 = self.ast_checkpoint();
                let mut k1582: i32 = 0;
                loop {
                    let sv1584 = self.ast_checkpoint();
                    let n1583 = self.r_free(s, r1581);
                    if n1583 < 0 || n1583 == r1581 { self.ast_restore(sv1584); break; }
                    r1581 = n1583; k1582 += 1;
                }
                let t1580 = r1581;
                q1539 = t1580;
            }
            if q1539 < 0 { self.ast_restore(sv1540); }
            let a1537 = q1539;
            if a1537 < 0 { self.ast_restore(sv1538); }
            res = a1537;
        }
        if self.ast_mode {
            if res >= 0 { self.ast_push_exit(175, res); } else { self.ast_restore(ast_mark); }
        }
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_linkargs(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_guard {
            if self.classify_selmao(s, pos).0 != 4 { return -1; }
        }
        self.r_linkargs_fslow(s, pos)
    }
    #[inline(never)]
    fn r_linkargs_fslow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 191);
        let memo_key = self.memo_key(pos, 191);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let ast_mark = self.ast_checkpoint();
        if self.ast_mode { self.ast_push_enter(145, pos); }
        let mut q1586: i32 = pos;
        let sv1587 = self.ast_checkpoint();
        let t1588 = self.r_BE_clause(s, q1586);
        q1586 = t1588;
        if q1586 >= 0 {
            let mut r1590: i32 = q1586;
            let sa1594 = self.ast_checkpoint();
            let mut k1591: i32 = 0;
            loop {
                let sv1593 = self.ast_checkpoint();
                let n1592 = self.r_free(s, r1590);
                if n1592 < 0 || n1592 == r1590 { self.ast_restore(sv1593); break; }
                r1590 = n1592; k1591 += 1;
            }
            let t1589 = r1590;
            q1586 = t1589;
        }
        if q1586 >= 0 {
            let t1595 = self.r_term(s, q1586);
            q1586 = t1595;
        }
        if q1586 >= 0 {
            let mut r1597: i32 = q1586;
            let sv1600 = self.ast_checkpoint();
            let n1599 = self.r_links(s, r1597);
            if n1599 < 0 { self.ast_restore(sv1600); }
            let t1596 = if n1599 >= 0 { n1599 } else { r1597 };
            q1586 = t1596;
        }
        if q1586 >= 0 {
            let mut r1602: i32 = q1586;
            let sv1605 = self.ast_checkpoint();
            let n1604 = self.r_BEhO_elidable(s, r1602);
            if n1604 < 0 { self.ast_restore(sv1605); }
            let t1601 = if n1604 >= 0 { n1604 } else { r1602 };
            q1586 = t1601;
        }
        if q1586 >= 0 {
            let mut r1607: i32 = q1586;
            let sa1611 = self.ast_checkpoint();
            let mut k1608: i32 = 0;
            loop {
                let sv1610 = self.ast_checkpoint();
                let n1609 = self.r_free(s, r1607);
                if n1609 < 0 || n1609 == r1607 { self.ast_restore(sv1610); break; }
                r1607 = n1609; k1608 += 1;
            }
            let t1606 = r1607;
            q1586 = t1606;
        }
        if q1586 < 0 { self.ast_restore(sv1587); }
        let res = q1586;
        if self.ast_mode {
            if res >= 0 { self.ast_push_exit(145, res); } else { self.ast_restore(ast_mark); }
        }
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_links(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_guard {
            if self.classify_selmao(s, pos).0 != 5 { return -1; }
        }
        if !self.enter_recursive_rule() { return -1; }
        let res = self.r_links_impl(s, pos);
        self.recursion_depth -= 1;
        res
    }
    fn r_links_impl(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 192);
        let memo_key = self.memo_key(pos, 192);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let ast_mark = self.ast_checkpoint();
        if self.ast_mode { self.ast_push_enter(146, pos); }
        let mut q1612: i32 = pos;
        let sv1613 = self.ast_checkpoint();
        let t1614 = self.r_BEI_clause(s, q1612);
        q1612 = t1614;
        if q1612 >= 0 {
            let mut r1616: i32 = q1612;
            let sa1620 = self.ast_checkpoint();
            let mut k1617: i32 = 0;
            loop {
                let sv1619 = self.ast_checkpoint();
                let n1618 = self.r_free(s, r1616);
                if n1618 < 0 || n1618 == r1616 { self.ast_restore(sv1619); break; }
                r1616 = n1618; k1617 += 1;
            }
            let t1615 = r1616;
            q1612 = t1615;
        }
        if q1612 >= 0 {
            let t1621 = self.r_term(s, q1612);
            q1612 = t1621;
        }
        if q1612 >= 0 {
            let mut r1623: i32 = q1612;
            let sv1626 = self.ast_checkpoint();
            let n1625 = self.r_links(s, r1623);
            if n1625 < 0 { self.ast_restore(sv1626); }
            let t1622 = if n1625 >= 0 { n1625 } else { r1623 };
            q1612 = t1622;
        }
        if q1612 < 0 { self.ast_restore(sv1613); }
        let res = q1612;
        if self.ast_mode {
            if res >= 0 { self.ast_push_exit(146, res); } else { self.ast_restore(ast_mark); }
        }
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_quantifier(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_guard {
            let sid = self.classify_selmao(s, pos).0;
            if !mask128_has(0x0000000000000000u64, 0x0000080000100000u64, sid) { return -1; }
        }
        self.r_quantifier_fslow(s, pos)
    }
    #[inline(never)]
    fn r_quantifier_fslow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 218);
        let memo_key = self.memo_key(pos, 218);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let ast_mark = self.ast_checkpoint();
        if self.ast_mode { self.ast_push_enter(156, pos); }
        let mut res: i32 = -1;
        let sv1628 = self.ast_checkpoint();
        let mut q1629: i32 = pos;
        let sv1630 = self.ast_checkpoint();
        let t1631 = self.r_number(s, q1629);
        q1629 = t1631;
        if q1629 >= 0 {
            let sv1634 = self.ast_checkpoint();
            let sm1635 = self.ast_mode;
            self.ast_mode = false;
            let l1633 = self.r_MOI_clause(s, q1629);
            self.ast_mode = sm1635;
            self.ast_restore(sv1634);
            let t1632 = if l1633 < 0 { q1629 } else { -1 };
            q1629 = t1632;
        }
        if q1629 >= 0 {
            let mut r1637: i32 = q1629;
            let sv1640 = self.ast_checkpoint();
            let n1639 = self.r_BOI_elidable(s, r1637);
            if n1639 < 0 { self.ast_restore(sv1640); }
            let t1636 = if n1639 >= 0 { n1639 } else { r1637 };
            q1629 = t1636;
        }
        if q1629 >= 0 {
            let mut r1642: i32 = q1629;
            let sa1646 = self.ast_checkpoint();
            let mut k1643: i32 = 0;
            loop {
                let sv1645 = self.ast_checkpoint();
                let n1644 = self.r_free(s, r1642);
                if n1644 < 0 || n1644 == r1642 { self.ast_restore(sv1645); break; }
                r1642 = n1644; k1643 += 1;
            }
            let t1641 = r1642;
            q1629 = t1641;
        }
        if q1629 < 0 { self.ast_restore(sv1630); }
        let a1627 = q1629;
        if a1627 < 0 { self.ast_restore(sv1628); }
        res = a1627;
        if res < 0 {
            let sv1648 = self.ast_checkpoint();
            let mut q1649: i32 = pos;
            let sv1650 = self.ast_checkpoint();
            let t1651 = self.r_VEI_clause(s, q1649);
            q1649 = t1651;
            if q1649 >= 0 {
                let mut r1653: i32 = q1649;
                let sa1657 = self.ast_checkpoint();
                let mut k1654: i32 = 0;
                loop {
                    let sv1656 = self.ast_checkpoint();
                    let n1655 = self.r_free(s, r1653);
                    if n1655 < 0 || n1655 == r1653 { self.ast_restore(sv1656); break; }
                    r1653 = n1655; k1654 += 1;
                }
                let t1652 = r1653;
                q1649 = t1652;
            }
            if q1649 >= 0 {
                let t1658 = self.r_mex(s, q1649);
                q1649 = t1658;
            }
            if q1649 >= 0 {
                let mut r1660: i32 = q1649;
                let sv1663 = self.ast_checkpoint();
                let n1662 = self.r_VEhO_elidable(s, r1660);
                if n1662 < 0 { self.ast_restore(sv1663); }
                let t1659 = if n1662 >= 0 { n1662 } else { r1660 };
                q1649 = t1659;
            }
            if q1649 >= 0 {
                let mut r1665: i32 = q1649;
                let sa1669 = self.ast_checkpoint();
                let mut k1666: i32 = 0;
                loop {
                    let sv1668 = self.ast_checkpoint();
                    let n1667 = self.r_free(s, r1665);
                    if n1667 < 0 || n1667 == r1665 { self.ast_restore(sv1668); break; }
                    r1665 = n1667; k1666 += 1;
                }
                let t1664 = r1665;
                q1649 = t1664;
            }
            if q1649 < 0 { self.ast_restore(sv1650); }
            let a1647 = q1649;
            if a1647 < 0 { self.ast_restore(sv1648); }
            res = a1647;
        }
        if self.ast_mode {
            if res >= 0 { self.ast_push_exit(156, res); } else { self.ast_restore(ast_mark); }
        }
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_mex(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_guard {
            let sid = self.classify_selmao(s, pos).0;
            if !mask128_has(0x0304E20CAA545104u64, 0x00375A1698D03988u64, sid) { return -1; }
        }
        self.r_mex_fslow(s, pos)
    }
    #[inline(never)]
    fn r_mex_fslow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 197);
        let memo_key = self.memo_key(pos, 197);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let ast_mark = self.ast_checkpoint();
        if self.ast_mode { self.ast_push_enter(148, pos); }
        let mut res: i32 = -1;
        let sv1671 = self.ast_checkpoint();
        let mut q1672: i32 = pos;
        let sv1673 = self.ast_checkpoint();
        let t1674 = self.r_mex_1(s, q1672);
        q1672 = t1674;
        if q1672 >= 0 {
            let mut r1676: i32 = q1672;
            let sa1680 = self.ast_checkpoint();
            let mut k1677: i32 = 0;
            loop {
                let sv1679 = self.ast_checkpoint();
                let mut q1681: i32 = r1676;
                let sv1682 = self.ast_checkpoint();
                let t1683 = self.r_operator(s, q1681);
                q1681 = t1683;
                if q1681 >= 0 {
                    let t1684 = self.r_mex_1(s, q1681);
                    q1681 = t1684;
                }
                if q1681 < 0 { self.ast_restore(sv1682); }
                let n1678 = q1681;
                if n1678 < 0 || n1678 == r1676 { self.ast_restore(sv1679); break; }
                r1676 = n1678; k1677 += 1;
            }
            let t1675 = r1676;
            q1672 = t1675;
        }
        if q1672 < 0 { self.ast_restore(sv1673); }
        let a1670 = q1672;
        if a1670 < 0 { self.ast_restore(sv1671); }
        res = a1670;
        if res < 0 {
            let sv1686 = self.ast_checkpoint();
            let a1685 = self.r_rp_clause(s, pos);
            if a1685 < 0 { self.ast_restore(sv1686); }
            res = a1685;
        }
        if self.ast_mode {
            if res >= 0 { self.ast_push_exit(148, res); } else { self.ast_restore(ast_mark); }
        }
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_mex_1(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_guard {
            let sid = self.classify_selmao(s, pos).0;
            if !mask128_has(0x0304E20C2A545104u64, 0x00375A1698D03988u64, sid) { return -1; }
        }
        if !self.enter_recursive_rule() { return -1; }
        let res = self.r_mex_1_impl(s, pos);
        self.recursion_depth -= 1;
        res
    }
    fn r_mex_1_impl(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 198);
        let memo_key = self.memo_key(pos, 198);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q1687: i32 = pos;
        let sv1688 = self.ast_checkpoint();
        let t1689 = self.r_mex_2(s, q1687);
        q1687 = t1689;
        if q1687 >= 0 {
            let mut r1691: i32 = q1687;
            let sv1694 = self.ast_checkpoint();
            let mut q1695: i32 = r1691;
            let sv1696 = self.ast_checkpoint();
            let t1697 = self.r_BIhE_clause(s, q1695);
            q1695 = t1697;
            if q1695 >= 0 {
                let mut r1699: i32 = q1695;
                let sa1703 = self.ast_checkpoint();
                let mut k1700: i32 = 0;
                loop {
                    let sv1702 = self.ast_checkpoint();
                    let n1701 = self.r_free(s, r1699);
                    if n1701 < 0 || n1701 == r1699 { self.ast_restore(sv1702); break; }
                    r1699 = n1701; k1700 += 1;
                }
                let t1698 = r1699;
                q1695 = t1698;
            }
            if q1695 >= 0 {
                let t1704 = self.r_operator(s, q1695);
                q1695 = t1704;
            }
            if q1695 >= 0 {
                let t1705 = self.r_mex_1(s, q1695);
                q1695 = t1705;
            }
            if q1695 < 0 { self.ast_restore(sv1696); }
            let n1693 = q1695;
            if n1693 < 0 { self.ast_restore(sv1694); }
            let t1690 = if n1693 >= 0 { n1693 } else { r1691 };
            q1687 = t1690;
        }
        if q1687 < 0 { self.ast_restore(sv1688); }
        let res = q1687;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_mex_2(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_guard {
            let sid = self.classify_selmao(s, pos).0;
            if !mask128_has(0x0304E20C2A545104u64, 0x00375A1698D03988u64, sid) { return -1; }
        }
        if !self.enter_recursive_rule() { return -1; }
        let res = self.r_mex_2_impl(s, pos);
        self.recursion_depth -= 1;
        res
    }
    fn r_mex_2_impl(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 199);
        let memo_key = self.memo_key(pos, 199);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut res: i32 = -1;
        let sv1707 = self.ast_checkpoint();
        let a1706 = self.r_operand(s, pos);
        if a1706 < 0 { self.ast_restore(sv1707); }
        res = a1706;
        if res < 0 {
            let sv1709 = self.ast_checkpoint();
            let mut q1710: i32 = pos;
            let sv1711 = self.ast_checkpoint();
            let mut r1713: i32 = q1710;
            let sv1716 = self.ast_checkpoint();
            let n1715 = self.r_PEhO_clause(s, r1713);
            if n1715 < 0 { self.ast_restore(sv1716); }
            let t1712 = if n1715 >= 0 { n1715 } else { r1713 };
            q1710 = t1712;
            if q1710 >= 0 {
                let mut r1718: i32 = q1710;
                let sa1722 = self.ast_checkpoint();
                let mut k1719: i32 = 0;
                loop {
                    let sv1721 = self.ast_checkpoint();
                    let n1720 = self.r_free(s, r1718);
                    if n1720 < 0 || n1720 == r1718 { self.ast_restore(sv1721); break; }
                    r1718 = n1720; k1719 += 1;
                }
                let t1717 = r1718;
                q1710 = t1717;
            }
            if q1710 >= 0 {
                let t1723 = self.r_operator(s, q1710);
                q1710 = t1723;
            }
            if q1710 >= 0 {
                let mut r1725: i32 = q1710;
                let sa1729 = self.ast_checkpoint();
                let mut k1726: i32 = 0;
                loop {
                    let sv1728 = self.ast_checkpoint();
                    let n1727 = self.r_mex_2(s, r1725);
                    if n1727 < 0 || n1727 == r1725 { self.ast_restore(sv1728); break; }
                    r1725 = n1727; k1726 += 1;
                }
                if k1726 < 1 { self.ast_restore(sa1729); }
                let t1724 = if k1726 >= 1 { r1725 } else { -1 };
                q1710 = t1724;
            }
            if q1710 >= 0 {
                let mut r1731: i32 = q1710;
                let sv1734 = self.ast_checkpoint();
                let n1733 = self.r_KUhE_elidable(s, r1731);
                if n1733 < 0 { self.ast_restore(sv1734); }
                let t1730 = if n1733 >= 0 { n1733 } else { r1731 };
                q1710 = t1730;
            }
            if q1710 >= 0 {
                let mut r1736: i32 = q1710;
                let sa1740 = self.ast_checkpoint();
                let mut k1737: i32 = 0;
                loop {
                    let sv1739 = self.ast_checkpoint();
                    let n1738 = self.r_free(s, r1736);
                    if n1738 < 0 || n1738 == r1736 { self.ast_restore(sv1739); break; }
                    r1736 = n1738; k1737 += 1;
                }
                let t1735 = r1736;
                q1710 = t1735;
            }
            if q1710 < 0 { self.ast_restore(sv1711); }
            let a1708 = q1710;
            if a1708 < 0 { self.ast_restore(sv1709); }
            res = a1708;
        }
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_rp_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_guard {
            if self.classify_selmao(s, pos).0 != 31 { return -1; }
        }
        self.r_rp_clause_fslow(s, pos)
    }
    #[inline(never)]
    fn r_rp_clause_fslow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 223);
        let memo_key = self.memo_key(pos, 223);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let ast_mark = self.ast_checkpoint();
        if self.ast_mode { self.ast_push_enter(159, pos); }
        let mut q1741: i32 = pos;
        let sv1742 = self.ast_checkpoint();
        let t1743 = self.r_FUhA_clause(s, q1741);
        q1741 = t1743;
        if q1741 >= 0 {
            let mut r1745: i32 = q1741;
            let sa1749 = self.ast_checkpoint();
            let mut k1746: i32 = 0;
            loop {
                let sv1748 = self.ast_checkpoint();
                let n1747 = self.r_free(s, r1745);
                if n1747 < 0 || n1747 == r1745 { self.ast_restore(sv1748); break; }
                r1745 = n1747; k1746 += 1;
            }
            let t1744 = r1745;
            q1741 = t1744;
        }
        if q1741 >= 0 {
            let t1750 = self.r_rp_expression(s, q1741);
            q1741 = t1750;
        }
        if q1741 < 0 { self.ast_restore(sv1742); }
        let res = q1741;
        if self.ast_mode {
            if res >= 0 { self.ast_push_exit(159, res); } else { self.ast_restore(ast_mark); }
        }
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_rp_expression(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_guard {
            let sid = self.classify_selmao(s, pos).0;
            if !mask128_has(0x0304600C2A105104u64, 0x00345A0608902980u64, sid) { return -1; }
        }
        if !self.enter_recursive_rule() { return -1; }
        let res = self.r_rp_expression_impl(s, pos);
        self.recursion_depth -= 1;
        res
    }
    fn r_rp_expression_impl(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 224);
        let memo_key = self.memo_key(pos, 224);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q1751: i32 = pos;
        let sv1752 = self.ast_checkpoint();
        let t1753 = self.r_operand(s, q1751);
        q1751 = t1753;
        if q1751 >= 0 {
            let mut r1755: i32 = q1751;
            let sa1759 = self.ast_checkpoint();
            let mut k1756: i32 = 0;
            loop {
                let sv1758 = self.ast_checkpoint();
                let mut q1760: i32 = r1755;
                let sv1761 = self.ast_checkpoint();
                let t1762 = self.r_rp_expression(s, q1760);
                q1760 = t1762;
                if q1760 >= 0 {
                    let t1763 = self.r_operator(s, q1760);
                    q1760 = t1763;
                }
                if q1760 < 0 { self.ast_restore(sv1761); }
                let n1757 = q1760;
                if n1757 < 0 || n1757 == r1755 { self.ast_restore(sv1758); break; }
                r1755 = n1757; k1756 += 1;
            }
            let t1754 = r1755;
            q1751 = t1754;
        }
        if q1751 < 0 { self.ast_restore(sv1752); }
        let res = q1751;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_operator(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_guard {
            let sid = self.classify_selmao(s, pos).0;
            if !mask128_has(0x0000820000000000u64, 0x0001000008001808u64, sid) { return -1; }
        }
        if !self.enter_recursive_rule() { return -1; }
        let res = self.r_operator_impl(s, pos);
        self.recursion_depth -= 1;
        res
    }
    fn r_operator_impl(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 208);
        let memo_key = self.memo_key(pos, 208);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let ast_mark = self.ast_checkpoint();
        if self.ast_mode { self.ast_push_enter(152, pos); }
        let mut q1764: i32 = pos;
        let sv1765 = self.ast_checkpoint();
        let t1766 = self.r_operator_1(s, q1764);
        q1764 = t1766;
        if q1764 >= 0 {
            let mut r1768: i32 = q1764;
            let sa1772 = self.ast_checkpoint();
            let mut k1769: i32 = 0;
            loop {
                let sv1771 = self.ast_checkpoint();
                let mut n1770: i32 = -1;
                let sv1774 = self.ast_checkpoint();
                let mut q1775: i32 = r1768;
                let sv1776 = self.ast_checkpoint();
                let t1777 = self.r_joik_jek(s, q1775);
                q1775 = t1777;
                if q1775 >= 0 {
                    let t1778 = self.r_operator_1(s, q1775);
                    q1775 = t1778;
                }
                if q1775 < 0 { self.ast_restore(sv1776); }
                let a1773 = q1775;
                if a1773 < 0 { self.ast_restore(sv1774); }
                n1770 = a1773;
                if n1770 < 0 {
                    let sv1780 = self.ast_checkpoint();
                    let mut q1781: i32 = r1768;
                    let sv1782 = self.ast_checkpoint();
                    let t1783 = self.r_joik(s, q1781);
                    q1781 = t1783;
                    if q1781 >= 0 {
                        let mut r1785: i32 = q1781;
                        let sv1788 = self.ast_checkpoint();
                        let n1787 = self.r_stag(s, r1785);
                        if n1787 < 0 { self.ast_restore(sv1788); }
                        let t1784 = if n1787 >= 0 { n1787 } else { r1785 };
                        q1781 = t1784;
                    }
                    if q1781 >= 0 {
                        let t1789 = self.r_KE_clause(s, q1781);
                        q1781 = t1789;
                    }
                    if q1781 >= 0 {
                        let mut r1791: i32 = q1781;
                        let sa1795 = self.ast_checkpoint();
                        let mut k1792: i32 = 0;
                        loop {
                            let sv1794 = self.ast_checkpoint();
                            let n1793 = self.r_free(s, r1791);
                            if n1793 < 0 || n1793 == r1791 { self.ast_restore(sv1794); break; }
                            r1791 = n1793; k1792 += 1;
                        }
                        let t1790 = r1791;
                        q1781 = t1790;
                    }
                    if q1781 >= 0 {
                        let t1796 = self.r_operator(s, q1781);
                        q1781 = t1796;
                    }
                    if q1781 >= 0 {
                        let mut r1798: i32 = q1781;
                        let sv1801 = self.ast_checkpoint();
                        let n1800 = self.r_KEhE_elidable(s, r1798);
                        if n1800 < 0 { self.ast_restore(sv1801); }
                        let t1797 = if n1800 >= 0 { n1800 } else { r1798 };
                        q1781 = t1797;
                    }
                    if q1781 >= 0 {
                        let mut r1803: i32 = q1781;
                        let sa1807 = self.ast_checkpoint();
                        let mut k1804: i32 = 0;
                        loop {
                            let sv1806 = self.ast_checkpoint();
                            let n1805 = self.r_free(s, r1803);
                            if n1805 < 0 || n1805 == r1803 { self.ast_restore(sv1806); break; }
                            r1803 = n1805; k1804 += 1;
                        }
                        let t1802 = r1803;
                        q1781 = t1802;
                    }
                    if q1781 < 0 { self.ast_restore(sv1782); }
                    let a1779 = q1781;
                    if a1779 < 0 { self.ast_restore(sv1780); }
                    n1770 = a1779;
                }
                if n1770 < 0 || n1770 == r1768 { self.ast_restore(sv1771); break; }
                r1768 = n1770; k1769 += 1;
            }
            let t1767 = r1768;
            q1764 = t1767;
        }
        if q1764 < 0 { self.ast_restore(sv1765); }
        let res = q1764;
        if self.ast_mode {
            if res >= 0 { self.ast_push_exit(152, res); } else { self.ast_restore(ast_mark); }
        }
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_operator_1(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_guard {
            let sid = self.classify_selmao(s, pos).0;
            if !mask128_has(0x0000820000000000u64, 0x0001000008001808u64, sid) { return -1; }
        }
        if !self.enter_recursive_rule() { return -1; }
        let res = self.r_operator_1_impl(s, pos);
        self.recursion_depth -= 1;
        res
    }
    fn r_operator_1_impl(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 209);
        let memo_key = self.memo_key(pos, 209);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut res: i32 = -1;
        let sv1809 = self.ast_checkpoint();
        let a1808 = self.r_operator_2(s, pos);
        if a1808 < 0 { self.ast_restore(sv1809); }
        res = a1808;
        if res < 0 {
            let sv1811 = self.ast_checkpoint();
            let mut q1812: i32 = pos;
            let sv1813 = self.ast_checkpoint();
            let t1814 = self.r_guhek(s, q1812);
            q1812 = t1814;
            if q1812 >= 0 {
                let t1815 = self.r_operator_1(s, q1812);
                q1812 = t1815;
            }
            if q1812 >= 0 {
                let t1816 = self.r_gik(s, q1812);
                q1812 = t1816;
            }
            if q1812 >= 0 {
                let t1817 = self.r_operator_2(s, q1812);
                q1812 = t1817;
            }
            if q1812 < 0 { self.ast_restore(sv1813); }
            let a1810 = q1812;
            if a1810 < 0 { self.ast_restore(sv1811); }
            res = a1810;
        }
        if res < 0 {
            let sv1819 = self.ast_checkpoint();
            let mut q1820: i32 = pos;
            let sv1821 = self.ast_checkpoint();
            let t1822 = self.r_operator_2(s, q1820);
            q1820 = t1822;
            if q1820 >= 0 {
                let mut t1823: i32 = -1;
                let sv1825 = self.ast_checkpoint();
                let a1824 = self.r_jek(s, q1820);
                if a1824 < 0 { self.ast_restore(sv1825); }
                t1823 = a1824;
                if t1823 < 0 {
                    let sv1827 = self.ast_checkpoint();
                    let a1826 = self.r_joik(s, q1820);
                    if a1826 < 0 { self.ast_restore(sv1827); }
                    t1823 = a1826;
                }
                q1820 = t1823;
            }
            if q1820 >= 0 {
                let mut r1829: i32 = q1820;
                let sv1832 = self.ast_checkpoint();
                let n1831 = self.r_stag(s, r1829);
                if n1831 < 0 { self.ast_restore(sv1832); }
                let t1828 = if n1831 >= 0 { n1831 } else { r1829 };
                q1820 = t1828;
            }
            if q1820 >= 0 {
                let t1833 = self.r_BO_clause(s, q1820);
                q1820 = t1833;
            }
            if q1820 >= 0 {
                let mut r1835: i32 = q1820;
                let sa1839 = self.ast_checkpoint();
                let mut k1836: i32 = 0;
                loop {
                    let sv1838 = self.ast_checkpoint();
                    let n1837 = self.r_free(s, r1835);
                    if n1837 < 0 || n1837 == r1835 { self.ast_restore(sv1838); break; }
                    r1835 = n1837; k1836 += 1;
                }
                let t1834 = r1835;
                q1820 = t1834;
            }
            if q1820 >= 0 {
                let t1840 = self.r_operator_1(s, q1820);
                q1820 = t1840;
            }
            if q1820 < 0 { self.ast_restore(sv1821); }
            let a1818 = q1820;
            if a1818 < 0 { self.ast_restore(sv1819); }
            res = a1818;
        }
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_operator_2(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_guard {
            let sid = self.classify_selmao(s, pos).0;
            if !mask128_has(0x0000800000000000u64, 0x0001000008001808u64, sid) { return -1; }
        }
        self.r_operator_2_fslow(s, pos)
    }
    #[inline(never)]
    fn r_operator_2_fslow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 210);
        let memo_key = self.memo_key(pos, 210);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut res: i32 = -1;
        let sv1842 = self.ast_checkpoint();
        let a1841 = self.r_mex_operator(s, pos);
        if a1841 < 0 { self.ast_restore(sv1842); }
        res = a1841;
        if res < 0 {
            let sv1844 = self.ast_checkpoint();
            let mut q1845: i32 = pos;
            let sv1846 = self.ast_checkpoint();
            let t1847 = self.r_KE_clause(s, q1845);
            q1845 = t1847;
            if q1845 >= 0 {
                let mut r1849: i32 = q1845;
                let sa1853 = self.ast_checkpoint();
                let mut k1850: i32 = 0;
                loop {
                    let sv1852 = self.ast_checkpoint();
                    let n1851 = self.r_free(s, r1849);
                    if n1851 < 0 || n1851 == r1849 { self.ast_restore(sv1852); break; }
                    r1849 = n1851; k1850 += 1;
                }
                let t1848 = r1849;
                q1845 = t1848;
            }
            if q1845 >= 0 {
                let t1854 = self.r_operator(s, q1845);
                q1845 = t1854;
            }
            if q1845 >= 0 {
                let mut r1856: i32 = q1845;
                let sv1859 = self.ast_checkpoint();
                let n1858 = self.r_KEhE_elidable(s, r1856);
                if n1858 < 0 { self.ast_restore(sv1859); }
                let t1855 = if n1858 >= 0 { n1858 } else { r1856 };
                q1845 = t1855;
            }
            if q1845 >= 0 {
                let mut r1861: i32 = q1845;
                let sa1865 = self.ast_checkpoint();
                let mut k1862: i32 = 0;
                loop {
                    let sv1864 = self.ast_checkpoint();
                    let n1863 = self.r_free(s, r1861);
                    if n1863 < 0 || n1863 == r1861 { self.ast_restore(sv1864); break; }
                    r1861 = n1863; k1862 += 1;
                }
                let t1860 = r1861;
                q1845 = t1860;
            }
            if q1845 < 0 { self.ast_restore(sv1846); }
            let a1843 = q1845;
            if a1843 < 0 { self.ast_restore(sv1844); }
            res = a1843;
        }
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_mex_operator(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_guard {
            let sid = self.classify_selmao(s, pos).0;
            if !mask128_has(0x0000000000000000u64, 0x0001000008001808u64, sid) { return -1; }
        }
        if !self.enter_recursive_rule() { return -1; }
        let res = self.r_mex_operator_impl(s, pos);
        self.recursion_depth -= 1;
        res
    }
    fn r_mex_operator_impl(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 200);
        let memo_key = self.memo_key(pos, 200);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let ast_mark = self.ast_checkpoint();
        if self.ast_mode { self.ast_push_enter(149, pos); }
        let mut res: i32 = -1;
        let sv1867 = self.ast_checkpoint();
        let mut q1868: i32 = pos;
        let sv1869 = self.ast_checkpoint();
        let t1870 = self.r_SE_clause(s, q1868);
        q1868 = t1870;
        if q1868 >= 0 {
            let mut r1872: i32 = q1868;
            let sa1876 = self.ast_checkpoint();
            let mut k1873: i32 = 0;
            loop {
                let sv1875 = self.ast_checkpoint();
                let n1874 = self.r_free(s, r1872);
                if n1874 < 0 || n1874 == r1872 { self.ast_restore(sv1875); break; }
                r1872 = n1874; k1873 += 1;
            }
            let t1871 = r1872;
            q1868 = t1871;
        }
        if q1868 >= 0 {
            let t1877 = self.r_mex_operator(s, q1868);
            q1868 = t1877;
        }
        if q1868 < 0 { self.ast_restore(sv1869); }
        let a1866 = q1868;
        if a1866 < 0 { self.ast_restore(sv1867); }
        res = a1866;
        if res < 0 {
            let sv1879 = self.ast_checkpoint();
            let mut q1880: i32 = pos;
            let sv1881 = self.ast_checkpoint();
            let t1882 = self.r_NAhE_clause(s, q1880);
            q1880 = t1882;
            if q1880 >= 0 {
                let mut r1884: i32 = q1880;
                let sa1888 = self.ast_checkpoint();
                let mut k1885: i32 = 0;
                loop {
                    let sv1887 = self.ast_checkpoint();
                    let n1886 = self.r_free(s, r1884);
                    if n1886 < 0 || n1886 == r1884 { self.ast_restore(sv1887); break; }
                    r1884 = n1886; k1885 += 1;
                }
                let t1883 = r1884;
                q1880 = t1883;
            }
            if q1880 >= 0 {
                let t1889 = self.r_mex_operator(s, q1880);
                q1880 = t1889;
            }
            if q1880 < 0 { self.ast_restore(sv1881); }
            let a1878 = q1880;
            if a1878 < 0 { self.ast_restore(sv1879); }
            res = a1878;
        }
        if res < 0 {
            let sv1891 = self.ast_checkpoint();
            let mut q1892: i32 = pos;
            let sv1893 = self.ast_checkpoint();
            let t1894 = self.r_MAhO_clause(s, q1892);
            q1892 = t1894;
            if q1892 >= 0 {
                let mut r1896: i32 = q1892;
                let sa1900 = self.ast_checkpoint();
                let mut k1897: i32 = 0;
                loop {
                    let sv1899 = self.ast_checkpoint();
                    let n1898 = self.r_free(s, r1896);
                    if n1898 < 0 || n1898 == r1896 { self.ast_restore(sv1899); break; }
                    r1896 = n1898; k1897 += 1;
                }
                let t1895 = r1896;
                q1892 = t1895;
            }
            if q1892 >= 0 {
                let t1901 = self.r_mex(s, q1892);
                q1892 = t1901;
            }
            if q1892 >= 0 {
                let mut r1903: i32 = q1892;
                let sv1906 = self.ast_checkpoint();
                let n1905 = self.r_TEhU_elidable(s, r1903);
                if n1905 < 0 { self.ast_restore(sv1906); }
                let t1902 = if n1905 >= 0 { n1905 } else { r1903 };
                q1892 = t1902;
            }
            if q1892 >= 0 {
                let mut r1908: i32 = q1892;
                let sa1912 = self.ast_checkpoint();
                let mut k1909: i32 = 0;
                loop {
                    let sv1911 = self.ast_checkpoint();
                    let n1910 = self.r_free(s, r1908);
                    if n1910 < 0 || n1910 == r1908 { self.ast_restore(sv1911); break; }
                    r1908 = n1910; k1909 += 1;
                }
                let t1907 = r1908;
                q1892 = t1907;
            }
            if q1892 < 0 { self.ast_restore(sv1893); }
            let a1890 = q1892;
            if a1890 < 0 { self.ast_restore(sv1891); }
            res = a1890;
        }
        if res < 0 {
            let sv1914 = self.ast_checkpoint();
            let mut q1915: i32 = pos;
            let sv1916 = self.ast_checkpoint();
            let t1917 = self.r_NAhU_clause(s, q1915);
            q1915 = t1917;
            if q1915 >= 0 {
                let mut r1919: i32 = q1915;
                let sa1923 = self.ast_checkpoint();
                let mut k1920: i32 = 0;
                loop {
                    let sv1922 = self.ast_checkpoint();
                    let n1921 = self.r_free(s, r1919);
                    if n1921 < 0 || n1921 == r1919 { self.ast_restore(sv1922); break; }
                    r1919 = n1921; k1920 += 1;
                }
                let t1918 = r1919;
                q1915 = t1918;
            }
            if q1915 >= 0 {
                let t1924 = self.r_selbri(s, q1915);
                q1915 = t1924;
            }
            if q1915 >= 0 {
                let mut r1926: i32 = q1915;
                let sv1929 = self.ast_checkpoint();
                let n1928 = self.r_TEhU_elidable(s, r1926);
                if n1928 < 0 { self.ast_restore(sv1929); }
                let t1925 = if n1928 >= 0 { n1928 } else { r1926 };
                q1915 = t1925;
            }
            if q1915 >= 0 {
                let mut r1931: i32 = q1915;
                let sa1935 = self.ast_checkpoint();
                let mut k1932: i32 = 0;
                loop {
                    let sv1934 = self.ast_checkpoint();
                    let n1933 = self.r_free(s, r1931);
                    if n1933 < 0 || n1933 == r1931 { self.ast_restore(sv1934); break; }
                    r1931 = n1933; k1932 += 1;
                }
                let t1930 = r1931;
                q1915 = t1930;
            }
            if q1915 < 0 { self.ast_restore(sv1916); }
            let a1913 = q1915;
            if a1913 < 0 { self.ast_restore(sv1914); }
            res = a1913;
        }
        if res < 0 {
            let sv1937 = self.ast_checkpoint();
            let mut q1938: i32 = pos;
            let sv1939 = self.ast_checkpoint();
            let t1940 = self.r_VUhU_clause(s, q1938);
            q1938 = t1940;
            if q1938 >= 0 {
                let mut r1942: i32 = q1938;
                let sa1946 = self.ast_checkpoint();
                let mut k1943: i32 = 0;
                loop {
                    let sv1945 = self.ast_checkpoint();
                    let n1944 = self.r_free(s, r1942);
                    if n1944 < 0 || n1944 == r1942 { self.ast_restore(sv1945); break; }
                    r1942 = n1944; k1943 += 1;
                }
                let t1941 = r1942;
                q1938 = t1941;
            }
            if q1938 < 0 { self.ast_restore(sv1939); }
            let a1936 = q1938;
            if a1936 < 0 { self.ast_restore(sv1937); }
            res = a1936;
        }
        if self.ast_mode {
            if res >= 0 { self.ast_push_exit(149, res); } else { self.ast_restore(ast_mark); }
        }
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_operand(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_guard {
            let sid = self.classify_selmao(s, pos).0;
            if !mask128_has(0x0304600C2A105104u64, 0x00345A0608902980u64, sid) { return -1; }
        }
        if !self.enter_recursive_rule() { return -1; }
        let res = self.r_operand_impl(s, pos);
        self.recursion_depth -= 1;
        res
    }
    fn r_operand_impl(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 204);
        let memo_key = self.memo_key(pos, 204);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let ast_mark = self.ast_checkpoint();
        if self.ast_mode { self.ast_push_enter(151, pos); }
        let mut q1947: i32 = pos;
        let sv1948 = self.ast_checkpoint();
        let t1949 = self.r_operand_1(s, q1947);
        q1947 = t1949;
        if q1947 >= 0 {
            let mut r1951: i32 = q1947;
            let sv1954 = self.ast_checkpoint();
            let mut q1955: i32 = r1951;
            let sv1956 = self.ast_checkpoint();
            let t1957 = self.r_joik_ek(s, q1955);
            q1955 = t1957;
            if q1955 >= 0 {
                let mut r1959: i32 = q1955;
                let sv1962 = self.ast_checkpoint();
                let n1961 = self.r_stag(s, r1959);
                if n1961 < 0 { self.ast_restore(sv1962); }
                let t1958 = if n1961 >= 0 { n1961 } else { r1959 };
                q1955 = t1958;
            }
            if q1955 >= 0 {
                let t1963 = self.r_KE_clause(s, q1955);
                q1955 = t1963;
            }
            if q1955 >= 0 {
                let mut r1965: i32 = q1955;
                let sa1969 = self.ast_checkpoint();
                let mut k1966: i32 = 0;
                loop {
                    let sv1968 = self.ast_checkpoint();
                    let n1967 = self.r_free(s, r1965);
                    if n1967 < 0 || n1967 == r1965 { self.ast_restore(sv1968); break; }
                    r1965 = n1967; k1966 += 1;
                }
                let t1964 = r1965;
                q1955 = t1964;
            }
            if q1955 >= 0 {
                let t1970 = self.r_operand(s, q1955);
                q1955 = t1970;
            }
            if q1955 >= 0 {
                let mut r1972: i32 = q1955;
                let sv1975 = self.ast_checkpoint();
                let n1974 = self.r_KEhE_elidable(s, r1972);
                if n1974 < 0 { self.ast_restore(sv1975); }
                let t1971 = if n1974 >= 0 { n1974 } else { r1972 };
                q1955 = t1971;
            }
            if q1955 >= 0 {
                let mut r1977: i32 = q1955;
                let sa1981 = self.ast_checkpoint();
                let mut k1978: i32 = 0;
                loop {
                    let sv1980 = self.ast_checkpoint();
                    let n1979 = self.r_free(s, r1977);
                    if n1979 < 0 || n1979 == r1977 { self.ast_restore(sv1980); break; }
                    r1977 = n1979; k1978 += 1;
                }
                let t1976 = r1977;
                q1955 = t1976;
            }
            if q1955 < 0 { self.ast_restore(sv1956); }
            let n1953 = q1955;
            if n1953 < 0 { self.ast_restore(sv1954); }
            let t1950 = if n1953 >= 0 { n1953 } else { r1951 };
            q1947 = t1950;
        }
        if q1947 < 0 { self.ast_restore(sv1948); }
        let res = q1947;
        if self.ast_mode {
            if res >= 0 { self.ast_push_exit(151, res); } else { self.ast_restore(ast_mark); }
        }
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_operand_1(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_guard {
            let sid = self.classify_selmao(s, pos).0;
            if !mask128_has(0x0304600C2A105104u64, 0x00345A0608902980u64, sid) { return -1; }
        }
        self.r_operand_1_fslow(s, pos)
    }
    #[inline(never)]
    fn r_operand_1_fslow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 205);
        let memo_key = self.memo_key(pos, 205);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q1982: i32 = pos;
        let sv1983 = self.ast_checkpoint();
        let t1984 = self.r_operand_2(s, q1982);
        q1982 = t1984;
        if q1982 >= 0 {
            let mut r1986: i32 = q1982;
            let sa1990 = self.ast_checkpoint();
            let mut k1987: i32 = 0;
            loop {
                let sv1989 = self.ast_checkpoint();
                let mut q1991: i32 = r1986;
                let sv1992 = self.ast_checkpoint();
                let t1993 = self.r_joik_ek(s, q1991);
                q1991 = t1993;
                if q1991 >= 0 {
                    let t1994 = self.r_operand_2(s, q1991);
                    q1991 = t1994;
                }
                if q1991 < 0 { self.ast_restore(sv1992); }
                let n1988 = q1991;
                if n1988 < 0 || n1988 == r1986 { self.ast_restore(sv1989); break; }
                r1986 = n1988; k1987 += 1;
            }
            let t1985 = r1986;
            q1982 = t1985;
        }
        if q1982 < 0 { self.ast_restore(sv1983); }
        let res = q1982;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_operand_2(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_guard {
            let sid = self.classify_selmao(s, pos).0;
            if !mask128_has(0x0304600C2A105104u64, 0x00345A0608902980u64, sid) { return -1; }
        }
        if !self.enter_recursive_rule() { return -1; }
        let res = self.r_operand_2_impl(s, pos);
        self.recursion_depth -= 1;
        res
    }
    fn r_operand_2_impl(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 206);
        let memo_key = self.memo_key(pos, 206);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q1995: i32 = pos;
        let sv1996 = self.ast_checkpoint();
        let t1997 = self.r_operand_3(s, q1995);
        q1995 = t1997;
        if q1995 >= 0 {
            let mut r1999: i32 = q1995;
            let sv2002 = self.ast_checkpoint();
            let mut q2003: i32 = r1999;
            let sv2004 = self.ast_checkpoint();
            let t2005 = self.r_joik_ek(s, q2003);
            q2003 = t2005;
            if q2003 >= 0 {
                let mut r2007: i32 = q2003;
                let sv2010 = self.ast_checkpoint();
                let n2009 = self.r_stag(s, r2007);
                if n2009 < 0 { self.ast_restore(sv2010); }
                let t2006 = if n2009 >= 0 { n2009 } else { r2007 };
                q2003 = t2006;
            }
            if q2003 >= 0 {
                let t2011 = self.r_BO_clause(s, q2003);
                q2003 = t2011;
            }
            if q2003 >= 0 {
                let mut r2013: i32 = q2003;
                let sa2017 = self.ast_checkpoint();
                let mut k2014: i32 = 0;
                loop {
                    let sv2016 = self.ast_checkpoint();
                    let n2015 = self.r_free(s, r2013);
                    if n2015 < 0 || n2015 == r2013 { self.ast_restore(sv2016); break; }
                    r2013 = n2015; k2014 += 1;
                }
                let t2012 = r2013;
                q2003 = t2012;
            }
            if q2003 >= 0 {
                let t2018 = self.r_operand_2(s, q2003);
                q2003 = t2018;
            }
            if q2003 < 0 { self.ast_restore(sv2004); }
            let n2001 = q2003;
            if n2001 < 0 { self.ast_restore(sv2002); }
            let t1998 = if n2001 >= 0 { n2001 } else { r1999 };
            q1995 = t1998;
        }
        if q1995 < 0 { self.ast_restore(sv1996); }
        let res = q1995;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_operand_3(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_guard {
            let sid = self.classify_selmao(s, pos).0;
            if !mask128_has(0x0304600C2A105104u64, 0x00345A0608902980u64, sid) { return -1; }
        }
        if !self.enter_recursive_rule() { return -1; }
        let res = self.r_operand_3_impl(s, pos);
        self.recursion_depth -= 1;
        res
    }
    fn r_operand_3_impl(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 207);
        let memo_key = self.memo_key(pos, 207);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut res: i32 = -1;
        let sv2020 = self.ast_checkpoint();
        let a2019 = self.r_quantifier(s, pos);
        if a2019 < 0 { self.ast_restore(sv2020); }
        res = a2019;
        if res < 0 {
            let sv2022 = self.ast_checkpoint();
            let mut q2023: i32 = pos;
            let sv2024 = self.ast_checkpoint();
            let t2025 = self.r_lerfu_string(s, q2023);
            q2023 = t2025;
            if q2023 >= 0 {
                let sv2028 = self.ast_checkpoint();
                let sm2029 = self.ast_mode;
                self.ast_mode = false;
                let l2027 = self.r_MOI_clause(s, q2023);
                self.ast_mode = sm2029;
                self.ast_restore(sv2028);
                let t2026 = if l2027 < 0 { q2023 } else { -1 };
                q2023 = t2026;
            }
            if q2023 >= 0 {
                let mut r2031: i32 = q2023;
                let sv2034 = self.ast_checkpoint();
                let n2033 = self.r_BOI_elidable(s, r2031);
                if n2033 < 0 { self.ast_restore(sv2034); }
                let t2030 = if n2033 >= 0 { n2033 } else { r2031 };
                q2023 = t2030;
            }
            if q2023 >= 0 {
                let mut r2036: i32 = q2023;
                let sa2040 = self.ast_checkpoint();
                let mut k2037: i32 = 0;
                loop {
                    let sv2039 = self.ast_checkpoint();
                    let n2038 = self.r_free(s, r2036);
                    if n2038 < 0 || n2038 == r2036 { self.ast_restore(sv2039); break; }
                    r2036 = n2038; k2037 += 1;
                }
                let t2035 = r2036;
                q2023 = t2035;
            }
            if q2023 < 0 { self.ast_restore(sv2024); }
            let a2021 = q2023;
            if a2021 < 0 { self.ast_restore(sv2022); }
            res = a2021;
        }
        if res < 0 {
            let sv2042 = self.ast_checkpoint();
            let mut q2043: i32 = pos;
            let sv2044 = self.ast_checkpoint();
            let t2045 = self.r_NIhE_clause(s, q2043);
            q2043 = t2045;
            if q2043 >= 0 {
                let mut r2047: i32 = q2043;
                let sa2051 = self.ast_checkpoint();
                let mut k2048: i32 = 0;
                loop {
                    let sv2050 = self.ast_checkpoint();
                    let n2049 = self.r_free(s, r2047);
                    if n2049 < 0 || n2049 == r2047 { self.ast_restore(sv2050); break; }
                    r2047 = n2049; k2048 += 1;
                }
                let t2046 = r2047;
                q2043 = t2046;
            }
            if q2043 >= 0 {
                let t2052 = self.r_selbri(s, q2043);
                q2043 = t2052;
            }
            if q2043 >= 0 {
                let mut r2054: i32 = q2043;
                let sv2057 = self.ast_checkpoint();
                let n2056 = self.r_TEhU_elidable(s, r2054);
                if n2056 < 0 { self.ast_restore(sv2057); }
                let t2053 = if n2056 >= 0 { n2056 } else { r2054 };
                q2043 = t2053;
            }
            if q2043 >= 0 {
                let mut r2059: i32 = q2043;
                let sa2063 = self.ast_checkpoint();
                let mut k2060: i32 = 0;
                loop {
                    let sv2062 = self.ast_checkpoint();
                    let n2061 = self.r_free(s, r2059);
                    if n2061 < 0 || n2061 == r2059 { self.ast_restore(sv2062); break; }
                    r2059 = n2061; k2060 += 1;
                }
                let t2058 = r2059;
                q2043 = t2058;
            }
            if q2043 < 0 { self.ast_restore(sv2044); }
            let a2041 = q2043;
            if a2041 < 0 { self.ast_restore(sv2042); }
            res = a2041;
        }
        if res < 0 {
            let sv2065 = self.ast_checkpoint();
            let mut q2066: i32 = pos;
            let sv2067 = self.ast_checkpoint();
            let t2068 = self.r_MOhE_clause(s, q2066);
            q2066 = t2068;
            if q2066 >= 0 {
                let mut r2070: i32 = q2066;
                let sa2074 = self.ast_checkpoint();
                let mut k2071: i32 = 0;
                loop {
                    let sv2073 = self.ast_checkpoint();
                    let n2072 = self.r_free(s, r2070);
                    if n2072 < 0 || n2072 == r2070 { self.ast_restore(sv2073); break; }
                    r2070 = n2072; k2071 += 1;
                }
                let t2069 = r2070;
                q2066 = t2069;
            }
            if q2066 >= 0 {
                let t2075 = self.r_sumti(s, q2066);
                q2066 = t2075;
            }
            if q2066 >= 0 {
                let mut r2077: i32 = q2066;
                let sv2080 = self.ast_checkpoint();
                let n2079 = self.r_TEhU_elidable(s, r2077);
                if n2079 < 0 { self.ast_restore(sv2080); }
                let t2076 = if n2079 >= 0 { n2079 } else { r2077 };
                q2066 = t2076;
            }
            if q2066 >= 0 {
                let mut r2082: i32 = q2066;
                let sa2086 = self.ast_checkpoint();
                let mut k2083: i32 = 0;
                loop {
                    let sv2085 = self.ast_checkpoint();
                    let n2084 = self.r_free(s, r2082);
                    if n2084 < 0 || n2084 == r2082 { self.ast_restore(sv2085); break; }
                    r2082 = n2084; k2083 += 1;
                }
                let t2081 = r2082;
                q2066 = t2081;
            }
            if q2066 < 0 { self.ast_restore(sv2067); }
            let a2064 = q2066;
            if a2064 < 0 { self.ast_restore(sv2065); }
            res = a2064;
        }
        if res < 0 {
            let sv2088 = self.ast_checkpoint();
            let mut q2089: i32 = pos;
            let sv2090 = self.ast_checkpoint();
            let t2091 = self.r_JOhI_clause(s, q2089);
            q2089 = t2091;
            if q2089 >= 0 {
                let mut r2093: i32 = q2089;
                let sa2097 = self.ast_checkpoint();
                let mut k2094: i32 = 0;
                loop {
                    let sv2096 = self.ast_checkpoint();
                    let n2095 = self.r_free(s, r2093);
                    if n2095 < 0 || n2095 == r2093 { self.ast_restore(sv2096); break; }
                    r2093 = n2095; k2094 += 1;
                }
                let t2092 = r2093;
                q2089 = t2092;
            }
            if q2089 >= 0 {
                let mut r2099: i32 = q2089;
                let sa2103 = self.ast_checkpoint();
                let mut k2100: i32 = 0;
                loop {
                    let sv2102 = self.ast_checkpoint();
                    let n2101 = self.r_mex_2(s, r2099);
                    if n2101 < 0 || n2101 == r2099 { self.ast_restore(sv2102); break; }
                    r2099 = n2101; k2100 += 1;
                }
                if k2100 < 1 { self.ast_restore(sa2103); }
                let t2098 = if k2100 >= 1 { r2099 } else { -1 };
                q2089 = t2098;
            }
            if q2089 >= 0 {
                let mut r2105: i32 = q2089;
                let sv2108 = self.ast_checkpoint();
                let n2107 = self.r_TEhU_elidable(s, r2105);
                if n2107 < 0 { self.ast_restore(sv2108); }
                let t2104 = if n2107 >= 0 { n2107 } else { r2105 };
                q2089 = t2104;
            }
            if q2089 >= 0 {
                let mut r2110: i32 = q2089;
                let sa2114 = self.ast_checkpoint();
                let mut k2111: i32 = 0;
                loop {
                    let sv2113 = self.ast_checkpoint();
                    let n2112 = self.r_free(s, r2110);
                    if n2112 < 0 || n2112 == r2110 { self.ast_restore(sv2113); break; }
                    r2110 = n2112; k2111 += 1;
                }
                let t2109 = r2110;
                q2089 = t2109;
            }
            if q2089 < 0 { self.ast_restore(sv2090); }
            let a2087 = q2089;
            if a2087 < 0 { self.ast_restore(sv2088); }
            res = a2087;
        }
        if res < 0 {
            let sv2116 = self.ast_checkpoint();
            let mut q2117: i32 = pos;
            let sv2118 = self.ast_checkpoint();
            let t2119 = self.r_gek(s, q2117);
            q2117 = t2119;
            if q2117 >= 0 {
                let t2120 = self.r_operand(s, q2117);
                q2117 = t2120;
            }
            if q2117 >= 0 {
                let t2121 = self.r_gik(s, q2117);
                q2117 = t2121;
            }
            if q2117 >= 0 {
                let t2122 = self.r_operand_3(s, q2117);
                q2117 = t2122;
            }
            if q2117 < 0 { self.ast_restore(sv2118); }
            let a2115 = q2117;
            if a2115 < 0 { self.ast_restore(sv2116); }
            res = a2115;
        }
        if res < 0 {
            let sv2124 = self.ast_checkpoint();
            let mut q2125: i32 = pos;
            let sv2126 = self.ast_checkpoint();
            let mut t2127: i32 = -1;
            let sv2129 = self.ast_checkpoint();
            let mut q2130: i32 = q2125;
            let sv2131 = self.ast_checkpoint();
            let t2132 = self.r_LAhE_clause(s, q2130);
            q2130 = t2132;
            if q2130 >= 0 {
                let mut r2134: i32 = q2130;
                let sa2138 = self.ast_checkpoint();
                let mut k2135: i32 = 0;
                loop {
                    let sv2137 = self.ast_checkpoint();
                    let n2136 = self.r_free(s, r2134);
                    if n2136 < 0 || n2136 == r2134 { self.ast_restore(sv2137); break; }
                    r2134 = n2136; k2135 += 1;
                }
                let t2133 = r2134;
                q2130 = t2133;
            }
            if q2130 < 0 { self.ast_restore(sv2131); }
            let a2128 = q2130;
            if a2128 < 0 { self.ast_restore(sv2129); }
            t2127 = a2128;
            if t2127 < 0 {
                let sv2140 = self.ast_checkpoint();
                let mut q2141: i32 = q2125;
                let sv2142 = self.ast_checkpoint();
                let t2143 = self.r_NAhE_clause(s, q2141);
                q2141 = t2143;
                if q2141 >= 0 {
                    let t2144 = self.r_BO_clause(s, q2141);
                    q2141 = t2144;
                }
                if q2141 >= 0 {
                    let mut r2146: i32 = q2141;
                    let sa2150 = self.ast_checkpoint();
                    let mut k2147: i32 = 0;
                    loop {
                        let sv2149 = self.ast_checkpoint();
                        let n2148 = self.r_free(s, r2146);
                        if n2148 < 0 || n2148 == r2146 { self.ast_restore(sv2149); break; }
                        r2146 = n2148; k2147 += 1;
                    }
                    let t2145 = r2146;
                    q2141 = t2145;
                }
                if q2141 < 0 { self.ast_restore(sv2142); }
                let a2139 = q2141;
                if a2139 < 0 { self.ast_restore(sv2140); }
                t2127 = a2139;
            }
            q2125 = t2127;
            if q2125 >= 0 {
                let t2151 = self.r_operand(s, q2125);
                q2125 = t2151;
            }
            if q2125 >= 0 {
                let mut r2153: i32 = q2125;
                let sv2156 = self.ast_checkpoint();
                let n2155 = self.r_LUhU_elidable(s, r2153);
                if n2155 < 0 { self.ast_restore(sv2156); }
                let t2152 = if n2155 >= 0 { n2155 } else { r2153 };
                q2125 = t2152;
            }
            if q2125 >= 0 {
                let mut r2158: i32 = q2125;
                let sa2162 = self.ast_checkpoint();
                let mut k2159: i32 = 0;
                loop {
                    let sv2161 = self.ast_checkpoint();
                    let n2160 = self.r_free(s, r2158);
                    if n2160 < 0 || n2160 == r2158 { self.ast_restore(sv2161); break; }
                    r2158 = n2160; k2159 += 1;
                }
                let t2157 = r2158;
                q2125 = t2157;
            }
            if q2125 < 0 { self.ast_restore(sv2126); }
            let a2123 = q2125;
            if a2123 < 0 { self.ast_restore(sv2124); }
            res = a2123;
        }
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_number(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_guard {
            if self.classify_selmao(s, pos).0 != 84 { return -1; }
        }
        self.r_number_fslow(s, pos)
    }
    #[inline(never)]
    fn r_number_fslow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 202);
        let memo_key = self.memo_key(pos, 202);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let ast_mark = self.ast_checkpoint();
        if self.ast_mode { self.ast_push_enter(150, pos); }
        let mut q2163: i32 = pos;
        let sv2164 = self.ast_checkpoint();
        let t2165 = self.r_PA_clause(s, q2163);
        q2163 = t2165;
        if q2163 >= 0 {
            let mut r2167: i32 = q2163;
            let sa2171 = self.ast_checkpoint();
            let mut k2168: i32 = 0;
            loop {
                let sv2170 = self.ast_checkpoint();
                let mut n2169: i32 = -1;
                let sv2173 = self.ast_checkpoint();
                let a2172 = self.r_PA_clause(s, r2167);
                if a2172 < 0 { self.ast_restore(sv2173); }
                n2169 = a2172;
                if n2169 < 0 {
                    let sv2175 = self.ast_checkpoint();
                    let a2174 = self.r_lerfu_word(s, r2167);
                    if a2174 < 0 { self.ast_restore(sv2175); }
                    n2169 = a2174;
                }
                if n2169 < 0 || n2169 == r2167 { self.ast_restore(sv2170); break; }
                r2167 = n2169; k2168 += 1;
            }
            let t2166 = r2167;
            q2163 = t2166;
        }
        if q2163 < 0 { self.ast_restore(sv2164); }
        let res = q2163;
        if self.ast_mode {
            if res >= 0 { self.ast_push_exit(150, res); } else { self.ast_restore(ast_mark); }
        }
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_lerfu_string(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_guard {
            let sid = self.classify_selmao(s, pos).0;
            if !mask128_has(0x0100000000001000u64, 0x0000000400000000u64, sid) { return -1; }
        }
        self.r_lerfu_string_fslow(s, pos)
    }
    #[inline(never)]
    fn r_lerfu_string_fslow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 189);
        let memo_key = self.memo_key(pos, 189);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let ast_mark = self.ast_checkpoint();
        if self.ast_mode { self.ast_push_enter(143, pos); }
        let mut q2176: i32 = pos;
        let sv2177 = self.ast_checkpoint();
        let t2178 = self.r_lerfu_word(s, q2176);
        q2176 = t2178;
        if q2176 >= 0 {
            let mut r2180: i32 = q2176;
            let sa2184 = self.ast_checkpoint();
            let mut k2181: i32 = 0;
            loop {
                let sv2183 = self.ast_checkpoint();
                let mut n2182: i32 = -1;
                let sv2186 = self.ast_checkpoint();
                let a2185 = self.r_PA_clause(s, r2180);
                if a2185 < 0 { self.ast_restore(sv2186); }
                n2182 = a2185;
                if n2182 < 0 {
                    let sv2188 = self.ast_checkpoint();
                    let a2187 = self.r_lerfu_word(s, r2180);
                    if a2187 < 0 { self.ast_restore(sv2188); }
                    n2182 = a2187;
                }
                if n2182 < 0 || n2182 == r2180 { self.ast_restore(sv2183); break; }
                r2180 = n2182; k2181 += 1;
            }
            let t2179 = r2180;
            q2176 = t2179;
        }
        if q2176 < 0 { self.ast_restore(sv2177); }
        let res = q2176;
        if self.ast_mode {
            if res >= 0 { self.ast_push_exit(143, res); } else { self.ast_restore(ast_mark); }
        }
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_lerfu_word(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_guard {
            let sid = self.classify_selmao(s, pos).0;
            if !mask128_has(0x0100000000001000u64, 0x0000000400000000u64, sid) { return -1; }
        }
        if !self.enter_recursive_rule() { return -1; }
        let res = self.r_lerfu_word_impl(s, pos);
        self.recursion_depth -= 1;
        res
    }
    fn r_lerfu_word_impl(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 190);
        let memo_key = self.memo_key(pos, 190);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let ast_mark = self.ast_checkpoint();
        if self.ast_mode { self.ast_push_enter(144, pos); }
        let mut res: i32 = -1;
        let sv2190 = self.ast_checkpoint();
        let a2189 = self.r_BY_clause(s, pos);
        if a2189 < 0 { self.ast_restore(sv2190); }
        res = a2189;
        if res < 0 {
            let sv2192 = self.ast_checkpoint();
            let mut q2193: i32 = pos;
            let sv2194 = self.ast_checkpoint();
            let t2195 = self.r_LAU_clause(s, q2193);
            q2193 = t2195;
            if q2193 >= 0 {
                let t2196 = self.r_lerfu_word(s, q2193);
                q2193 = t2196;
            }
            if q2193 < 0 { self.ast_restore(sv2194); }
            let a2191 = q2193;
            if a2191 < 0 { self.ast_restore(sv2192); }
            res = a2191;
        }
        if res < 0 {
            let sv2198 = self.ast_checkpoint();
            let mut q2199: i32 = pos;
            let sv2200 = self.ast_checkpoint();
            let t2201 = self.r_TEI_clause(s, q2199);
            q2199 = t2201;
            if q2199 >= 0 {
                let t2202 = self.r_lerfu_string(s, q2199);
                q2199 = t2202;
            }
            if q2199 >= 0 {
                let t2203 = self.r_FOI_clause(s, q2199);
                q2199 = t2203;
            }
            if q2199 < 0 { self.ast_restore(sv2200); }
            let a2197 = q2199;
            if a2197 < 0 { self.ast_restore(sv2198); }
            res = a2197;
        }
        if self.ast_mode {
            if res >= 0 { self.ast_push_exit(144, res); } else { self.ast_restore(ast_mark); }
        }
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_ek(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_guard {
            let sid = self.classify_selmao(s, pos).0;
            if !mask128_has(0x0000000000000002u64, 0x0000000008000200u64, sid) { return -1; }
        }
        self.r_ek_fslow(s, pos)
    }
    #[inline(never)]
    fn r_ek_fslow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 155);
        let memo_key = self.memo_key(pos, 155);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let ast_mark = self.ast_checkpoint();
        if self.ast_mode { self.ast_push_enter(129, pos); }
        let mut q2204: i32 = pos;
        let sv2205 = self.ast_checkpoint();
        let mut r2207: i32 = q2204;
        let sv2210 = self.ast_checkpoint();
        let n2209 = self.r_NA_clause(s, r2207);
        if n2209 < 0 { self.ast_restore(sv2210); }
        let t2206 = if n2209 >= 0 { n2209 } else { r2207 };
        q2204 = t2206;
        if q2204 >= 0 {
            let mut r2212: i32 = q2204;
            let sv2215 = self.ast_checkpoint();
            let n2214 = self.r_SE_clause(s, r2212);
            if n2214 < 0 { self.ast_restore(sv2215); }
            let t2211 = if n2214 >= 0 { n2214 } else { r2212 };
            q2204 = t2211;
        }
        if q2204 >= 0 {
            let t2216 = self.r_A_clause(s, q2204);
            q2204 = t2216;
        }
        if q2204 >= 0 {
            let mut r2218: i32 = q2204;
            let sv2221 = self.ast_checkpoint();
            let n2220 = self.r_NAI_clause(s, r2218);
            if n2220 < 0 { self.ast_restore(sv2221); }
            let t2217 = if n2220 >= 0 { n2220 } else { r2218 };
            q2204 = t2217;
        }
        if q2204 < 0 { self.ast_restore(sv2205); }
        let res = q2204;
        if self.ast_mode {
            if res >= 0 { self.ast_push_exit(129, res); } else { self.ast_restore(ast_mark); }
        }
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_gihek(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_guard {
            let sid = self.classify_selmao(s, pos).0;
            if !mask128_has(0x0000004000000000u64, 0x0000000008000200u64, sid) { return -1; }
        }
        self.r_gihek_fslow(s, pos)
    }
    #[inline(never)]
    fn r_gihek_fslow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 168);
        let memo_key = self.memo_key(pos, 168);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let ast_mark = self.ast_checkpoint();
        if self.ast_mode { self.ast_push_enter(135, pos); }
        let mut q2222: i32 = pos;
        let sv2223 = self.ast_checkpoint();
        let mut r2225: i32 = q2222;
        let sv2228 = self.ast_checkpoint();
        let n2227 = self.r_NA_clause(s, r2225);
        if n2227 < 0 { self.ast_restore(sv2228); }
        let t2224 = if n2227 >= 0 { n2227 } else { r2225 };
        q2222 = t2224;
        if q2222 >= 0 {
            let mut r2230: i32 = q2222;
            let sv2233 = self.ast_checkpoint();
            let n2232 = self.r_SE_clause(s, r2230);
            if n2232 < 0 { self.ast_restore(sv2233); }
            let t2229 = if n2232 >= 0 { n2232 } else { r2230 };
            q2222 = t2229;
        }
        if q2222 >= 0 {
            let t2234 = self.r_GIhA_clause(s, q2222);
            q2222 = t2234;
        }
        if q2222 >= 0 {
            let mut r2236: i32 = q2222;
            let sv2239 = self.ast_checkpoint();
            let n2238 = self.r_NAI_clause(s, r2236);
            if n2238 < 0 { self.ast_restore(sv2239); }
            let t2235 = if n2238 >= 0 { n2238 } else { r2236 };
            q2222 = t2235;
        }
        if q2222 < 0 { self.ast_restore(sv2223); }
        let res = q2222;
        if self.ast_mode {
            if res >= 0 { self.ast_push_exit(135, res); } else { self.ast_restore(ast_mark); }
        }
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_jek(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_guard {
            let sid = self.classify_selmao(s, pos).0;
            if !mask128_has(0x0000080000000000u64, 0x0000000008000200u64, sid) { return -1; }
        }
        self.r_jek_fslow(s, pos)
    }
    #[inline(never)]
    fn r_jek_fslow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 185);
        let memo_key = self.memo_key(pos, 185);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let ast_mark = self.ast_checkpoint();
        if self.ast_mode { self.ast_push_enter(141, pos); }
        let mut q2240: i32 = pos;
        let sv2241 = self.ast_checkpoint();
        let mut r2243: i32 = q2240;
        let sv2246 = self.ast_checkpoint();
        let n2245 = self.r_NA_clause(s, r2243);
        if n2245 < 0 { self.ast_restore(sv2246); }
        let t2242 = if n2245 >= 0 { n2245 } else { r2243 };
        q2240 = t2242;
        if q2240 >= 0 {
            let mut r2248: i32 = q2240;
            let sv2251 = self.ast_checkpoint();
            let n2250 = self.r_SE_clause(s, r2248);
            if n2250 < 0 { self.ast_restore(sv2251); }
            let t2247 = if n2250 >= 0 { n2250 } else { r2248 };
            q2240 = t2247;
        }
        if q2240 >= 0 {
            let t2252 = self.r_JA_clause(s, q2240);
            q2240 = t2252;
        }
        if q2240 >= 0 {
            let mut r2254: i32 = q2240;
            let sv2257 = self.ast_checkpoint();
            let n2256 = self.r_NAI_clause(s, r2254);
            if n2256 < 0 { self.ast_restore(sv2257); }
            let t2253 = if n2256 >= 0 { n2256 } else { r2254 };
            q2240 = t2253;
        }
        if q2240 < 0 { self.ast_restore(sv2241); }
        let res = q2240;
        if self.ast_mode {
            if res >= 0 { self.ast_push_exit(141, res); } else { self.ast_restore(ast_mark); }
        }
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_joik(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_guard {
            let sid = self.classify_selmao(s, pos).0;
            if !mask128_has(0x0000200800000100u64, 0x0000000008000000u64, sid) { return -1; }
        }
        self.r_joik_fslow(s, pos)
    }
    #[inline(never)]
    fn r_joik_fslow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 186);
        let memo_key = self.memo_key(pos, 186);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let ast_mark = self.ast_checkpoint();
        if self.ast_mode { self.ast_push_enter(142, pos); }
        let mut res: i32 = -1;
        let sv2259 = self.ast_checkpoint();
        let mut q2260: i32 = pos;
        let sv2261 = self.ast_checkpoint();
        let mut r2263: i32 = q2260;
        let sv2266 = self.ast_checkpoint();
        let n2265 = self.r_SE_clause(s, r2263);
        if n2265 < 0 { self.ast_restore(sv2266); }
        let t2262 = if n2265 >= 0 { n2265 } else { r2263 };
        q2260 = t2262;
        if q2260 >= 0 {
            let t2267 = self.r_JOI_clause(s, q2260);
            q2260 = t2267;
        }
        if q2260 >= 0 {
            let mut r2269: i32 = q2260;
            let sv2272 = self.ast_checkpoint();
            let n2271 = self.r_NAI_clause(s, r2269);
            if n2271 < 0 { self.ast_restore(sv2272); }
            let t2268 = if n2271 >= 0 { n2271 } else { r2269 };
            q2260 = t2268;
        }
        if q2260 < 0 { self.ast_restore(sv2261); }
        let a2258 = q2260;
        if a2258 < 0 { self.ast_restore(sv2259); }
        res = a2258;
        if res < 0 {
            let sv2274 = self.ast_checkpoint();
            let a2273 = self.r_interval(s, pos);
            if a2273 < 0 { self.ast_restore(sv2274); }
            res = a2273;
        }
        if res < 0 {
            let sv2276 = self.ast_checkpoint();
            let mut q2277: i32 = pos;
            let sv2278 = self.ast_checkpoint();
            let t2279 = self.r_GAhO_clause(s, q2277);
            q2277 = t2279;
            if q2277 >= 0 {
                let t2280 = self.r_interval(s, q2277);
                q2277 = t2280;
            }
            if q2277 >= 0 {
                let t2281 = self.r_GAhO_clause(s, q2277);
                q2277 = t2281;
            }
            if q2277 < 0 { self.ast_restore(sv2278); }
            let a2275 = q2277;
            if a2275 < 0 { self.ast_restore(sv2276); }
            res = a2275;
        }
        if self.ast_mode {
            if res >= 0 { self.ast_push_exit(142, res); } else { self.ast_restore(ast_mark); }
        }
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_interval(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_guard {
            let sid = self.classify_selmao(s, pos).0;
            if !mask128_has(0x0000000000000100u64, 0x0000000008000000u64, sid) { return -1; }
        }
        self.r_interval_fslow(s, pos)
    }
    #[inline(never)]
    fn r_interval_fslow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 182);
        let memo_key = self.memo_key(pos, 182);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q2282: i32 = pos;
        let sv2283 = self.ast_checkpoint();
        let mut r2285: i32 = q2282;
        let sv2288 = self.ast_checkpoint();
        let n2287 = self.r_SE_clause(s, r2285);
        if n2287 < 0 { self.ast_restore(sv2288); }
        let t2284 = if n2287 >= 0 { n2287 } else { r2285 };
        q2282 = t2284;
        if q2282 >= 0 {
            let t2289 = self.r_BIhI_clause(s, q2282);
            q2282 = t2289;
        }
        if q2282 >= 0 {
            let mut r2291: i32 = q2282;
            let sv2294 = self.ast_checkpoint();
            let n2293 = self.r_NAI_clause(s, r2291);
            if n2293 < 0 { self.ast_restore(sv2294); }
            let t2290 = if n2293 >= 0 { n2293 } else { r2291 };
            q2282 = t2290;
        }
        if q2282 < 0 { self.ast_restore(sv2283); }
        let res = q2282;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_joik_ek(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_guard {
            let sid = self.classify_selmao(s, pos).0;
            if !mask128_has(0x0000200800000102u64, 0x0000000008000200u64, sid) { return -1; }
        }
        self.r_joik_ek_fslow(s, pos)
    }
    #[inline(never)]
    fn r_joik_ek_fslow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 187);
        let memo_key = self.memo_key(pos, 187);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut res: i32 = -1;
        let sv2296 = self.ast_checkpoint();
        let mut q2297: i32 = pos;
        let sv2298 = self.ast_checkpoint();
        let t2299 = self.r_joik(s, q2297);
        q2297 = t2299;
        if q2297 >= 0 {
            let mut r2301: i32 = q2297;
            let sa2305 = self.ast_checkpoint();
            let mut k2302: i32 = 0;
            loop {
                let sv2304 = self.ast_checkpoint();
                let n2303 = self.r_free(s, r2301);
                if n2303 < 0 || n2303 == r2301 { self.ast_restore(sv2304); break; }
                r2301 = n2303; k2302 += 1;
            }
            let t2300 = r2301;
            q2297 = t2300;
        }
        if q2297 < 0 { self.ast_restore(sv2298); }
        let a2295 = q2297;
        if a2295 < 0 { self.ast_restore(sv2296); }
        res = a2295;
        if res < 0 {
            let sv2307 = self.ast_checkpoint();
            let mut q2308: i32 = pos;
            let sv2309 = self.ast_checkpoint();
            let t2310 = self.r_ek(s, q2308);
            q2308 = t2310;
            if q2308 >= 0 {
                let mut r2312: i32 = q2308;
                let sa2316 = self.ast_checkpoint();
                let mut k2313: i32 = 0;
                loop {
                    let sv2315 = self.ast_checkpoint();
                    let n2314 = self.r_free(s, r2312);
                    if n2314 < 0 || n2314 == r2312 { self.ast_restore(sv2315); break; }
                    r2312 = n2314; k2313 += 1;
                }
                let t2311 = r2312;
                q2308 = t2311;
            }
            if q2308 < 0 { self.ast_restore(sv2309); }
            let a2306 = q2308;
            if a2306 < 0 { self.ast_restore(sv2307); }
            res = a2306;
        }
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_joik_jek(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_guard {
            let sid = self.classify_selmao(s, pos).0;
            if !mask128_has(0x0000280800000100u64, 0x0000000008000200u64, sid) { return -1; }
        }
        self.r_joik_jek_fslow(s, pos)
    }
    #[inline(never)]
    fn r_joik_jek_fslow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 188);
        let memo_key = self.memo_key(pos, 188);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut res: i32 = -1;
        let sv2318 = self.ast_checkpoint();
        let mut q2319: i32 = pos;
        let sv2320 = self.ast_checkpoint();
        let t2321 = self.r_joik(s, q2319);
        q2319 = t2321;
        if q2319 >= 0 {
            let mut r2323: i32 = q2319;
            let sa2327 = self.ast_checkpoint();
            let mut k2324: i32 = 0;
            loop {
                let sv2326 = self.ast_checkpoint();
                let n2325 = self.r_free(s, r2323);
                if n2325 < 0 || n2325 == r2323 { self.ast_restore(sv2326); break; }
                r2323 = n2325; k2324 += 1;
            }
            let t2322 = r2323;
            q2319 = t2322;
        }
        if q2319 < 0 { self.ast_restore(sv2320); }
        let a2317 = q2319;
        if a2317 < 0 { self.ast_restore(sv2318); }
        res = a2317;
        if res < 0 {
            let sv2329 = self.ast_checkpoint();
            let mut q2330: i32 = pos;
            let sv2331 = self.ast_checkpoint();
            let t2332 = self.r_jek(s, q2330);
            q2330 = t2332;
            if q2330 >= 0 {
                let mut r2334: i32 = q2330;
                let sa2338 = self.ast_checkpoint();
                let mut k2335: i32 = 0;
                loop {
                    let sv2337 = self.ast_checkpoint();
                    let n2336 = self.r_free(s, r2334);
                    if n2336 < 0 || n2336 == r2334 { self.ast_restore(sv2337); break; }
                    r2334 = n2336; k2335 += 1;
                }
                let t2333 = r2334;
                q2330 = t2333;
            }
            if q2330 < 0 { self.ast_restore(sv2331); }
            let a2328 = q2330;
            if a2328 < 0 { self.ast_restore(sv2329); }
            res = a2328;
        }
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_gek(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_guard {
            let sid = self.classify_selmao(s, pos).0;
            if !mask128_has(0x0004200C2A104104u64, 0x0034520208900900u64, sid) { return -1; }
        }
        self.r_gek_fslow(s, pos)
    }
    #[inline(never)]
    fn r_gek_fslow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 166);
        let memo_key = self.memo_key(pos, 166);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let ast_mark = self.ast_checkpoint();
        if self.ast_mode { self.ast_push_enter(133, pos); }
        let mut res: i32 = -1;
        let sv2340 = self.ast_checkpoint();
        let mut q2341: i32 = pos;
        let sv2342 = self.ast_checkpoint();
        let mut r2344: i32 = q2341;
        let sv2347 = self.ast_checkpoint();
        let n2346 = self.r_SE_clause(s, r2344);
        if n2346 < 0 { self.ast_restore(sv2347); }
        let t2343 = if n2346 >= 0 { n2346 } else { r2344 };
        q2341 = t2343;
        if q2341 >= 0 {
            let t2348 = self.r_GA_clause(s, q2341);
            q2341 = t2348;
        }
        if q2341 >= 0 {
            let mut r2350: i32 = q2341;
            let sv2353 = self.ast_checkpoint();
            let n2352 = self.r_NAI_clause(s, r2350);
            if n2352 < 0 { self.ast_restore(sv2353); }
            let t2349 = if n2352 >= 0 { n2352 } else { r2350 };
            q2341 = t2349;
        }
        if q2341 >= 0 {
            let mut r2355: i32 = q2341;
            let sa2359 = self.ast_checkpoint();
            let mut k2356: i32 = 0;
            loop {
                let sv2358 = self.ast_checkpoint();
                let n2357 = self.r_free(s, r2355);
                if n2357 < 0 || n2357 == r2355 { self.ast_restore(sv2358); break; }
                r2355 = n2357; k2356 += 1;
            }
            let t2354 = r2355;
            q2341 = t2354;
        }
        if q2341 < 0 { self.ast_restore(sv2342); }
        let a2339 = q2341;
        if a2339 < 0 { self.ast_restore(sv2340); }
        res = a2339;
        if res < 0 {
            let sv2361 = self.ast_checkpoint();
            let mut q2362: i32 = pos;
            let sv2363 = self.ast_checkpoint();
            let t2364 = self.r_joik(s, q2362);
            q2362 = t2364;
            if q2362 >= 0 {
                let t2365 = self.r_GI_clause(s, q2362);
                q2362 = t2365;
            }
            if q2362 >= 0 {
                let mut r2367: i32 = q2362;
                let sa2371 = self.ast_checkpoint();
                let mut k2368: i32 = 0;
                loop {
                    let sv2370 = self.ast_checkpoint();
                    let n2369 = self.r_free(s, r2367);
                    if n2369 < 0 || n2369 == r2367 { self.ast_restore(sv2370); break; }
                    r2367 = n2369; k2368 += 1;
                }
                let t2366 = r2367;
                q2362 = t2366;
            }
            if q2362 < 0 { self.ast_restore(sv2363); }
            let a2360 = q2362;
            if a2360 < 0 { self.ast_restore(sv2361); }
            res = a2360;
        }
        if res < 0 {
            let sv2373 = self.ast_checkpoint();
            let mut q2374: i32 = pos;
            let sv2375 = self.ast_checkpoint();
            let t2376 = self.r_stag(s, q2374);
            q2374 = t2376;
            if q2374 >= 0 {
                let t2377 = self.r_gik(s, q2374);
                q2374 = t2377;
            }
            if q2374 < 0 { self.ast_restore(sv2375); }
            let a2372 = q2374;
            if a2372 < 0 { self.ast_restore(sv2373); }
            res = a2372;
        }
        if self.ast_mode {
            if res >= 0 { self.ast_push_exit(133, res); } else { self.ast_restore(ast_mark); }
        }
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_guhek(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_guard {
            let sid = self.classify_selmao(s, pos).0;
            if !mask128_has(0x0000020000000000u64, 0x0000000008000000u64, sid) { return -1; }
        }
        self.r_guhek_fslow(s, pos)
    }
    #[inline(never)]
    fn r_guhek_fslow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 172);
        let memo_key = self.memo_key(pos, 172);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let ast_mark = self.ast_checkpoint();
        if self.ast_mode { self.ast_push_enter(138, pos); }
        let mut q2378: i32 = pos;
        let sv2379 = self.ast_checkpoint();
        let mut r2381: i32 = q2378;
        let sv2384 = self.ast_checkpoint();
        let n2383 = self.r_SE_clause(s, r2381);
        if n2383 < 0 { self.ast_restore(sv2384); }
        let t2380 = if n2383 >= 0 { n2383 } else { r2381 };
        q2378 = t2380;
        if q2378 >= 0 {
            let t2385 = self.r_GUhA_clause(s, q2378);
            q2378 = t2385;
        }
        if q2378 >= 0 {
            let mut r2387: i32 = q2378;
            let sv2390 = self.ast_checkpoint();
            let n2389 = self.r_NAI_clause(s, r2387);
            if n2389 < 0 { self.ast_restore(sv2390); }
            let t2386 = if n2389 >= 0 { n2389 } else { r2387 };
            q2378 = t2386;
        }
        if q2378 >= 0 {
            let mut r2392: i32 = q2378;
            let sa2396 = self.ast_checkpoint();
            let mut k2393: i32 = 0;
            loop {
                let sv2395 = self.ast_checkpoint();
                let n2394 = self.r_free(s, r2392);
                if n2394 < 0 || n2394 == r2392 { self.ast_restore(sv2395); break; }
                r2392 = n2394; k2393 += 1;
            }
            let t2391 = r2392;
            q2378 = t2391;
        }
        if q2378 < 0 { self.ast_restore(sv2379); }
        let res = q2378;
        if self.ast_mode {
            if res >= 0 { self.ast_push_exit(138, res); } else { self.ast_restore(ast_mark); }
        }
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_gik(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_guard {
            if self.classify_selmao(s, pos).0 != 37 { return -1; }
        }
        self.r_gik_fslow(s, pos)
    }
    #[inline(never)]
    fn r_gik_fslow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 169);
        let memo_key = self.memo_key(pos, 169);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let ast_mark = self.ast_checkpoint();
        if self.ast_mode { self.ast_push_enter(136, pos); }
        let mut q2397: i32 = pos;
        let sv2398 = self.ast_checkpoint();
        let t2399 = self.r_GI_clause(s, q2397);
        q2397 = t2399;
        if q2397 >= 0 {
            let mut r2401: i32 = q2397;
            let sv2404 = self.ast_checkpoint();
            let n2403 = self.r_NAI_clause(s, r2401);
            if n2403 < 0 { self.ast_restore(sv2404); }
            let t2400 = if n2403 >= 0 { n2403 } else { r2401 };
            q2397 = t2400;
        }
        if q2397 >= 0 {
            let mut r2406: i32 = q2397;
            let sa2410 = self.ast_checkpoint();
            let mut k2407: i32 = 0;
            loop {
                let sv2409 = self.ast_checkpoint();
                let n2408 = self.r_free(s, r2406);
                if n2408 < 0 || n2408 == r2406 { self.ast_restore(sv2409); break; }
                r2406 = n2408; k2407 += 1;
            }
            let t2405 = r2406;
            q2397 = t2405;
        }
        if q2397 < 0 { self.ast_restore(sv2398); }
        let res = q2397;
        if self.ast_mode {
            if res >= 0 { self.ast_push_exit(136, res); } else { self.ast_restore(ast_mark); }
        }
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_tag(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_guard {
            let sid = self.classify_selmao(s, pos).0;
            if !mask128_has(0x000400002A104004u64, 0x0034520208900900u64, sid) { return -1; }
        }
        self.r_tag_fslow(s, pos)
    }
    #[inline(never)]
    fn r_tag_fslow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 272);
        let memo_key = self.memo_key(pos, 272);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let ast_mark = self.ast_checkpoint();
        if self.ast_mode { self.ast_push_enter(172, pos); }
        let mut q2411: i32 = pos;
        let sv2412 = self.ast_checkpoint();
        let t2413 = self.r_tense_modal(s, q2411);
        q2411 = t2413;
        if q2411 >= 0 {
            let mut r2415: i32 = q2411;
            let sa2419 = self.ast_checkpoint();
            let mut k2416: i32 = 0;
            loop {
                let sv2418 = self.ast_checkpoint();
                let mut q2420: i32 = r2415;
                let sv2421 = self.ast_checkpoint();
                let t2422 = self.r_joik_jek(s, q2420);
                q2420 = t2422;
                if q2420 >= 0 {
                    let t2423 = self.r_tense_modal(s, q2420);
                    q2420 = t2423;
                }
                if q2420 < 0 { self.ast_restore(sv2421); }
                let n2417 = q2420;
                if n2417 < 0 || n2417 == r2415 { self.ast_restore(sv2418); break; }
                r2415 = n2417; k2416 += 1;
            }
            let t2414 = r2415;
            q2411 = t2414;
        }
        if q2411 < 0 { self.ast_restore(sv2412); }
        let res = q2411;
        if self.ast_mode {
            if res >= 0 { self.ast_push_exit(172, res); } else { self.ast_restore(ast_mark); }
        }
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_stag(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_guard {
            let sid = self.classify_selmao(s, pos).0;
            if !mask128_has(0x000400002A104004u64, 0x0034520208900900u64, sid) { return -1; }
        }
        self.r_stag_fslow(s, pos)
    }
    #[inline(never)]
    fn r_stag_fslow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 244);
        let memo_key = self.memo_key(pos, 244);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let ast_mark = self.ast_checkpoint();
        if self.ast_mode { self.ast_push_enter(165, pos); }
        let mut res: i32 = -1;
        let sv2425 = self.ast_checkpoint();
        let mut q2426: i32 = pos;
        let sv2427 = self.ast_checkpoint();
        let t2428 = self.r_simple_tense_modal(s, q2426);
        q2426 = t2428;
        if q2426 >= 0 {
            let mut r2430: i32 = q2426;
            let sa2434 = self.ast_checkpoint();
            let mut k2431: i32 = 0;
            loop {
                let sv2433 = self.ast_checkpoint();
                let mut q2435: i32 = r2430;
                let sv2436 = self.ast_checkpoint();
                let mut t2437: i32 = -1;
                let sv2439 = self.ast_checkpoint();
                let a2438 = self.r_jek(s, q2435);
                if a2438 < 0 { self.ast_restore(sv2439); }
                t2437 = a2438;
                if t2437 < 0 {
                    let sv2441 = self.ast_checkpoint();
                    let a2440 = self.r_joik(s, q2435);
                    if a2440 < 0 { self.ast_restore(sv2441); }
                    t2437 = a2440;
                }
                q2435 = t2437;
                if q2435 >= 0 {
                    let t2442 = self.r_simple_tense_modal(s, q2435);
                    q2435 = t2442;
                }
                if q2435 < 0 { self.ast_restore(sv2436); }
                let n2432 = q2435;
                if n2432 < 0 || n2432 == r2430 { self.ast_restore(sv2433); break; }
                r2430 = n2432; k2431 += 1;
            }
            let t2429 = r2430;
            q2426 = t2429;
        }
        if q2426 < 0 { self.ast_restore(sv2427); }
        let a2424 = q2426;
        if a2424 < 0 { self.ast_restore(sv2425); }
        res = a2424;
        if res < 0 {
            let sv2444 = self.ast_checkpoint();
            let mut q2445: i32 = pos;
            let sv2446 = self.ast_checkpoint();
            let t2447 = self.r_tense_modal(s, q2445);
            q2445 = t2447;
            if q2445 >= 0 {
                let mut r2449: i32 = q2445;
                let sa2453 = self.ast_checkpoint();
                let mut k2450: i32 = 0;
                loop {
                    let sv2452 = self.ast_checkpoint();
                    let mut q2454: i32 = r2449;
                    let sv2455 = self.ast_checkpoint();
                    let t2456 = self.r_joik_jek(s, q2454);
                    q2454 = t2456;
                    if q2454 >= 0 {
                        let t2457 = self.r_tense_modal(s, q2454);
                        q2454 = t2457;
                    }
                    if q2454 < 0 { self.ast_restore(sv2455); }
                    let n2451 = q2454;
                    if n2451 < 0 || n2451 == r2449 { self.ast_restore(sv2452); break; }
                    r2449 = n2451; k2450 += 1;
                }
                let t2448 = r2449;
                q2445 = t2448;
            }
            if q2445 < 0 { self.ast_restore(sv2446); }
            let a2443 = q2445;
            if a2443 < 0 { self.ast_restore(sv2444); }
            res = a2443;
        }
        if self.ast_mode {
            if res >= 0 { self.ast_push_exit(165, res); } else { self.ast_restore(ast_mark); }
        }
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_tense_modal(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_guard {
            let sid = self.classify_selmao(s, pos).0;
            if !mask128_has(0x000400002A104004u64, 0x0034520208900900u64, sid) { return -1; }
        }
        self.r_tense_modal_fslow(s, pos)
    }
    #[inline(never)]
    fn r_tense_modal_fslow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 277);
        let memo_key = self.memo_key(pos, 277);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let ast_mark = self.ast_checkpoint();
        if self.ast_mode { self.ast_push_enter(176, pos); }
        let mut res: i32 = -1;
        let sv2459 = self.ast_checkpoint();
        let mut q2460: i32 = pos;
        let sv2461 = self.ast_checkpoint();
        let t2462 = self.r_simple_tense_modal(s, q2460);
        q2460 = t2462;
        if q2460 >= 0 {
            let mut r2464: i32 = q2460;
            let sa2468 = self.ast_checkpoint();
            let mut k2465: i32 = 0;
            loop {
                let sv2467 = self.ast_checkpoint();
                let n2466 = self.r_free(s, r2464);
                if n2466 < 0 || n2466 == r2464 { self.ast_restore(sv2467); break; }
                r2464 = n2466; k2465 += 1;
            }
            let t2463 = r2464;
            q2460 = t2463;
        }
        if q2460 < 0 { self.ast_restore(sv2461); }
        let a2458 = q2460;
        if a2458 < 0 { self.ast_restore(sv2459); }
        res = a2458;
        if res < 0 {
            let sv2470 = self.ast_checkpoint();
            let mut q2471: i32 = pos;
            let sv2472 = self.ast_checkpoint();
            let t2473 = self.r_FIhO_clause(s, q2471);
            q2471 = t2473;
            if q2471 >= 0 {
                let mut r2475: i32 = q2471;
                let sa2479 = self.ast_checkpoint();
                let mut k2476: i32 = 0;
                loop {
                    let sv2478 = self.ast_checkpoint();
                    let n2477 = self.r_free(s, r2475);
                    if n2477 < 0 || n2477 == r2475 { self.ast_restore(sv2478); break; }
                    r2475 = n2477; k2476 += 1;
                }
                let t2474 = r2475;
                q2471 = t2474;
            }
            if q2471 >= 0 {
                let t2480 = self.r_selbri(s, q2471);
                q2471 = t2480;
            }
            if q2471 >= 0 {
                let mut r2482: i32 = q2471;
                let sv2485 = self.ast_checkpoint();
                let n2484 = self.r_FEhU_elidable(s, r2482);
                if n2484 < 0 { self.ast_restore(sv2485); }
                let t2481 = if n2484 >= 0 { n2484 } else { r2482 };
                q2471 = t2481;
            }
            if q2471 >= 0 {
                let mut r2487: i32 = q2471;
                let sa2491 = self.ast_checkpoint();
                let mut k2488: i32 = 0;
                loop {
                    let sv2490 = self.ast_checkpoint();
                    let n2489 = self.r_free(s, r2487);
                    if n2489 < 0 || n2489 == r2487 { self.ast_restore(sv2490); break; }
                    r2487 = n2489; k2488 += 1;
                }
                let t2486 = r2487;
                q2471 = t2486;
            }
            if q2471 < 0 { self.ast_restore(sv2472); }
            let a2469 = q2471;
            if a2469 < 0 { self.ast_restore(sv2470); }
            res = a2469;
        }
        if self.ast_mode {
            if res >= 0 { self.ast_push_exit(176, res); } else { self.ast_restore(ast_mark); }
        }
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_simple_tense_modal(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_guard {
            let sid = self.classify_selmao(s, pos).0;
            if !mask128_has(0x000400000A104004u64, 0x0034520208900900u64, sid) { return -1; }
        }
        self.r_simple_tense_modal_fslow(s, pos)
    }
    #[inline(never)]
    fn r_simple_tense_modal_fslow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 237);
        let memo_key = self.memo_key(pos, 237);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut res: i32 = -1;
        let sv2493 = self.ast_checkpoint();
        let mut q2494: i32 = pos;
        let sv2495 = self.ast_checkpoint();
        let mut r2497: i32 = q2494;
        let sv2500 = self.ast_checkpoint();
        let n2499 = self.r_NAhE_clause(s, r2497);
        if n2499 < 0 { self.ast_restore(sv2500); }
        let t2496 = if n2499 >= 0 { n2499 } else { r2497 };
        q2494 = t2496;
        if q2494 >= 0 {
            let mut r2502: i32 = q2494;
            let sv2505 = self.ast_checkpoint();
            let n2504 = self.r_SE_clause(s, r2502);
            if n2504 < 0 { self.ast_restore(sv2505); }
            let t2501 = if n2504 >= 0 { n2504 } else { r2502 };
            q2494 = t2501;
        }
        if q2494 >= 0 {
            let t2506 = self.r_BAI_clause(s, q2494);
            q2494 = t2506;
        }
        if q2494 >= 0 {
            let mut r2508: i32 = q2494;
            let sv2511 = self.ast_checkpoint();
            let n2510 = self.r_NAI_clause(s, r2508);
            if n2510 < 0 { self.ast_restore(sv2511); }
            let t2507 = if n2510 >= 0 { n2510 } else { r2508 };
            q2494 = t2507;
        }
        if q2494 >= 0 {
            let mut r2513: i32 = q2494;
            let sv2516 = self.ast_checkpoint();
            let n2515 = self.r_KI_clause(s, r2513);
            if n2515 < 0 { self.ast_restore(sv2516); }
            let t2512 = if n2515 >= 0 { n2515 } else { r2513 };
            q2494 = t2512;
        }
        if q2494 < 0 { self.ast_restore(sv2495); }
        let a2492 = q2494;
        if a2492 < 0 { self.ast_restore(sv2493); }
        res = a2492;
        if res < 0 {
            let sv2518 = self.ast_checkpoint();
            let mut q2519: i32 = pos;
            let sv2520 = self.ast_checkpoint();
            let mut r2522: i32 = q2519;
            let sv2525 = self.ast_checkpoint();
            let n2524 = self.r_NAhE_clause(s, r2522);
            if n2524 < 0 { self.ast_restore(sv2525); }
            let t2521 = if n2524 >= 0 { n2524 } else { r2522 };
            q2519 = t2521;
            if q2519 >= 0 {
                let mut t2526: i32 = -1;
                let sv2528 = self.ast_checkpoint();
                let mut q2529: i32 = q2519;
                let sv2530 = self.ast_checkpoint();
                let t2531 = self.r_time(s, q2529);
                q2529 = t2531;
                if q2529 >= 0 {
                    let mut r2533: i32 = q2529;
                    let sv2536 = self.ast_checkpoint();
                    let n2535 = self.r_space(s, r2533);
                    if n2535 < 0 { self.ast_restore(sv2536); }
                    let t2532 = if n2535 >= 0 { n2535 } else { r2533 };
                    q2529 = t2532;
                }
                if q2529 < 0 { self.ast_restore(sv2530); }
                let a2527 = q2529;
                if a2527 < 0 { self.ast_restore(sv2528); }
                t2526 = a2527;
                if t2526 < 0 {
                    let sv2538 = self.ast_checkpoint();
                    let mut q2539: i32 = q2519;
                    let sv2540 = self.ast_checkpoint();
                    let t2541 = self.r_space(s, q2539);
                    q2539 = t2541;
                    if q2539 >= 0 {
                        let mut r2543: i32 = q2539;
                        let sv2546 = self.ast_checkpoint();
                        let n2545 = self.r_time(s, r2543);
                        if n2545 < 0 { self.ast_restore(sv2546); }
                        let t2542 = if n2545 >= 0 { n2545 } else { r2543 };
                        q2539 = t2542;
                    }
                    if q2539 < 0 { self.ast_restore(sv2540); }
                    let a2537 = q2539;
                    if a2537 < 0 { self.ast_restore(sv2538); }
                    t2526 = a2537;
                }
                q2519 = t2526;
            }
            if q2519 >= 0 {
                let mut r2548: i32 = q2519;
                let sv2551 = self.ast_checkpoint();
                let n2550 = self.r_CAhA_clause(s, r2548);
                if n2550 < 0 { self.ast_restore(sv2551); }
                let t2547 = if n2550 >= 0 { n2550 } else { r2548 };
                q2519 = t2547;
            }
            if q2519 < 0 { self.ast_restore(sv2520); }
            let a2517 = q2519;
            if a2517 < 0 { self.ast_restore(sv2518); }
            res = a2517;
        }
        if res < 0 {
            let sv2553 = self.ast_checkpoint();
            let mut q2554: i32 = pos;
            let sv2555 = self.ast_checkpoint();
            let mut r2557: i32 = q2554;
            let sv2560 = self.ast_checkpoint();
            let n2559 = self.r_NAhE_clause(s, r2557);
            if n2559 < 0 { self.ast_restore(sv2560); }
            let t2556 = if n2559 >= 0 { n2559 } else { r2557 };
            q2554 = t2556;
            if q2554 >= 0 {
                let mut r2562: i32 = q2554;
                let sv2565 = self.ast_checkpoint();
                let mut n2564: i32 = -1;
                let sv2567 = self.ast_checkpoint();
                let mut q2568: i32 = r2562;
                let sv2569 = self.ast_checkpoint();
                let t2570 = self.r_time(s, q2568);
                q2568 = t2570;
                if q2568 >= 0 {
                    let mut r2572: i32 = q2568;
                    let sv2575 = self.ast_checkpoint();
                    let n2574 = self.r_space(s, r2572);
                    if n2574 < 0 { self.ast_restore(sv2575); }
                    let t2571 = if n2574 >= 0 { n2574 } else { r2572 };
                    q2568 = t2571;
                }
                if q2568 < 0 { self.ast_restore(sv2569); }
                let a2566 = q2568;
                if a2566 < 0 { self.ast_restore(sv2567); }
                n2564 = a2566;
                if n2564 < 0 {
                    let sv2577 = self.ast_checkpoint();
                    let mut q2578: i32 = r2562;
                    let sv2579 = self.ast_checkpoint();
                    let t2580 = self.r_space(s, q2578);
                    q2578 = t2580;
                    if q2578 >= 0 {
                        let mut r2582: i32 = q2578;
                        let sv2585 = self.ast_checkpoint();
                        let n2584 = self.r_time(s, r2582);
                        if n2584 < 0 { self.ast_restore(sv2585); }
                        let t2581 = if n2584 >= 0 { n2584 } else { r2582 };
                        q2578 = t2581;
                    }
                    if q2578 < 0 { self.ast_restore(sv2579); }
                    let a2576 = q2578;
                    if a2576 < 0 { self.ast_restore(sv2577); }
                    n2564 = a2576;
                }
                if n2564 < 0 { self.ast_restore(sv2565); }
                let t2561 = if n2564 >= 0 { n2564 } else { r2562 };
                q2554 = t2561;
            }
            if q2554 >= 0 {
                let t2586 = self.r_CAhA_clause(s, q2554);
                q2554 = t2586;
            }
            if q2554 < 0 { self.ast_restore(sv2555); }
            let a2552 = q2554;
            if a2552 < 0 { self.ast_restore(sv2553); }
            res = a2552;
        }
        if res < 0 {
            let sv2588 = self.ast_checkpoint();
            let a2587 = self.r_KI_clause(s, pos);
            if a2587 < 0 { self.ast_restore(sv2588); }
            res = a2587;
        }
        if res < 0 {
            let sv2590 = self.ast_checkpoint();
            let a2589 = self.r_CUhE_clause(s, pos);
            if a2589 < 0 { self.ast_restore(sv2590); }
            res = a2589;
        }
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_time(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_guard {
            let sid = self.classify_selmao(s, pos).0;
            if !mask128_has(0x0000000000000000u64, 0x0034000200900000u64, sid) { return -1; }
        }
        self.r_time_fslow(s, pos)
    }
    #[inline(never)]
    fn r_time_fslow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 287);
        let memo_key = self.memo_key(pos, 287);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let ast_mark = self.ast_checkpoint();
        if self.ast_mode { self.ast_push_enter(181, pos); }
        let mut res: i32 = -1;
        let sv2592 = self.ast_checkpoint();
        let mut q2593: i32 = pos;
        let sv2594 = self.ast_checkpoint();
        let t2595 = self.r_ZI_clause(s, q2593);
        q2593 = t2595;
        if q2593 >= 0 {
            let mut r2597: i32 = q2593;
            let sa2601 = self.ast_checkpoint();
            let mut k2598: i32 = 0;
            loop {
                let sv2600 = self.ast_checkpoint();
                let n2599 = self.r_time_offset(s, r2597);
                if n2599 < 0 || n2599 == r2597 { self.ast_restore(sv2600); break; }
                r2597 = n2599; k2598 += 1;
            }
            let t2596 = r2597;
            q2593 = t2596;
        }
        if q2593 >= 0 {
            let mut r2603: i32 = q2593;
            let sv2606 = self.ast_checkpoint();
            let mut q2607: i32 = r2603;
            let sv2608 = self.ast_checkpoint();
            let t2609 = self.r_ZEhA_clause(s, q2607);
            q2607 = t2609;
            if q2607 >= 0 {
                let mut r2611: i32 = q2607;
                let sv2614 = self.ast_checkpoint();
                let mut q2615: i32 = r2611;
                let sv2616 = self.ast_checkpoint();
                let t2617 = self.r_PU_clause(s, q2615);
                q2615 = t2617;
                if q2615 >= 0 {
                    let mut r2619: i32 = q2615;
                    let sv2622 = self.ast_checkpoint();
                    let n2621 = self.r_NAI_clause(s, r2619);
                    if n2621 < 0 { self.ast_restore(sv2622); }
                    let t2618 = if n2621 >= 0 { n2621 } else { r2619 };
                    q2615 = t2618;
                }
                if q2615 < 0 { self.ast_restore(sv2616); }
                let n2613 = q2615;
                if n2613 < 0 { self.ast_restore(sv2614); }
                let t2610 = if n2613 >= 0 { n2613 } else { r2611 };
                q2607 = t2610;
            }
            if q2607 < 0 { self.ast_restore(sv2608); }
            let n2605 = q2607;
            if n2605 < 0 { self.ast_restore(sv2606); }
            let t2602 = if n2605 >= 0 { n2605 } else { r2603 };
            q2593 = t2602;
        }
        if q2593 >= 0 {
            let mut r2624: i32 = q2593;
            let sa2628 = self.ast_checkpoint();
            let mut k2625: i32 = 0;
            loop {
                let sv2627 = self.ast_checkpoint();
                let n2626 = self.r_interval_property(s, r2624);
                if n2626 < 0 || n2626 == r2624 { self.ast_restore(sv2627); break; }
                r2624 = n2626; k2625 += 1;
            }
            let t2623 = r2624;
            q2593 = t2623;
        }
        if q2593 < 0 { self.ast_restore(sv2594); }
        let a2591 = q2593;
        if a2591 < 0 { self.ast_restore(sv2592); }
        res = a2591;
        if res < 0 {
            let sv2630 = self.ast_checkpoint();
            let mut q2631: i32 = pos;
            let sv2632 = self.ast_checkpoint();
            let mut r2634: i32 = q2631;
            let sv2637 = self.ast_checkpoint();
            let n2636 = self.r_ZI_clause(s, r2634);
            if n2636 < 0 { self.ast_restore(sv2637); }
            let t2633 = if n2636 >= 0 { n2636 } else { r2634 };
            q2631 = t2633;
            if q2631 >= 0 {
                let mut r2639: i32 = q2631;
                let sa2643 = self.ast_checkpoint();
                let mut k2640: i32 = 0;
                loop {
                    let sv2642 = self.ast_checkpoint();
                    let n2641 = self.r_time_offset(s, r2639);
                    if n2641 < 0 || n2641 == r2639 { self.ast_restore(sv2642); break; }
                    r2639 = n2641; k2640 += 1;
                }
                if k2640 < 1 { self.ast_restore(sa2643); }
                let t2638 = if k2640 >= 1 { r2639 } else { -1 };
                q2631 = t2638;
            }
            if q2631 >= 0 {
                let mut r2645: i32 = q2631;
                let sv2648 = self.ast_checkpoint();
                let mut q2649: i32 = r2645;
                let sv2650 = self.ast_checkpoint();
                let t2651 = self.r_ZEhA_clause(s, q2649);
                q2649 = t2651;
                if q2649 >= 0 {
                    let mut r2653: i32 = q2649;
                    let sv2656 = self.ast_checkpoint();
                    let mut q2657: i32 = r2653;
                    let sv2658 = self.ast_checkpoint();
                    let t2659 = self.r_PU_clause(s, q2657);
                    q2657 = t2659;
                    if q2657 >= 0 {
                        let mut r2661: i32 = q2657;
                        let sv2664 = self.ast_checkpoint();
                        let n2663 = self.r_NAI_clause(s, r2661);
                        if n2663 < 0 { self.ast_restore(sv2664); }
                        let t2660 = if n2663 >= 0 { n2663 } else { r2661 };
                        q2657 = t2660;
                    }
                    if q2657 < 0 { self.ast_restore(sv2658); }
                    let n2655 = q2657;
                    if n2655 < 0 { self.ast_restore(sv2656); }
                    let t2652 = if n2655 >= 0 { n2655 } else { r2653 };
                    q2649 = t2652;
                }
                if q2649 < 0 { self.ast_restore(sv2650); }
                let n2647 = q2649;
                if n2647 < 0 { self.ast_restore(sv2648); }
                let t2644 = if n2647 >= 0 { n2647 } else { r2645 };
                q2631 = t2644;
            }
            if q2631 >= 0 {
                let mut r2666: i32 = q2631;
                let sa2670 = self.ast_checkpoint();
                let mut k2667: i32 = 0;
                loop {
                    let sv2669 = self.ast_checkpoint();
                    let n2668 = self.r_interval_property(s, r2666);
                    if n2668 < 0 || n2668 == r2666 { self.ast_restore(sv2669); break; }
                    r2666 = n2668; k2667 += 1;
                }
                let t2665 = r2666;
                q2631 = t2665;
            }
            if q2631 < 0 { self.ast_restore(sv2632); }
            let a2629 = q2631;
            if a2629 < 0 { self.ast_restore(sv2630); }
            res = a2629;
        }
        if res < 0 {
            let sv2672 = self.ast_checkpoint();
            let mut q2673: i32 = pos;
            let sv2674 = self.ast_checkpoint();
            let mut r2676: i32 = q2673;
            let sv2679 = self.ast_checkpoint();
            let n2678 = self.r_ZI_clause(s, r2676);
            if n2678 < 0 { self.ast_restore(sv2679); }
            let t2675 = if n2678 >= 0 { n2678 } else { r2676 };
            q2673 = t2675;
            if q2673 >= 0 {
                let mut r2681: i32 = q2673;
                let sa2685 = self.ast_checkpoint();
                let mut k2682: i32 = 0;
                loop {
                    let sv2684 = self.ast_checkpoint();
                    let n2683 = self.r_time_offset(s, r2681);
                    if n2683 < 0 || n2683 == r2681 { self.ast_restore(sv2684); break; }
                    r2681 = n2683; k2682 += 1;
                }
                let t2680 = r2681;
                q2673 = t2680;
            }
            if q2673 >= 0 {
                let t2686 = self.r_ZEhA_clause(s, q2673);
                q2673 = t2686;
            }
            if q2673 >= 0 {
                let mut r2688: i32 = q2673;
                let sv2691 = self.ast_checkpoint();
                let mut q2692: i32 = r2688;
                let sv2693 = self.ast_checkpoint();
                let t2694 = self.r_PU_clause(s, q2692);
                q2692 = t2694;
                if q2692 >= 0 {
                    let mut r2696: i32 = q2692;
                    let sv2699 = self.ast_checkpoint();
                    let n2698 = self.r_NAI_clause(s, r2696);
                    if n2698 < 0 { self.ast_restore(sv2699); }
                    let t2695 = if n2698 >= 0 { n2698 } else { r2696 };
                    q2692 = t2695;
                }
                if q2692 < 0 { self.ast_restore(sv2693); }
                let n2690 = q2692;
                if n2690 < 0 { self.ast_restore(sv2691); }
                let t2687 = if n2690 >= 0 { n2690 } else { r2688 };
                q2673 = t2687;
            }
            if q2673 >= 0 {
                let mut r2701: i32 = q2673;
                let sa2705 = self.ast_checkpoint();
                let mut k2702: i32 = 0;
                loop {
                    let sv2704 = self.ast_checkpoint();
                    let n2703 = self.r_interval_property(s, r2701);
                    if n2703 < 0 || n2703 == r2701 { self.ast_restore(sv2704); break; }
                    r2701 = n2703; k2702 += 1;
                }
                let t2700 = r2701;
                q2673 = t2700;
            }
            if q2673 < 0 { self.ast_restore(sv2674); }
            let a2671 = q2673;
            if a2671 < 0 { self.ast_restore(sv2672); }
            res = a2671;
        }
        if res < 0 {
            let sv2707 = self.ast_checkpoint();
            let mut q2708: i32 = pos;
            let sv2709 = self.ast_checkpoint();
            let mut r2711: i32 = q2708;
            let sv2714 = self.ast_checkpoint();
            let n2713 = self.r_ZI_clause(s, r2711);
            if n2713 < 0 { self.ast_restore(sv2714); }
            let t2710 = if n2713 >= 0 { n2713 } else { r2711 };
            q2708 = t2710;
            if q2708 >= 0 {
                let mut r2716: i32 = q2708;
                let sa2720 = self.ast_checkpoint();
                let mut k2717: i32 = 0;
                loop {
                    let sv2719 = self.ast_checkpoint();
                    let n2718 = self.r_time_offset(s, r2716);
                    if n2718 < 0 || n2718 == r2716 { self.ast_restore(sv2719); break; }
                    r2716 = n2718; k2717 += 1;
                }
                let t2715 = r2716;
                q2708 = t2715;
            }
            if q2708 >= 0 {
                let mut r2722: i32 = q2708;
                let sv2725 = self.ast_checkpoint();
                let mut q2726: i32 = r2722;
                let sv2727 = self.ast_checkpoint();
                let t2728 = self.r_ZEhA_clause(s, q2726);
                q2726 = t2728;
                if q2726 >= 0 {
                    let mut r2730: i32 = q2726;
                    let sv2733 = self.ast_checkpoint();
                    let mut q2734: i32 = r2730;
                    let sv2735 = self.ast_checkpoint();
                    let t2736 = self.r_PU_clause(s, q2734);
                    q2734 = t2736;
                    if q2734 >= 0 {
                        let mut r2738: i32 = q2734;
                        let sv2741 = self.ast_checkpoint();
                        let n2740 = self.r_NAI_clause(s, r2738);
                        if n2740 < 0 { self.ast_restore(sv2741); }
                        let t2737 = if n2740 >= 0 { n2740 } else { r2738 };
                        q2734 = t2737;
                    }
                    if q2734 < 0 { self.ast_restore(sv2735); }
                    let n2732 = q2734;
                    if n2732 < 0 { self.ast_restore(sv2733); }
                    let t2729 = if n2732 >= 0 { n2732 } else { r2730 };
                    q2726 = t2729;
                }
                if q2726 < 0 { self.ast_restore(sv2727); }
                let n2724 = q2726;
                if n2724 < 0 { self.ast_restore(sv2725); }
                let t2721 = if n2724 >= 0 { n2724 } else { r2722 };
                q2708 = t2721;
            }
            if q2708 >= 0 {
                let mut r2743: i32 = q2708;
                let sa2747 = self.ast_checkpoint();
                let mut k2744: i32 = 0;
                loop {
                    let sv2746 = self.ast_checkpoint();
                    let n2745 = self.r_interval_property(s, r2743);
                    if n2745 < 0 || n2745 == r2743 { self.ast_restore(sv2746); break; }
                    r2743 = n2745; k2744 += 1;
                }
                if k2744 < 1 { self.ast_restore(sa2747); }
                let t2742 = if k2744 >= 1 { r2743 } else { -1 };
                q2708 = t2742;
            }
            if q2708 < 0 { self.ast_restore(sv2709); }
            let a2706 = q2708;
            if a2706 < 0 { self.ast_restore(sv2707); }
            res = a2706;
        }
        if self.ast_mode {
            if res >= 0 { self.ast_push_exit(181, res); } else { self.ast_restore(ast_mark); }
        }
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_time_offset(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_guard {
            if self.classify_selmao(s, pos).0 != 87 { return -1; }
        }
        self.r_time_offset_fslow(s, pos)
    }
    #[inline(never)]
    fn r_time_offset_fslow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 288);
        let memo_key = self.memo_key(pos, 288);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q2748: i32 = pos;
        let sv2749 = self.ast_checkpoint();
        let t2750 = self.r_PU_clause(s, q2748);
        q2748 = t2750;
        if q2748 >= 0 {
            let mut r2752: i32 = q2748;
            let sv2755 = self.ast_checkpoint();
            let n2754 = self.r_NAI_clause(s, r2752);
            if n2754 < 0 { self.ast_restore(sv2755); }
            let t2751 = if n2754 >= 0 { n2754 } else { r2752 };
            q2748 = t2751;
        }
        if q2748 >= 0 {
            let mut r2757: i32 = q2748;
            let sv2760 = self.ast_checkpoint();
            let n2759 = self.r_ZI_clause(s, r2757);
            if n2759 < 0 { self.ast_restore(sv2760); }
            let t2756 = if n2759 >= 0 { n2759 } else { r2757 };
            q2748 = t2756;
        }
        if q2748 < 0 { self.ast_restore(sv2749); }
        let res = q2748;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_space(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_guard {
            let sid = self.classify_selmao(s, pos).0;
            if !mask128_has(0x000000000A000000u64, 0x0000520000000100u64, sid) { return -1; }
        }
        self.r_space_fslow(s, pos)
    }
    #[inline(never)]
    fn r_space_fslow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 239);
        let memo_key = self.memo_key(pos, 239);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let ast_mark = self.ast_checkpoint();
        if self.ast_mode { self.ast_push_enter(164, pos); }
        let mut res: i32 = -1;
        let sv2762 = self.ast_checkpoint();
        let mut q2763: i32 = pos;
        let sv2764 = self.ast_checkpoint();
        let t2765 = self.r_VA_clause(s, q2763);
        q2763 = t2765;
        if q2763 >= 0 {
            let mut r2767: i32 = q2763;
            let sa2771 = self.ast_checkpoint();
            let mut k2768: i32 = 0;
            loop {
                let sv2770 = self.ast_checkpoint();
                let n2769 = self.r_space_offset(s, r2767);
                if n2769 < 0 || n2769 == r2767 { self.ast_restore(sv2770); break; }
                r2767 = n2769; k2768 += 1;
            }
            let t2766 = r2767;
            q2763 = t2766;
        }
        if q2763 >= 0 {
            let mut r2773: i32 = q2763;
            let sv2776 = self.ast_checkpoint();
            let n2775 = self.r_space_interval(s, r2773);
            if n2775 < 0 { self.ast_restore(sv2776); }
            let t2772 = if n2775 >= 0 { n2775 } else { r2773 };
            q2763 = t2772;
        }
        if q2763 >= 0 {
            let mut r2778: i32 = q2763;
            let sv2781 = self.ast_checkpoint();
            let mut q2782: i32 = r2778;
            let sv2783 = self.ast_checkpoint();
            let t2784 = self.r_MOhI_clause(s, q2782);
            q2782 = t2784;
            if q2782 >= 0 {
                let t2785 = self.r_space_offset(s, q2782);
                q2782 = t2785;
            }
            if q2782 < 0 { self.ast_restore(sv2783); }
            let n2780 = q2782;
            if n2780 < 0 { self.ast_restore(sv2781); }
            let t2777 = if n2780 >= 0 { n2780 } else { r2778 };
            q2763 = t2777;
        }
        if q2763 < 0 { self.ast_restore(sv2764); }
        let a2761 = q2763;
        if a2761 < 0 { self.ast_restore(sv2762); }
        res = a2761;
        if res < 0 {
            let sv2787 = self.ast_checkpoint();
            let mut q2788: i32 = pos;
            let sv2789 = self.ast_checkpoint();
            let mut r2791: i32 = q2788;
            let sv2794 = self.ast_checkpoint();
            let n2793 = self.r_VA_clause(s, r2791);
            if n2793 < 0 { self.ast_restore(sv2794); }
            let t2790 = if n2793 >= 0 { n2793 } else { r2791 };
            q2788 = t2790;
            if q2788 >= 0 {
                let mut r2796: i32 = q2788;
                let sa2800 = self.ast_checkpoint();
                let mut k2797: i32 = 0;
                loop {
                    let sv2799 = self.ast_checkpoint();
                    let n2798 = self.r_space_offset(s, r2796);
                    if n2798 < 0 || n2798 == r2796 { self.ast_restore(sv2799); break; }
                    r2796 = n2798; k2797 += 1;
                }
                if k2797 < 1 { self.ast_restore(sa2800); }
                let t2795 = if k2797 >= 1 { r2796 } else { -1 };
                q2788 = t2795;
            }
            if q2788 >= 0 {
                let mut r2802: i32 = q2788;
                let sv2805 = self.ast_checkpoint();
                let n2804 = self.r_space_interval(s, r2802);
                if n2804 < 0 { self.ast_restore(sv2805); }
                let t2801 = if n2804 >= 0 { n2804 } else { r2802 };
                q2788 = t2801;
            }
            if q2788 >= 0 {
                let mut r2807: i32 = q2788;
                let sv2810 = self.ast_checkpoint();
                let mut q2811: i32 = r2807;
                let sv2812 = self.ast_checkpoint();
                let t2813 = self.r_MOhI_clause(s, q2811);
                q2811 = t2813;
                if q2811 >= 0 {
                    let t2814 = self.r_space_offset(s, q2811);
                    q2811 = t2814;
                }
                if q2811 < 0 { self.ast_restore(sv2812); }
                let n2809 = q2811;
                if n2809 < 0 { self.ast_restore(sv2810); }
                let t2806 = if n2809 >= 0 { n2809 } else { r2807 };
                q2788 = t2806;
            }
            if q2788 < 0 { self.ast_restore(sv2789); }
            let a2786 = q2788;
            if a2786 < 0 { self.ast_restore(sv2787); }
            res = a2786;
        }
        if res < 0 {
            let sv2816 = self.ast_checkpoint();
            let mut q2817: i32 = pos;
            let sv2818 = self.ast_checkpoint();
            let mut r2820: i32 = q2817;
            let sv2823 = self.ast_checkpoint();
            let n2822 = self.r_VA_clause(s, r2820);
            if n2822 < 0 { self.ast_restore(sv2823); }
            let t2819 = if n2822 >= 0 { n2822 } else { r2820 };
            q2817 = t2819;
            if q2817 >= 0 {
                let mut r2825: i32 = q2817;
                let sa2829 = self.ast_checkpoint();
                let mut k2826: i32 = 0;
                loop {
                    let sv2828 = self.ast_checkpoint();
                    let n2827 = self.r_space_offset(s, r2825);
                    if n2827 < 0 || n2827 == r2825 { self.ast_restore(sv2828); break; }
                    r2825 = n2827; k2826 += 1;
                }
                let t2824 = r2825;
                q2817 = t2824;
            }
            if q2817 >= 0 {
                let t2830 = self.r_space_interval(s, q2817);
                q2817 = t2830;
            }
            if q2817 >= 0 {
                let mut r2832: i32 = q2817;
                let sv2835 = self.ast_checkpoint();
                let mut q2836: i32 = r2832;
                let sv2837 = self.ast_checkpoint();
                let t2838 = self.r_MOhI_clause(s, q2836);
                q2836 = t2838;
                if q2836 >= 0 {
                    let t2839 = self.r_space_offset(s, q2836);
                    q2836 = t2839;
                }
                if q2836 < 0 { self.ast_restore(sv2837); }
                let n2834 = q2836;
                if n2834 < 0 { self.ast_restore(sv2835); }
                let t2831 = if n2834 >= 0 { n2834 } else { r2832 };
                q2817 = t2831;
            }
            if q2817 < 0 { self.ast_restore(sv2818); }
            let a2815 = q2817;
            if a2815 < 0 { self.ast_restore(sv2816); }
            res = a2815;
        }
        if res < 0 {
            let sv2841 = self.ast_checkpoint();
            let mut q2842: i32 = pos;
            let sv2843 = self.ast_checkpoint();
            let mut r2845: i32 = q2842;
            let sv2848 = self.ast_checkpoint();
            let n2847 = self.r_VA_clause(s, r2845);
            if n2847 < 0 { self.ast_restore(sv2848); }
            let t2844 = if n2847 >= 0 { n2847 } else { r2845 };
            q2842 = t2844;
            if q2842 >= 0 {
                let mut r2850: i32 = q2842;
                let sa2854 = self.ast_checkpoint();
                let mut k2851: i32 = 0;
                loop {
                    let sv2853 = self.ast_checkpoint();
                    let n2852 = self.r_space_offset(s, r2850);
                    if n2852 < 0 || n2852 == r2850 { self.ast_restore(sv2853); break; }
                    r2850 = n2852; k2851 += 1;
                }
                let t2849 = r2850;
                q2842 = t2849;
            }
            if q2842 >= 0 {
                let mut r2856: i32 = q2842;
                let sv2859 = self.ast_checkpoint();
                let n2858 = self.r_space_interval(s, r2856);
                if n2858 < 0 { self.ast_restore(sv2859); }
                let t2855 = if n2858 >= 0 { n2858 } else { r2856 };
                q2842 = t2855;
            }
            if q2842 >= 0 {
                let t2860 = self.r_MOhI_clause(s, q2842);
                q2842 = t2860;
            }
            if q2842 >= 0 {
                let t2861 = self.r_space_offset(s, q2842);
                q2842 = t2861;
            }
            if q2842 < 0 { self.ast_restore(sv2843); }
            let a2840 = q2842;
            if a2840 < 0 { self.ast_restore(sv2841); }
            res = a2840;
        }
        if self.ast_mode {
            if res >= 0 { self.ast_push_exit(164, res); } else { self.ast_restore(ast_mark); }
        }
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_space_offset(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_guard {
            if self.classify_selmao(s, pos).0 != 25 { return -1; }
        }
        self.r_space_offset_fslow(s, pos)
    }
    #[inline(never)]
    fn r_space_offset_fslow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 242);
        let memo_key = self.memo_key(pos, 242);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q2862: i32 = pos;
        let sv2863 = self.ast_checkpoint();
        let t2864 = self.r_FAhA_clause(s, q2862);
        q2862 = t2864;
        if q2862 >= 0 {
            let mut r2866: i32 = q2862;
            let sv2869 = self.ast_checkpoint();
            let n2868 = self.r_NAI_clause(s, r2866);
            if n2868 < 0 { self.ast_restore(sv2869); }
            let t2865 = if n2868 >= 0 { n2868 } else { r2866 };
            q2862 = t2865;
        }
        if q2862 >= 0 {
            let mut r2871: i32 = q2862;
            let sv2874 = self.ast_checkpoint();
            let n2873 = self.r_VA_clause(s, r2871);
            if n2873 < 0 { self.ast_restore(sv2874); }
            let t2870 = if n2873 >= 0 { n2873 } else { r2871 };
            q2862 = t2870;
        }
        if q2862 < 0 { self.ast_restore(sv2863); }
        let res = q2862;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_space_interval(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_guard {
            let sid = self.classify_selmao(s, pos).0;
            if !mask128_has(0x0000000008000000u64, 0x0000500000000000u64, sid) { return -1; }
        }
        self.r_space_interval_fslow(s, pos)
    }
    #[inline(never)]
    fn r_space_interval_fslow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 241);
        let memo_key = self.memo_key(pos, 241);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut res: i32 = -1;
        let sv2876 = self.ast_checkpoint();
        let mut q2877: i32 = pos;
        let sv2878 = self.ast_checkpoint();
        let mut t2879: i32 = -1;
        let sv2881 = self.ast_checkpoint();
        let mut q2882: i32 = q2877;
        let sv2883 = self.ast_checkpoint();
        let t2884 = self.r_VEhA_clause(s, q2882);
        q2882 = t2884;
        if q2882 >= 0 {
            let mut r2886: i32 = q2882;
            let sv2889 = self.ast_checkpoint();
            let n2888 = self.r_VIhA_clause(s, r2886);
            if n2888 < 0 { self.ast_restore(sv2889); }
            let t2885 = if n2888 >= 0 { n2888 } else { r2886 };
            q2882 = t2885;
        }
        if q2882 < 0 { self.ast_restore(sv2883); }
        let a2880 = q2882;
        if a2880 < 0 { self.ast_restore(sv2881); }
        t2879 = a2880;
        if t2879 < 0 {
            let sv2891 = self.ast_checkpoint();
            let a2890 = self.r_VIhA_clause(s, q2877);
            if a2890 < 0 { self.ast_restore(sv2891); }
            t2879 = a2890;
        }
        q2877 = t2879;
        if q2877 >= 0 {
            let mut r2893: i32 = q2877;
            let sv2896 = self.ast_checkpoint();
            let mut q2897: i32 = r2893;
            let sv2898 = self.ast_checkpoint();
            let t2899 = self.r_FAhA_clause(s, q2897);
            q2897 = t2899;
            if q2897 >= 0 {
                let mut r2901: i32 = q2897;
                let sv2904 = self.ast_checkpoint();
                let n2903 = self.r_NAI_clause(s, r2901);
                if n2903 < 0 { self.ast_restore(sv2904); }
                let t2900 = if n2903 >= 0 { n2903 } else { r2901 };
                q2897 = t2900;
            }
            if q2897 < 0 { self.ast_restore(sv2898); }
            let n2895 = q2897;
            if n2895 < 0 { self.ast_restore(sv2896); }
            let t2892 = if n2895 >= 0 { n2895 } else { r2893 };
            q2877 = t2892;
        }
        if q2877 >= 0 {
            let mut r2906: i32 = q2877;
            let sv2909 = self.ast_checkpoint();
            let n2908 = self.r_space_int_props(s, r2906);
            if n2908 < 0 { self.ast_restore(sv2909); }
            let t2905 = if n2908 >= 0 { n2908 } else { r2906 };
            q2877 = t2905;
        }
        if q2877 < 0 { self.ast_restore(sv2878); }
        let a2875 = q2877;
        if a2875 < 0 { self.ast_restore(sv2876); }
        res = a2875;
        if res < 0 {
            let sv2911 = self.ast_checkpoint();
            let a2910 = self.r_space_int_props(s, pos);
            if a2910 < 0 { self.ast_restore(sv2911); }
            res = a2910;
        }
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_space_int_props(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_guard {
            if self.classify_selmao(s, pos).0 != 27 { return -1; }
        }
        self.r_space_int_props_fslow(s, pos)
    }
    #[inline(never)]
    fn r_space_int_props_fslow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 240);
        let memo_key = self.memo_key(pos, 240);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut r2912: i32 = pos;
        let sa2916 = self.ast_checkpoint();
        let mut k2913: i32 = 0;
        loop {
            let sv2915 = self.ast_checkpoint();
            let mut q2917: i32 = r2912;
            let sv2918 = self.ast_checkpoint();
            let t2919 = self.r_FEhE_clause(s, q2917);
            q2917 = t2919;
            if q2917 >= 0 {
                let t2920 = self.r_interval_property(s, q2917);
                q2917 = t2920;
            }
            if q2917 < 0 { self.ast_restore(sv2918); }
            let n2914 = q2917;
            if n2914 < 0 || n2914 == r2912 { self.ast_restore(sv2915); break; }
            r2912 = n2914; k2913 += 1;
        }
        if k2913 < 1 { self.ast_restore(sa2916); }
        let res = if k2913 >= 1 { r2912 } else { -1 };
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_interval_property(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_guard {
            let sid = self.classify_selmao(s, pos).0;
            if !mask128_has(0x0000000000000000u64, 0x0004000200100000u64, sid) { return -1; }
        }
        self.r_interval_property_fslow(s, pos)
    }
    #[inline(never)]
    fn r_interval_property_fslow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 183);
        let memo_key = self.memo_key(pos, 183);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut res: i32 = -1;
        let sv2922 = self.ast_checkpoint();
        let mut q2923: i32 = pos;
        let sv2924 = self.ast_checkpoint();
        let t2925 = self.r_number(s, q2923);
        q2923 = t2925;
        if q2923 >= 0 {
            let t2926 = self.r_ROI_clause(s, q2923);
            q2923 = t2926;
        }
        if q2923 >= 0 {
            let mut r2928: i32 = q2923;
            let sv2931 = self.ast_checkpoint();
            let n2930 = self.r_NAI_clause(s, r2928);
            if n2930 < 0 { self.ast_restore(sv2931); }
            let t2927 = if n2930 >= 0 { n2930 } else { r2928 };
            q2923 = t2927;
        }
        if q2923 < 0 { self.ast_restore(sv2924); }
        let a2921 = q2923;
        if a2921 < 0 { self.ast_restore(sv2922); }
        res = a2921;
        if res < 0 {
            let sv2933 = self.ast_checkpoint();
            let mut q2934: i32 = pos;
            let sv2935 = self.ast_checkpoint();
            let t2936 = self.r_TAhE_clause(s, q2934);
            q2934 = t2936;
            if q2934 >= 0 {
                let mut r2938: i32 = q2934;
                let sv2941 = self.ast_checkpoint();
                let n2940 = self.r_NAI_clause(s, r2938);
                if n2940 < 0 { self.ast_restore(sv2941); }
                let t2937 = if n2940 >= 0 { n2940 } else { r2938 };
                q2934 = t2937;
            }
            if q2934 < 0 { self.ast_restore(sv2935); }
            let a2932 = q2934;
            if a2932 < 0 { self.ast_restore(sv2933); }
            res = a2932;
        }
        if res < 0 {
            let sv2943 = self.ast_checkpoint();
            let mut q2944: i32 = pos;
            let sv2945 = self.ast_checkpoint();
            let t2946 = self.r_ZAhO_clause(s, q2944);
            q2944 = t2946;
            if q2944 >= 0 {
                let mut r2948: i32 = q2944;
                let sv2951 = self.ast_checkpoint();
                let n2950 = self.r_NAI_clause(s, r2948);
                if n2950 < 0 { self.ast_restore(sv2951); }
                let t2947 = if n2950 >= 0 { n2950 } else { r2948 };
                q2944 = t2947;
            }
            if q2944 < 0 { self.ast_restore(sv2945); }
            let a2942 = q2944;
            if a2942 < 0 { self.ast_restore(sv2943); }
            res = a2942;
        }
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_free(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_guard {
            let sid = self.classify_selmao(s, pos).0;
            if !mask128_has(0x0100000000441000u64, 0x0002001490100000u64, sid) { return -1; }
        }
        if !self.enter_recursive_rule() { return -1; }
        let res = self.r_free_impl(s, pos);
        self.recursion_depth -= 1;
        res
    }
    fn r_free_impl(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 163);
        let memo_key = self.memo_key(pos, 163);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let ast_mark = self.ast_checkpoint();
        if self.ast_mode { self.ast_push_enter(131, pos); }
        let mut res: i32 = -1;
        let sv2953 = self.ast_checkpoint();
        let mut q2954: i32 = pos;
        let sv2955 = self.ast_checkpoint();
        let t2956 = self.r_SEI_clause(s, q2954);
        q2954 = t2956;
        if q2954 >= 0 {
            let mut r2958: i32 = q2954;
            let sa2962 = self.ast_checkpoint();
            let mut k2959: i32 = 0;
            loop {
                let sv2961 = self.ast_checkpoint();
                let n2960 = self.r_free(s, r2958);
                if n2960 < 0 || n2960 == r2958 { self.ast_restore(sv2961); break; }
                r2958 = n2960; k2959 += 1;
            }
            let t2957 = r2958;
            q2954 = t2957;
        }
        if q2954 >= 0 {
            let mut r2964: i32 = q2954;
            let sv2967 = self.ast_checkpoint();
            let mut q2968: i32 = r2964;
            let sv2969 = self.ast_checkpoint();
            let t2970 = self.r_terms(s, q2968);
            q2968 = t2970;
            if q2968 >= 0 {
                let mut r2972: i32 = q2968;
                let sv2975 = self.ast_checkpoint();
                let n2974 = self.r_CU_elidable(s, r2972);
                if n2974 < 0 { self.ast_restore(sv2975); }
                let t2971 = if n2974 >= 0 { n2974 } else { r2972 };
                q2968 = t2971;
            }
            if q2968 >= 0 {
                let mut r2977: i32 = q2968;
                let sa2981 = self.ast_checkpoint();
                let mut k2978: i32 = 0;
                loop {
                    let sv2980 = self.ast_checkpoint();
                    let n2979 = self.r_free(s, r2977);
                    if n2979 < 0 || n2979 == r2977 { self.ast_restore(sv2980); break; }
                    r2977 = n2979; k2978 += 1;
                }
                let t2976 = r2977;
                q2968 = t2976;
            }
            if q2968 < 0 { self.ast_restore(sv2969); }
            let n2966 = q2968;
            if n2966 < 0 { self.ast_restore(sv2967); }
            let t2963 = if n2966 >= 0 { n2966 } else { r2964 };
            q2954 = t2963;
        }
        if q2954 >= 0 {
            let t2982 = self.r_selbri(s, q2954);
            q2954 = t2982;
        }
        if q2954 >= 0 {
            let mut r2984: i32 = q2954;
            let sv2987 = self.ast_checkpoint();
            let n2986 = self.r_SEhU_elidable(s, r2984);
            if n2986 < 0 { self.ast_restore(sv2987); }
            let t2983 = if n2986 >= 0 { n2986 } else { r2984 };
            q2954 = t2983;
        }
        if q2954 < 0 { self.ast_restore(sv2955); }
        let a2952 = q2954;
        if a2952 < 0 { self.ast_restore(sv2953); }
        res = a2952;
        if res < 0 {
            let sv2989 = self.ast_checkpoint();
            let mut q2990: i32 = pos;
            let sv2991 = self.ast_checkpoint();
            let t2992 = self.r_SOI_clause(s, q2990);
            q2990 = t2992;
            if q2990 >= 0 {
                let mut r2994: i32 = q2990;
                let sa2998 = self.ast_checkpoint();
                let mut k2995: i32 = 0;
                loop {
                    let sv2997 = self.ast_checkpoint();
                    let n2996 = self.r_free(s, r2994);
                    if n2996 < 0 || n2996 == r2994 { self.ast_restore(sv2997); break; }
                    r2994 = n2996; k2995 += 1;
                }
                let t2993 = r2994;
                q2990 = t2993;
            }
            if q2990 >= 0 {
                let t2999 = self.r_sumti(s, q2990);
                q2990 = t2999;
            }
            if q2990 >= 0 {
                let mut r3001: i32 = q2990;
                let sv3004 = self.ast_checkpoint();
                let n3003 = self.r_sumti(s, r3001);
                if n3003 < 0 { self.ast_restore(sv3004); }
                let t3000 = if n3003 >= 0 { n3003 } else { r3001 };
                q2990 = t3000;
            }
            if q2990 >= 0 {
                let mut r3006: i32 = q2990;
                let sv3009 = self.ast_checkpoint();
                let n3008 = self.r_SEhU_elidable(s, r3006);
                if n3008 < 0 { self.ast_restore(sv3009); }
                let t3005 = if n3008 >= 0 { n3008 } else { r3006 };
                q2990 = t3005;
            }
            if q2990 < 0 { self.ast_restore(sv2991); }
            let a2988 = q2990;
            if a2988 < 0 { self.ast_restore(sv2989); }
            res = a2988;
        }
        if res < 0 {
            let sv3011 = self.ast_checkpoint();
            let mut q3012: i32 = pos;
            let sv3013 = self.ast_checkpoint();
            let t3014 = self.r_vocative(s, q3012);
            q3012 = t3014;
            if q3012 >= 0 {
                let mut r3016: i32 = q3012;
                let sv3019 = self.ast_checkpoint();
                let n3018 = self.r_relative_clauses(s, r3016);
                if n3018 < 0 { self.ast_restore(sv3019); }
                let t3015 = if n3018 >= 0 { n3018 } else { r3016 };
                q3012 = t3015;
            }
            if q3012 >= 0 {
                let t3020 = self.r_selbri(s, q3012);
                q3012 = t3020;
            }
            if q3012 >= 0 {
                let mut r3022: i32 = q3012;
                let sv3025 = self.ast_checkpoint();
                let n3024 = self.r_relative_clauses(s, r3022);
                if n3024 < 0 { self.ast_restore(sv3025); }
                let t3021 = if n3024 >= 0 { n3024 } else { r3022 };
                q3012 = t3021;
            }
            if q3012 >= 0 {
                let mut r3027: i32 = q3012;
                let sv3030 = self.ast_checkpoint();
                let n3029 = self.r_DOhU_elidable(s, r3027);
                if n3029 < 0 { self.ast_restore(sv3030); }
                let t3026 = if n3029 >= 0 { n3029 } else { r3027 };
                q3012 = t3026;
            }
            if q3012 < 0 { self.ast_restore(sv3013); }
            let a3010 = q3012;
            if a3010 < 0 { self.ast_restore(sv3011); }
            res = a3010;
        }
        if res < 0 {
            let sv3032 = self.ast_checkpoint();
            let mut q3033: i32 = pos;
            let sv3034 = self.ast_checkpoint();
            let t3035 = self.r_vocative(s, q3033);
            q3033 = t3035;
            if q3033 >= 0 {
                let mut r3037: i32 = q3033;
                let sv3040 = self.ast_checkpoint();
                let n3039 = self.r_relative_clauses(s, r3037);
                if n3039 < 0 { self.ast_restore(sv3040); }
                let t3036 = if n3039 >= 0 { n3039 } else { r3037 };
                q3033 = t3036;
            }
            if q3033 >= 0 {
                let mut r3042: i32 = q3033;
                let sa3046 = self.ast_checkpoint();
                let mut k3043: i32 = 0;
                loop {
                    let sv3045 = self.ast_checkpoint();
                    let n3044 = self.r_CMENE_clause(s, r3042);
                    if n3044 < 0 || n3044 == r3042 { self.ast_restore(sv3045); break; }
                    r3042 = n3044; k3043 += 1;
                }
                if k3043 < 1 { self.ast_restore(sa3046); }
                let t3041 = if k3043 >= 1 { r3042 } else { -1 };
                q3033 = t3041;
            }
            if q3033 >= 0 {
                let mut r3048: i32 = q3033;
                let sa3052 = self.ast_checkpoint();
                let mut k3049: i32 = 0;
                loop {
                    let sv3051 = self.ast_checkpoint();
                    let n3050 = self.r_free(s, r3048);
                    if n3050 < 0 || n3050 == r3048 { self.ast_restore(sv3051); break; }
                    r3048 = n3050; k3049 += 1;
                }
                let t3047 = r3048;
                q3033 = t3047;
            }
            if q3033 >= 0 {
                let mut r3054: i32 = q3033;
                let sv3057 = self.ast_checkpoint();
                let n3056 = self.r_relative_clauses(s, r3054);
                if n3056 < 0 { self.ast_restore(sv3057); }
                let t3053 = if n3056 >= 0 { n3056 } else { r3054 };
                q3033 = t3053;
            }
            if q3033 >= 0 {
                let mut r3059: i32 = q3033;
                let sv3062 = self.ast_checkpoint();
                let n3061 = self.r_DOhU_elidable(s, r3059);
                if n3061 < 0 { self.ast_restore(sv3062); }
                let t3058 = if n3061 >= 0 { n3061 } else { r3059 };
                q3033 = t3058;
            }
            if q3033 < 0 { self.ast_restore(sv3034); }
            let a3031 = q3033;
            if a3031 < 0 { self.ast_restore(sv3032); }
            res = a3031;
        }
        if res < 0 {
            let sv3064 = self.ast_checkpoint();
            let mut q3065: i32 = pos;
            let sv3066 = self.ast_checkpoint();
            let t3067 = self.r_vocative(s, q3065);
            q3065 = t3067;
            if q3065 >= 0 {
                let mut r3069: i32 = q3065;
                let sv3072 = self.ast_checkpoint();
                let n3071 = self.r_sumti(s, r3069);
                if n3071 < 0 { self.ast_restore(sv3072); }
                let t3068 = if n3071 >= 0 { n3071 } else { r3069 };
                q3065 = t3068;
            }
            if q3065 >= 0 {
                let mut r3074: i32 = q3065;
                let sv3077 = self.ast_checkpoint();
                let n3076 = self.r_DOhU_elidable(s, r3074);
                if n3076 < 0 { self.ast_restore(sv3077); }
                let t3073 = if n3076 >= 0 { n3076 } else { r3074 };
                q3065 = t3073;
            }
            if q3065 < 0 { self.ast_restore(sv3066); }
            let a3063 = q3065;
            if a3063 < 0 { self.ast_restore(sv3064); }
            res = a3063;
        }
        if res < 0 {
            let sv3079 = self.ast_checkpoint();
            let mut q3080: i32 = pos;
            let sv3081 = self.ast_checkpoint();
            let mut t3082: i32 = -1;
            let sv3084 = self.ast_checkpoint();
            let a3083 = self.r_number(s, q3080);
            if a3083 < 0 { self.ast_restore(sv3084); }
            t3082 = a3083;
            if t3082 < 0 {
                let sv3086 = self.ast_checkpoint();
                let a3085 = self.r_lerfu_string(s, q3080);
                if a3085 < 0 { self.ast_restore(sv3086); }
                t3082 = a3085;
            }
            q3080 = t3082;
            if q3080 >= 0 {
                let t3087 = self.r_MAI_clause(s, q3080);
                q3080 = t3087;
            }
            if q3080 < 0 { self.ast_restore(sv3081); }
            let a3078 = q3080;
            if a3078 < 0 { self.ast_restore(sv3079); }
            res = a3078;
        }
        if res < 0 {
            let sv3089 = self.ast_checkpoint();
            let mut q3090: i32 = pos;
            let sv3091 = self.ast_checkpoint();
            let t3092 = self.r_TO_clause(s, q3090);
            q3090 = t3092;
            if q3090 >= 0 {
                let t3093 = self.r_text(s, q3090);
                q3090 = t3093;
            }
            if q3090 >= 0 {
                let mut r3095: i32 = q3090;
                let sv3098 = self.ast_checkpoint();
                let n3097 = self.r_TOI_elidable(s, r3095);
                if n3097 < 0 { self.ast_restore(sv3098); }
                let t3094 = if n3097 >= 0 { n3097 } else { r3095 };
                q3090 = t3094;
            }
            if q3090 < 0 { self.ast_restore(sv3091); }
            let a3088 = q3090;
            if a3088 < 0 { self.ast_restore(sv3089); }
            res = a3088;
        }
        if res < 0 {
            let sv3100 = self.ast_checkpoint();
            let mut q3101: i32 = pos;
            let sv3102 = self.ast_checkpoint();
            let t3103 = self.r_XI_clause(s, q3101);
            q3101 = t3103;
            if q3101 >= 0 {
                let mut r3105: i32 = q3101;
                let sa3109 = self.ast_checkpoint();
                let mut k3106: i32 = 0;
                loop {
                    let sv3108 = self.ast_checkpoint();
                    let n3107 = self.r_free(s, r3105);
                    if n3107 < 0 || n3107 == r3105 { self.ast_restore(sv3108); break; }
                    r3105 = n3107; k3106 += 1;
                }
                let t3104 = r3105;
                q3101 = t3104;
            }
            if q3101 >= 0 {
                let mut t3110: i32 = -1;
                let sv3112 = self.ast_checkpoint();
                let a3111 = self.r_number(s, q3101);
                if a3111 < 0 { self.ast_restore(sv3112); }
                t3110 = a3111;
                if t3110 < 0 {
                    let sv3114 = self.ast_checkpoint();
                    let a3113 = self.r_lerfu_string(s, q3101);
                    if a3113 < 0 { self.ast_restore(sv3114); }
                    t3110 = a3113;
                }
                q3101 = t3110;
            }
            if q3101 >= 0 {
                let mut r3116: i32 = q3101;
                let sv3119 = self.ast_checkpoint();
                let n3118 = self.r_BOI_elidable(s, r3116);
                if n3118 < 0 { self.ast_restore(sv3119); }
                let t3115 = if n3118 >= 0 { n3118 } else { r3116 };
                q3101 = t3115;
            }
            if q3101 < 0 { self.ast_restore(sv3102); }
            let a3099 = q3101;
            if a3099 < 0 { self.ast_restore(sv3100); }
            res = a3099;
        }
        if res < 0 {
            let sv3121 = self.ast_checkpoint();
            let mut q3122: i32 = pos;
            let sv3123 = self.ast_checkpoint();
            let t3124 = self.r_XI_clause(s, q3122);
            q3122 = t3124;
            if q3122 >= 0 {
                let mut r3126: i32 = q3122;
                let sa3130 = self.ast_checkpoint();
                let mut k3127: i32 = 0;
                loop {
                    let sv3129 = self.ast_checkpoint();
                    let n3128 = self.r_free(s, r3126);
                    if n3128 < 0 || n3128 == r3126 { self.ast_restore(sv3129); break; }
                    r3126 = n3128; k3127 += 1;
                }
                let t3125 = r3126;
                q3122 = t3125;
            }
            if q3122 >= 0 {
                let t3131 = self.r_VEI_clause(s, q3122);
                q3122 = t3131;
            }
            if q3122 >= 0 {
                let mut r3133: i32 = q3122;
                let sa3137 = self.ast_checkpoint();
                let mut k3134: i32 = 0;
                loop {
                    let sv3136 = self.ast_checkpoint();
                    let n3135 = self.r_free(s, r3133);
                    if n3135 < 0 || n3135 == r3133 { self.ast_restore(sv3136); break; }
                    r3133 = n3135; k3134 += 1;
                }
                let t3132 = r3133;
                q3122 = t3132;
            }
            if q3122 >= 0 {
                let t3138 = self.r_mex(s, q3122);
                q3122 = t3138;
            }
            if q3122 >= 0 {
                let mut r3140: i32 = q3122;
                let sv3143 = self.ast_checkpoint();
                let n3142 = self.r_VEhO_elidable(s, r3140);
                if n3142 < 0 { self.ast_restore(sv3143); }
                let t3139 = if n3142 >= 0 { n3142 } else { r3140 };
                q3122 = t3139;
            }
            if q3122 < 0 { self.ast_restore(sv3123); }
            let a3120 = q3122;
            if a3120 < 0 { self.ast_restore(sv3121); }
            res = a3120;
        }
        if self.ast_mode {
            if res >= 0 { self.ast_push_exit(131, res); } else { self.ast_restore(ast_mark); }
        }
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_vocative(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_guard {
            let sid = self.classify_selmao(s, pos).0;
            if !mask128_has(0x0000000000440000u64, 0x0000000000000000u64, sid) { return -1; }
        }
        self.r_vocative_fslow(s, pos)
    }
    #[inline(never)]
    fn r_vocative_fslow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 292);
        let memo_key = self.memo_key(pos, 292);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let ast_mark = self.ast_checkpoint();
        if self.ast_mode { self.ast_push_enter(182, pos); }
        let mut res: i32 = -1;
        let sv3145 = self.ast_checkpoint();
        let mut q3146: i32 = pos;
        let sv3147 = self.ast_checkpoint();
        let mut r3149: i32 = q3146;
        let sa3153 = self.ast_checkpoint();
        let mut k3150: i32 = 0;
        loop {
            let sv3152 = self.ast_checkpoint();
            let mut q3154: i32 = r3149;
            let sv3155 = self.ast_checkpoint();
            let t3156 = self.r_COI_clause(s, q3154);
            q3154 = t3156;
            if q3154 >= 0 {
                let mut r3158: i32 = q3154;
                let sv3161 = self.ast_checkpoint();
                let n3160 = self.r_NAI_clause(s, r3158);
                if n3160 < 0 { self.ast_restore(sv3161); }
                let t3157 = if n3160 >= 0 { n3160 } else { r3158 };
                q3154 = t3157;
            }
            if q3154 < 0 { self.ast_restore(sv3155); }
            let n3151 = q3154;
            if n3151 < 0 || n3151 == r3149 { self.ast_restore(sv3152); break; }
            r3149 = n3151; k3150 += 1;
        }
        if k3150 < 1 { self.ast_restore(sa3153); }
        let t3148 = if k3150 >= 1 { r3149 } else { -1 };
        q3146 = t3148;
        if q3146 >= 0 {
            let mut r3163: i32 = q3146;
            let sv3166 = self.ast_checkpoint();
            let n3165 = self.r_DOI_clause(s, r3163);
            if n3165 < 0 { self.ast_restore(sv3166); }
            let t3162 = if n3165 >= 0 { n3165 } else { r3163 };
            q3146 = t3162;
        }
        if q3146 < 0 { self.ast_restore(sv3147); }
        let a3144 = q3146;
        if a3144 < 0 { self.ast_restore(sv3145); }
        res = a3144;
        if res < 0 {
            let sv3168 = self.ast_checkpoint();
            let mut q3169: i32 = pos;
            let sv3170 = self.ast_checkpoint();
            let mut r3172: i32 = q3169;
            let sa3176 = self.ast_checkpoint();
            let mut k3173: i32 = 0;
            loop {
                let sv3175 = self.ast_checkpoint();
                let mut q3177: i32 = r3172;
                let sv3178 = self.ast_checkpoint();
                let t3179 = self.r_COI_clause(s, q3177);
                q3177 = t3179;
                if q3177 >= 0 {
                    let mut r3181: i32 = q3177;
                    let sv3184 = self.ast_checkpoint();
                    let n3183 = self.r_NAI_clause(s, r3181);
                    if n3183 < 0 { self.ast_restore(sv3184); }
                    let t3180 = if n3183 >= 0 { n3183 } else { r3181 };
                    q3177 = t3180;
                }
                if q3177 < 0 { self.ast_restore(sv3178); }
                let n3174 = q3177;
                if n3174 < 0 || n3174 == r3172 { self.ast_restore(sv3175); break; }
                r3172 = n3174; k3173 += 1;
            }
            let t3171 = r3172;
            q3169 = t3171;
            if q3169 >= 0 {
                let t3185 = self.r_DOI_clause(s, q3169);
                q3169 = t3185;
            }
            if q3169 < 0 { self.ast_restore(sv3170); }
            let a3167 = q3169;
            if a3167 < 0 { self.ast_restore(sv3168); }
            res = a3167;
        }
        if self.ast_mode {
            if res >= 0 { self.ast_push_exit(182, res); } else { self.ast_restore(ast_mark); }
        }
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_indicators(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre {
            let (sid, _) = self.classify_selmao(s, pos);
            if sid != SELMAO_UI && sid != SELMAO_CAI && sid != SELMAO_FUhE && sid != SELMAO_DAhO && sid != SELMAO_FUhO {
                return -1;
            }
        }
        self.r_indicators_slow(s, pos)
    }
    #[inline(never)]
    fn r_indicators_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 176);
        let memo_key = self.memo_key(pos, 176);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let ast_mark = self.ast_checkpoint();
        if self.ast_mode { self.ast_push_enter(140, pos); }
        let mut q3186: i32 = pos;
        let sv3187 = self.ast_checkpoint();
        let mut r3189: i32 = q3186;
        let sv3192 = self.ast_checkpoint();
        let n3191 = self.r_FUhE_clause(s, r3189);
        if n3191 < 0 { self.ast_restore(sv3192); }
        let t3188 = if n3191 >= 0 { n3191 } else { r3189 };
        q3186 = t3188;
        if q3186 >= 0 {
            let mut r3194: i32 = q3186;
            let sa3198 = self.ast_checkpoint();
            let mut k3195: i32 = 0;
            loop {
                let sv3197 = self.ast_checkpoint();
                let n3196 = self.r_indicator(s, r3194);
                if n3196 < 0 || n3196 == r3194 { self.ast_restore(sv3197); break; }
                r3194 = n3196; k3195 += 1;
            }
            if k3195 < 1 { self.ast_restore(sa3198); }
            let t3193 = if k3195 >= 1 { r3194 } else { -1 };
            q3186 = t3193;
        }
        if q3186 < 0 { self.ast_restore(sv3187); }
        let res = q3186;
        if self.ast_mode {
            if res >= 0 { self.ast_push_exit(140, res); } else { self.ast_restore(ast_mark); }
        }
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_indicator(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_guard {
            let sid = self.classify_selmao(s, pos).0;
            if !mask128_has(0x0000000200202000u64, 0x0000010000000000u64, sid) { return -1; }
        }
        self.r_indicator_fslow(s, pos)
    }
    #[inline(never)]
    fn r_indicator_fslow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 175);
        let memo_key = self.memo_key(pos, 175);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let ast_mark = self.ast_checkpoint();
        if self.ast_mode { self.ast_push_enter(139, pos); }
        let mut res: i32 = -1;
        let sv3200 = self.ast_checkpoint();
        let mut q3201: i32 = pos;
        let sv3202 = self.ast_checkpoint();
        let mut t3203: i32 = -1;
        let sv3205 = self.ast_checkpoint();
        let a3204 = self.r_UI_clause(s, q3201);
        if a3204 < 0 { self.ast_restore(sv3205); }
        t3203 = a3204;
        if t3203 < 0 {
            let sv3207 = self.ast_checkpoint();
            let a3206 = self.r_CAI_clause(s, q3201);
            if a3206 < 0 { self.ast_restore(sv3207); }
            t3203 = a3206;
        }
        q3201 = t3203;
        if q3201 >= 0 {
            let mut r3209: i32 = q3201;
            let sv3212 = self.ast_checkpoint();
            let n3211 = self.r_NAI_clause(s, r3209);
            if n3211 < 0 { self.ast_restore(sv3212); }
            let t3208 = if n3211 >= 0 { n3211 } else { r3209 };
            q3201 = t3208;
        }
        if q3201 < 0 { self.ast_restore(sv3202); }
        let a3199 = q3201;
        if a3199 < 0 { self.ast_restore(sv3200); }
        res = a3199;
        if res < 0 {
            let sv3214 = self.ast_checkpoint();
            let a3213 = self.r_DAhO_clause(s, pos);
            if a3213 < 0 { self.ast_restore(sv3214); }
            res = a3213;
        }
        if res < 0 {
            let sv3216 = self.ast_checkpoint();
            let a3215 = self.r_FUhO_clause(s, pos);
            if a3215 < 0 { self.ast_restore(sv3216); }
            res = a3215;
        }
        if self.ast_mode {
            if res >= 0 { self.ast_push_exit(139, res); } else { self.ast_restore(ast_mark); }
        }
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_pre_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre { return pos; }
        self.r_pre_clause_slow(s, pos)
    }
    #[inline(never)]
    fn r_pre_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 216);
        let memo_key = self.memo_key(pos, 216);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q3217: i32 = pos;
        let sv3218 = self.ast_checkpoint();
        let mut r3220: i32 = q3217;
        let sv3223 = self.ast_checkpoint();
        let n3222 = self.r_sa_clause(s, r3220);
        if n3222 < 0 { self.ast_restore(sv3223); }
        let t3219 = if n3222 >= 0 { n3222 } else { r3220 };
        q3217 = t3219;
        if q3217 >= 0 {
            let mut r3225: i32 = q3217;
            let sv3228 = self.ast_checkpoint();
            let n3227 = self.r_si_clause(s, r3225);
            if n3227 < 0 { self.ast_restore(sv3228); }
            let t3224 = if n3227 >= 0 { n3227 } else { r3225 };
            q3217 = t3224;
        }
        if q3217 >= 0 {
            let mut r3230: i32 = q3217;
            let sa3234 = self.ast_checkpoint();
            let mut k3231: i32 = 0;
            loop {
                let sv3233 = self.ast_checkpoint();
                let n3232 = self.r_BAhE_clause(s, r3230);
                if n3232 < 0 || n3232 == r3230 { self.ast_restore(sv3233); break; }
                r3230 = n3232; k3231 += 1;
            }
            let t3229 = r3230;
            q3217 = t3229;
        }
        if q3217 < 0 { self.ast_restore(sv3218); }
        let res = q3217;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_post_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if self.limit_error.is_none() {
            let n = self.r_initial_spaces(s, pos);
            let cur = if n > pos { n } else { pos };
            if cur > self.last_pre && cur > self.last_zei && cur > self.last_bu {
                let p = cur as usize;
                if p >= s.len() || ((s[p] | 32) != b'y' && !could_start_indicator(s, cur)) {
                    if cur > self.max_pos { self.max_pos = cur; }
                    return cur;
                }
            }
        }
        if !self.enter_recursive_rule() { return -1; }
        let res = self.r_post_clause_impl(s, pos);
        self.recursion_depth -= 1;
        res
    }
    fn r_post_clause_impl(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 214);
        let memo_key = self.memo_key(pos, 214);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q3235: i32 = pos;
        let sv3236 = self.ast_checkpoint();
        let mut r3238: i32 = q3235;
        let sv3241 = self.ast_checkpoint();
        let n3240 = self.r_spaces(s, r3238);
        if n3240 < 0 { self.ast_restore(sv3241); }
        let t3237 = if n3240 >= 0 { n3240 } else { r3238 };
        q3235 = t3237;
        if q3235 >= 0 {
            let sv3244 = self.ast_checkpoint();
            let sm3245 = self.ast_mode;
            self.ast_mode = false;
            let l3243 = self.r_ZEI_clause(s, q3235);
            self.ast_mode = sm3245;
            self.ast_restore(sv3244);
            let t3242 = if l3243 < 0 { q3235 } else { -1 };
            q3235 = t3242;
        }
        if q3235 >= 0 {
            let sv3248 = self.ast_checkpoint();
            let sm3249 = self.ast_mode;
            self.ast_mode = false;
            let l3247 = self.r_BU_clause(s, q3235);
            self.ast_mode = sm3249;
            self.ast_restore(sv3248);
            let t3246 = if l3247 < 0 { q3235 } else { -1 };
            q3235 = t3246;
        }
        if q3235 >= 0 {
            let mut r3251: i32 = q3235;
            let sa3255 = self.ast_checkpoint();
            let mut k3252: i32 = 0;
            loop {
                let sv3254 = self.ast_checkpoint();
                let n3253 = self.r_indicators(s, r3251);
                if n3253 < 0 || n3253 == r3251 { self.ast_restore(sv3254); break; }
                r3251 = n3253; k3252 += 1;
            }
            let t3250 = r3251;
            q3235 = t3250;
        }
        if q3235 < 0 { self.ast_restore(sv3236); }
        let res = q3235;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    fn r_su_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_su { return -1; }
        let memo_idx = Self::memo_idx(pos, 260);
        let memo_key = self.memo_key(pos, 260);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let ast_mark = self.ast_checkpoint();
        if self.ast_mode { self.ast_push_enter(167, pos); }
        let mut q3256: i32 = pos;
        let sv3257 = self.ast_checkpoint();
        let mut r3259: i32 = q3256;
        let sa3263 = self.ast_checkpoint();
        let mut k3260: i32 = 0;
        loop {
            let sv3262 = self.ast_checkpoint();
            let mut n3261: i32 = -1;
            let sv3265 = self.ast_checkpoint();
            let a3264 = self.r_erasable_clause(s, r3259);
            if a3264 < 0 { self.ast_restore(sv3265); }
            n3261 = a3264;
            if n3261 < 0 {
                let sv3267 = self.ast_checkpoint();
                let mut q3268: i32 = r3259;
                let sv3269 = self.ast_checkpoint();
                let sv3272 = self.ast_checkpoint();
                let sm3273 = self.ast_mode;
                self.ast_mode = false;
                let l3271 = self.r_SU_clause(s, q3268);
                self.ast_mode = sm3273;
                self.ast_restore(sv3272);
                let t3270 = if l3271 < 0 { q3268 } else { -1 };
                q3268 = t3270;
                if q3268 >= 0 {
                    let t3274 = self.r_any_word(s, q3268);
                    q3268 = t3274;
                }
                if q3268 < 0 { self.ast_restore(sv3269); }
                let a3266 = q3268;
                if a3266 < 0 { self.ast_restore(sv3267); }
                n3261 = a3266;
            }
            if n3261 < 0 || n3261 == r3259 { self.ast_restore(sv3262); break; }
            r3259 = n3261; k3260 += 1;
        }
        let t3258 = r3259;
        q3256 = t3258;
        if q3256 >= 0 {
            let t3275 = self.r_SU_clause(s, q3256);
            q3256 = t3275;
        }
        if q3256 < 0 { self.ast_restore(sv3257); }
        let res = q3256;
        if self.ast_mode {
            if res >= 0 { self.ast_push_exit(167, res); } else { self.ast_restore(ast_mark); }
        }
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    fn r_sa_word(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 226);
        let memo_key = self.memo_key(pos, 226);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q3276: i32 = pos;
        let sv3277 = self.ast_checkpoint();
        let sv3280 = self.ast_checkpoint();
        let sm3281 = self.ast_mode;
        self.ast_mode = false;
        let l3279 = self.r_SA(s, q3276);
        self.ast_mode = sm3281;
        self.ast_restore(sv3280);
        let t3278 = if l3279 < 0 { q3276 } else { -1 };
        q3276 = t3278;
        if q3276 >= 0 {
            let sv3284 = self.ast_checkpoint();
            let sm3285 = self.ast_mode;
            self.ast_mode = false;
            let l3283 = self.r_SU(s, q3276);
            self.ast_mode = sm3285;
            self.ast_restore(sv3284);
            let t3282 = if l3283 < 0 { q3276 } else { -1 };
            q3276 = t3282;
        }
        if q3276 >= 0 {
            let t3286 = self.r_erasable_clause(s, q3276);
            q3276 = t3286;
        }
        if q3276 < 0 { self.ast_restore(sv3277); }
        let res = q3276;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    fn r_sa_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_sa { return -1; }
        let memo_idx = Self::memo_idx(pos, 225);
        let memo_key = self.memo_key(pos, 225);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let ast_mark = self.ast_checkpoint();
        if self.ast_mode { self.ast_push_enter(160, pos); }
        let mut r3287: i32 = pos;
        let sa3291 = self.ast_checkpoint();
        let mut k3288: i32 = 0;
        loop {
            let sv3290 = self.ast_checkpoint();
            let mut n3289: i32 = -1;
            let sv3293 = self.ast_checkpoint();
            let mut q3294: i32 = r3287;
            let sv3295 = self.ast_checkpoint();
            let sv3298 = self.ast_checkpoint();
            let sm3299 = self.ast_mode;
            self.ast_mode = false;
            let l3297 = self.r_BRIVLA(s, q3294);
            self.ast_mode = sm3299;
            self.ast_restore(sv3298);
            let t3296 = if l3297 >= 0 { q3294 } else { -1 };
            q3294 = t3296;
            if q3294 >= 0 {
                let mut r3301: i32 = q3294;
                let sa3305 = self.ast_checkpoint();
                let mut k3302: i32 = 0;
                loop {
                    let sv3304 = self.ast_checkpoint();
                    let n3303 = self.r_sa_word(s, r3301);
                    if n3303 < 0 || n3303 == r3301 { self.ast_restore(sv3304); break; }
                    r3301 = n3303; k3302 += 1;
                }
                if k3302 < 1 { self.ast_restore(sa3305); }
                let t3300 = if k3302 >= 1 { r3301 } else { -1 };
                q3294 = t3300;
            }
            if q3294 >= 0 {
                let t3306 = self.r_SA(s, q3294);
                q3294 = t3306;
            }
            if q3294 >= 0 {
                let mut r3308: i32 = q3294;
                let sv3311 = self.ast_checkpoint();
                let n3310 = self.r_spaces(s, r3308);
                if n3310 < 0 { self.ast_restore(sv3311); }
                let t3307 = if n3310 >= 0 { n3310 } else { r3308 };
                q3294 = t3307;
            }
            if q3294 >= 0 {
                let sv3314 = self.ast_checkpoint();
                let sm3315 = self.ast_mode;
                self.ast_mode = false;
                let l3313 = self.r_BRIVLA(s, q3294);
                self.ast_mode = sm3315;
                self.ast_restore(sv3314);
                let t3312 = if l3313 >= 0 { q3294 } else { -1 };
                q3294 = t3312;
            }
            if q3294 < 0 { self.ast_restore(sv3295); }
            let a3292 = q3294;
            if a3292 < 0 { self.ast_restore(sv3293); }
            n3289 = a3292;
            if n3289 < 0 {
                let sv3317 = self.ast_checkpoint();
                let mut q3318: i32 = r3287;
                let sv3319 = self.ast_checkpoint();
                let sv3322 = self.ast_checkpoint();
                let sm3323 = self.ast_mode;
                self.ast_mode = false;
                let l3321 = self.r_CMEVLA(s, q3318);
                self.ast_mode = sm3323;
                self.ast_restore(sv3322);
                let t3320 = if l3321 >= 0 { q3318 } else { -1 };
                q3318 = t3320;
                if q3318 >= 0 {
                    let mut r3325: i32 = q3318;
                    let sa3329 = self.ast_checkpoint();
                    let mut k3326: i32 = 0;
                    loop {
                        let sv3328 = self.ast_checkpoint();
                        let n3327 = self.r_sa_word(s, r3325);
                        if n3327 < 0 || n3327 == r3325 { self.ast_restore(sv3328); break; }
                        r3325 = n3327; k3326 += 1;
                    }
                    if k3326 < 1 { self.ast_restore(sa3329); }
                    let t3324 = if k3326 >= 1 { r3325 } else { -1 };
                    q3318 = t3324;
                }
                if q3318 >= 0 {
                    let t3330 = self.r_SA(s, q3318);
                    q3318 = t3330;
                }
                if q3318 >= 0 {
                    let mut r3332: i32 = q3318;
                    let sv3335 = self.ast_checkpoint();
                    let n3334 = self.r_spaces(s, r3332);
                    if n3334 < 0 { self.ast_restore(sv3335); }
                    let t3331 = if n3334 >= 0 { n3334 } else { r3332 };
                    q3318 = t3331;
                }
                if q3318 >= 0 {
                    let sv3338 = self.ast_checkpoint();
                    let sm3339 = self.ast_mode;
                    self.ast_mode = false;
                    let l3337 = self.r_CMEVLA(s, q3318);
                    self.ast_mode = sm3339;
                    self.ast_restore(sv3338);
                    let t3336 = if l3337 >= 0 { q3318 } else { -1 };
                    q3318 = t3336;
                }
                if q3318 < 0 { self.ast_restore(sv3319); }
                let a3316 = q3318;
                if a3316 < 0 { self.ast_restore(sv3317); }
                n3289 = a3316;
            }
            if n3289 < 0 {
                let sv3341 = self.ast_checkpoint();
                let mut q3342: i32 = r3287;
                let sv3343 = self.ast_checkpoint();
                let sv3346 = self.ast_checkpoint();
                let sm3347 = self.ast_mode;
                self.ast_mode = false;
                let l3345 = self.r_LE(s, q3342);
                self.ast_mode = sm3347;
                self.ast_restore(sv3346);
                let t3344 = if l3345 >= 0 { q3342 } else { -1 };
                q3342 = t3344;
                if q3342 >= 0 {
                    let mut r3349: i32 = q3342;
                    let sa3353 = self.ast_checkpoint();
                    let mut k3350: i32 = 0;
                    loop {
                        let sv3352 = self.ast_checkpoint();
                        let n3351 = self.r_sa_word(s, r3349);
                        if n3351 < 0 || n3351 == r3349 { self.ast_restore(sv3352); break; }
                        r3349 = n3351; k3350 += 1;
                    }
                    if k3350 < 1 { self.ast_restore(sa3353); }
                    let t3348 = if k3350 >= 1 { r3349 } else { -1 };
                    q3342 = t3348;
                }
                if q3342 >= 0 {
                    let t3354 = self.r_SA(s, q3342);
                    q3342 = t3354;
                }
                if q3342 >= 0 {
                    let mut r3356: i32 = q3342;
                    let sv3359 = self.ast_checkpoint();
                    let n3358 = self.r_spaces(s, r3356);
                    if n3358 < 0 { self.ast_restore(sv3359); }
                    let t3355 = if n3358 >= 0 { n3358 } else { r3356 };
                    q3342 = t3355;
                }
                if q3342 >= 0 {
                    let sv3362 = self.ast_checkpoint();
                    let sm3363 = self.ast_mode;
                    self.ast_mode = false;
                    let l3361 = self.r_LE(s, q3342);
                    self.ast_mode = sm3363;
                    self.ast_restore(sv3362);
                    let t3360 = if l3361 >= 0 { q3342 } else { -1 };
                    q3342 = t3360;
                }
                if q3342 < 0 { self.ast_restore(sv3343); }
                let a3340 = q3342;
                if a3340 < 0 { self.ast_restore(sv3341); }
                n3289 = a3340;
            }
            if n3289 < 0 {
                let sv3365 = self.ast_checkpoint();
                let mut q3366: i32 = r3287;
                let sv3367 = self.ast_checkpoint();
                let sv3370 = self.ast_checkpoint();
                let sm3371 = self.ast_mode;
                self.ast_mode = false;
                let l3369 = self.r_LA(s, q3366);
                self.ast_mode = sm3371;
                self.ast_restore(sv3370);
                let t3368 = if l3369 >= 0 { q3366 } else { -1 };
                q3366 = t3368;
                if q3366 >= 0 {
                    let mut r3373: i32 = q3366;
                    let sa3377 = self.ast_checkpoint();
                    let mut k3374: i32 = 0;
                    loop {
                        let sv3376 = self.ast_checkpoint();
                        let n3375 = self.r_sa_word(s, r3373);
                        if n3375 < 0 || n3375 == r3373 { self.ast_restore(sv3376); break; }
                        r3373 = n3375; k3374 += 1;
                    }
                    if k3374 < 1 { self.ast_restore(sa3377); }
                    let t3372 = if k3374 >= 1 { r3373 } else { -1 };
                    q3366 = t3372;
                }
                if q3366 >= 0 {
                    let t3378 = self.r_SA(s, q3366);
                    q3366 = t3378;
                }
                if q3366 >= 0 {
                    let mut r3380: i32 = q3366;
                    let sv3383 = self.ast_checkpoint();
                    let n3382 = self.r_spaces(s, r3380);
                    if n3382 < 0 { self.ast_restore(sv3383); }
                    let t3379 = if n3382 >= 0 { n3382 } else { r3380 };
                    q3366 = t3379;
                }
                if q3366 >= 0 {
                    let sv3386 = self.ast_checkpoint();
                    let sm3387 = self.ast_mode;
                    self.ast_mode = false;
                    let l3385 = self.r_LA(s, q3366);
                    self.ast_mode = sm3387;
                    self.ast_restore(sv3386);
                    let t3384 = if l3385 >= 0 { q3366 } else { -1 };
                    q3366 = t3384;
                }
                if q3366 < 0 { self.ast_restore(sv3367); }
                let a3364 = q3366;
                if a3364 < 0 { self.ast_restore(sv3365); }
                n3289 = a3364;
            }
            if n3289 < 0 {
                let sv3389 = self.ast_checkpoint();
                let mut q3390: i32 = r3287;
                let sv3391 = self.ast_checkpoint();
                let sv3394 = self.ast_checkpoint();
                let sm3395 = self.ast_mode;
                self.ast_mode = false;
                let l3393 = self.r_KOhA(s, q3390);
                self.ast_mode = sm3395;
                self.ast_restore(sv3394);
                let t3392 = if l3393 >= 0 { q3390 } else { -1 };
                q3390 = t3392;
                if q3390 >= 0 {
                    let mut r3397: i32 = q3390;
                    let sa3401 = self.ast_checkpoint();
                    let mut k3398: i32 = 0;
                    loop {
                        let sv3400 = self.ast_checkpoint();
                        let n3399 = self.r_sa_word(s, r3397);
                        if n3399 < 0 || n3399 == r3397 { self.ast_restore(sv3400); break; }
                        r3397 = n3399; k3398 += 1;
                    }
                    if k3398 < 1 { self.ast_restore(sa3401); }
                    let t3396 = if k3398 >= 1 { r3397 } else { -1 };
                    q3390 = t3396;
                }
                if q3390 >= 0 {
                    let t3402 = self.r_SA(s, q3390);
                    q3390 = t3402;
                }
                if q3390 >= 0 {
                    let mut r3404: i32 = q3390;
                    let sv3407 = self.ast_checkpoint();
                    let n3406 = self.r_spaces(s, r3404);
                    if n3406 < 0 { self.ast_restore(sv3407); }
                    let t3403 = if n3406 >= 0 { n3406 } else { r3404 };
                    q3390 = t3403;
                }
                if q3390 >= 0 {
                    let sv3410 = self.ast_checkpoint();
                    let sm3411 = self.ast_mode;
                    self.ast_mode = false;
                    let l3409 = self.r_KOhA(s, q3390);
                    self.ast_mode = sm3411;
                    self.ast_restore(sv3410);
                    let t3408 = if l3409 >= 0 { q3390 } else { -1 };
                    q3390 = t3408;
                }
                if q3390 < 0 { self.ast_restore(sv3391); }
                let a3388 = q3390;
                if a3388 < 0 { self.ast_restore(sv3389); }
                n3289 = a3388;
            }
            if n3289 < 0 {
                let sv3413 = self.ast_checkpoint();
                let mut q3414: i32 = r3287;
                let sv3415 = self.ast_checkpoint();
                let sv3418 = self.ast_checkpoint();
                let sm3419 = self.ast_mode;
                self.ast_mode = false;
                let l3417 = self.r_I(s, q3414);
                self.ast_mode = sm3419;
                self.ast_restore(sv3418);
                let t3416 = if l3417 >= 0 { q3414 } else { -1 };
                q3414 = t3416;
                if q3414 >= 0 {
                    let mut r3421: i32 = q3414;
                    let sa3425 = self.ast_checkpoint();
                    let mut k3422: i32 = 0;
                    loop {
                        let sv3424 = self.ast_checkpoint();
                        let n3423 = self.r_sa_word(s, r3421);
                        if n3423 < 0 || n3423 == r3421 { self.ast_restore(sv3424); break; }
                        r3421 = n3423; k3422 += 1;
                    }
                    if k3422 < 1 { self.ast_restore(sa3425); }
                    let t3420 = if k3422 >= 1 { r3421 } else { -1 };
                    q3414 = t3420;
                }
                if q3414 >= 0 {
                    let t3426 = self.r_SA(s, q3414);
                    q3414 = t3426;
                }
                if q3414 >= 0 {
                    let mut r3428: i32 = q3414;
                    let sv3431 = self.ast_checkpoint();
                    let n3430 = self.r_spaces(s, r3428);
                    if n3430 < 0 { self.ast_restore(sv3431); }
                    let t3427 = if n3430 >= 0 { n3430 } else { r3428 };
                    q3414 = t3427;
                }
                if q3414 >= 0 {
                    let sv3434 = self.ast_checkpoint();
                    let sm3435 = self.ast_mode;
                    self.ast_mode = false;
                    let l3433 = self.r_I(s, q3414);
                    self.ast_mode = sm3435;
                    self.ast_restore(sv3434);
                    let t3432 = if l3433 >= 0 { q3414 } else { -1 };
                    q3414 = t3432;
                }
                if q3414 < 0 { self.ast_restore(sv3415); }
                let a3412 = q3414;
                if a3412 < 0 { self.ast_restore(sv3413); }
                n3289 = a3412;
            }
            if n3289 < 0 {
                let sv3437 = self.ast_checkpoint();
                let mut q3438: i32 = r3287;
                let sv3439 = self.ast_checkpoint();
                let sv3442 = self.ast_checkpoint();
                let sm3443 = self.ast_mode;
                self.ast_mode = false;
                let l3441 = self.r_NIhO(s, q3438);
                self.ast_mode = sm3443;
                self.ast_restore(sv3442);
                let t3440 = if l3441 >= 0 { q3438 } else { -1 };
                q3438 = t3440;
                if q3438 >= 0 {
                    let mut r3445: i32 = q3438;
                    let sa3449 = self.ast_checkpoint();
                    let mut k3446: i32 = 0;
                    loop {
                        let sv3448 = self.ast_checkpoint();
                        let n3447 = self.r_sa_word(s, r3445);
                        if n3447 < 0 || n3447 == r3445 { self.ast_restore(sv3448); break; }
                        r3445 = n3447; k3446 += 1;
                    }
                    if k3446 < 1 { self.ast_restore(sa3449); }
                    let t3444 = if k3446 >= 1 { r3445 } else { -1 };
                    q3438 = t3444;
                }
                if q3438 >= 0 {
                    let t3450 = self.r_SA(s, q3438);
                    q3438 = t3450;
                }
                if q3438 >= 0 {
                    let mut r3452: i32 = q3438;
                    let sv3455 = self.ast_checkpoint();
                    let n3454 = self.r_spaces(s, r3452);
                    if n3454 < 0 { self.ast_restore(sv3455); }
                    let t3451 = if n3454 >= 0 { n3454 } else { r3452 };
                    q3438 = t3451;
                }
                if q3438 >= 0 {
                    let sv3458 = self.ast_checkpoint();
                    let sm3459 = self.ast_mode;
                    self.ast_mode = false;
                    let l3457 = self.r_NIhO(s, q3438);
                    self.ast_mode = sm3459;
                    self.ast_restore(sv3458);
                    let t3456 = if l3457 >= 0 { q3438 } else { -1 };
                    q3438 = t3456;
                }
                if q3438 < 0 { self.ast_restore(sv3439); }
                let a3436 = q3438;
                if a3436 < 0 { self.ast_restore(sv3437); }
                n3289 = a3436;
            }
            if n3289 < 0 {
                let sv3461 = self.ast_checkpoint();
                let mut q3462: i32 = r3287;
                let sv3463 = self.ast_checkpoint();
                let sv3466 = self.ast_checkpoint();
                let sm3467 = self.ast_mode;
                self.ast_mode = false;
                let l3465 = self.r_NU(s, q3462);
                self.ast_mode = sm3467;
                self.ast_restore(sv3466);
                let t3464 = if l3465 >= 0 { q3462 } else { -1 };
                q3462 = t3464;
                if q3462 >= 0 {
                    let mut r3469: i32 = q3462;
                    let sa3473 = self.ast_checkpoint();
                    let mut k3470: i32 = 0;
                    loop {
                        let sv3472 = self.ast_checkpoint();
                        let n3471 = self.r_sa_word(s, r3469);
                        if n3471 < 0 || n3471 == r3469 { self.ast_restore(sv3472); break; }
                        r3469 = n3471; k3470 += 1;
                    }
                    if k3470 < 1 { self.ast_restore(sa3473); }
                    let t3468 = if k3470 >= 1 { r3469 } else { -1 };
                    q3462 = t3468;
                }
                if q3462 >= 0 {
                    let t3474 = self.r_SA(s, q3462);
                    q3462 = t3474;
                }
                if q3462 >= 0 {
                    let mut r3476: i32 = q3462;
                    let sv3479 = self.ast_checkpoint();
                    let n3478 = self.r_spaces(s, r3476);
                    if n3478 < 0 { self.ast_restore(sv3479); }
                    let t3475 = if n3478 >= 0 { n3478 } else { r3476 };
                    q3462 = t3475;
                }
                if q3462 >= 0 {
                    let sv3482 = self.ast_checkpoint();
                    let sm3483 = self.ast_mode;
                    self.ast_mode = false;
                    let l3481 = self.r_NU(s, q3462);
                    self.ast_mode = sm3483;
                    self.ast_restore(sv3482);
                    let t3480 = if l3481 >= 0 { q3462 } else { -1 };
                    q3462 = t3480;
                }
                if q3462 < 0 { self.ast_restore(sv3463); }
                let a3460 = q3462;
                if a3460 < 0 { self.ast_restore(sv3461); }
                n3289 = a3460;
            }
            if n3289 < 0 {
                let sv3485 = self.ast_checkpoint();
                let mut q3486: i32 = r3287;
                let sv3487 = self.ast_checkpoint();
                let sv3490 = self.ast_checkpoint();
                let sm3491 = self.ast_mode;
                self.ast_mode = false;
                let l3489 = self.r_NOI(s, q3486);
                self.ast_mode = sm3491;
                self.ast_restore(sv3490);
                let t3488 = if l3489 >= 0 { q3486 } else { -1 };
                q3486 = t3488;
                if q3486 >= 0 {
                    let mut r3493: i32 = q3486;
                    let sa3497 = self.ast_checkpoint();
                    let mut k3494: i32 = 0;
                    loop {
                        let sv3496 = self.ast_checkpoint();
                        let n3495 = self.r_sa_word(s, r3493);
                        if n3495 < 0 || n3495 == r3493 { self.ast_restore(sv3496); break; }
                        r3493 = n3495; k3494 += 1;
                    }
                    if k3494 < 1 { self.ast_restore(sa3497); }
                    let t3492 = if k3494 >= 1 { r3493 } else { -1 };
                    q3486 = t3492;
                }
                if q3486 >= 0 {
                    let t3498 = self.r_SA(s, q3486);
                    q3486 = t3498;
                }
                if q3486 >= 0 {
                    let mut r3500: i32 = q3486;
                    let sv3503 = self.ast_checkpoint();
                    let n3502 = self.r_spaces(s, r3500);
                    if n3502 < 0 { self.ast_restore(sv3503); }
                    let t3499 = if n3502 >= 0 { n3502 } else { r3500 };
                    q3486 = t3499;
                }
                if q3486 >= 0 {
                    let sv3506 = self.ast_checkpoint();
                    let sm3507 = self.ast_mode;
                    self.ast_mode = false;
                    let l3505 = self.r_NOI(s, q3486);
                    self.ast_mode = sm3507;
                    self.ast_restore(sv3506);
                    let t3504 = if l3505 >= 0 { q3486 } else { -1 };
                    q3486 = t3504;
                }
                if q3486 < 0 { self.ast_restore(sv3487); }
                let a3484 = q3486;
                if a3484 < 0 { self.ast_restore(sv3485); }
                n3289 = a3484;
            }
            if n3289 < 0 {
                let sv3509 = self.ast_checkpoint();
                let mut q3510: i32 = r3287;
                let sv3511 = self.ast_checkpoint();
                let sv3514 = self.ast_checkpoint();
                let sm3515 = self.ast_mode;
                self.ast_mode = false;
                let l3513 = self.r_GOI(s, q3510);
                self.ast_mode = sm3515;
                self.ast_restore(sv3514);
                let t3512 = if l3513 >= 0 { q3510 } else { -1 };
                q3510 = t3512;
                if q3510 >= 0 {
                    let mut r3517: i32 = q3510;
                    let sa3521 = self.ast_checkpoint();
                    let mut k3518: i32 = 0;
                    loop {
                        let sv3520 = self.ast_checkpoint();
                        let n3519 = self.r_sa_word(s, r3517);
                        if n3519 < 0 || n3519 == r3517 { self.ast_restore(sv3520); break; }
                        r3517 = n3519; k3518 += 1;
                    }
                    if k3518 < 1 { self.ast_restore(sa3521); }
                    let t3516 = if k3518 >= 1 { r3517 } else { -1 };
                    q3510 = t3516;
                }
                if q3510 >= 0 {
                    let t3522 = self.r_SA(s, q3510);
                    q3510 = t3522;
                }
                if q3510 >= 0 {
                    let mut r3524: i32 = q3510;
                    let sv3527 = self.ast_checkpoint();
                    let n3526 = self.r_spaces(s, r3524);
                    if n3526 < 0 { self.ast_restore(sv3527); }
                    let t3523 = if n3526 >= 0 { n3526 } else { r3524 };
                    q3510 = t3523;
                }
                if q3510 >= 0 {
                    let sv3530 = self.ast_checkpoint();
                    let sm3531 = self.ast_mode;
                    self.ast_mode = false;
                    let l3529 = self.r_GOI(s, q3510);
                    self.ast_mode = sm3531;
                    self.ast_restore(sv3530);
                    let t3528 = if l3529 >= 0 { q3510 } else { -1 };
                    q3510 = t3528;
                }
                if q3510 < 0 { self.ast_restore(sv3511); }
                let a3508 = q3510;
                if a3508 < 0 { self.ast_restore(sv3509); }
                n3289 = a3508;
            }
            if n3289 < 0 {
                let sv3533 = self.ast_checkpoint();
                let mut q3534: i32 = r3287;
                let sv3535 = self.ast_checkpoint();
                let sv3538 = self.ast_checkpoint();
                let sm3539 = self.ast_mode;
                self.ast_mode = false;
                let l3537 = self.r_FA(s, q3534);
                self.ast_mode = sm3539;
                self.ast_restore(sv3538);
                let t3536 = if l3537 >= 0 { q3534 } else { -1 };
                q3534 = t3536;
                if q3534 >= 0 {
                    let mut r3541: i32 = q3534;
                    let sa3545 = self.ast_checkpoint();
                    let mut k3542: i32 = 0;
                    loop {
                        let sv3544 = self.ast_checkpoint();
                        let n3543 = self.r_sa_word(s, r3541);
                        if n3543 < 0 || n3543 == r3541 { self.ast_restore(sv3544); break; }
                        r3541 = n3543; k3542 += 1;
                    }
                    if k3542 < 1 { self.ast_restore(sa3545); }
                    let t3540 = if k3542 >= 1 { r3541 } else { -1 };
                    q3534 = t3540;
                }
                if q3534 >= 0 {
                    let t3546 = self.r_SA(s, q3534);
                    q3534 = t3546;
                }
                if q3534 >= 0 {
                    let mut r3548: i32 = q3534;
                    let sv3551 = self.ast_checkpoint();
                    let n3550 = self.r_spaces(s, r3548);
                    if n3550 < 0 { self.ast_restore(sv3551); }
                    let t3547 = if n3550 >= 0 { n3550 } else { r3548 };
                    q3534 = t3547;
                }
                if q3534 >= 0 {
                    let sv3554 = self.ast_checkpoint();
                    let sm3555 = self.ast_mode;
                    self.ast_mode = false;
                    let l3553 = self.r_FA(s, q3534);
                    self.ast_mode = sm3555;
                    self.ast_restore(sv3554);
                    let t3552 = if l3553 >= 0 { q3534 } else { -1 };
                    q3534 = t3552;
                }
                if q3534 < 0 { self.ast_restore(sv3535); }
                let a3532 = q3534;
                if a3532 < 0 { self.ast_restore(sv3533); }
                n3289 = a3532;
            }
            if n3289 < 0 {
                let sv3557 = self.ast_checkpoint();
                let mut q3558: i32 = r3287;
                let sv3559 = self.ast_checkpoint();
                let sv3562 = self.ast_checkpoint();
                let sm3563 = self.ast_mode;
                self.ast_mode = false;
                let l3561 = self.r_PU(s, q3558);
                self.ast_mode = sm3563;
                self.ast_restore(sv3562);
                let t3560 = if l3561 >= 0 { q3558 } else { -1 };
                q3558 = t3560;
                if q3558 >= 0 {
                    let mut r3565: i32 = q3558;
                    let sa3569 = self.ast_checkpoint();
                    let mut k3566: i32 = 0;
                    loop {
                        let sv3568 = self.ast_checkpoint();
                        let n3567 = self.r_sa_word(s, r3565);
                        if n3567 < 0 || n3567 == r3565 { self.ast_restore(sv3568); break; }
                        r3565 = n3567; k3566 += 1;
                    }
                    if k3566 < 1 { self.ast_restore(sa3569); }
                    let t3564 = if k3566 >= 1 { r3565 } else { -1 };
                    q3558 = t3564;
                }
                if q3558 >= 0 {
                    let t3570 = self.r_SA(s, q3558);
                    q3558 = t3570;
                }
                if q3558 >= 0 {
                    let mut r3572: i32 = q3558;
                    let sv3575 = self.ast_checkpoint();
                    let n3574 = self.r_spaces(s, r3572);
                    if n3574 < 0 { self.ast_restore(sv3575); }
                    let t3571 = if n3574 >= 0 { n3574 } else { r3572 };
                    q3558 = t3571;
                }
                if q3558 >= 0 {
                    let sv3578 = self.ast_checkpoint();
                    let sm3579 = self.ast_mode;
                    self.ast_mode = false;
                    let l3577 = self.r_PU(s, q3558);
                    self.ast_mode = sm3579;
                    self.ast_restore(sv3578);
                    let t3576 = if l3577 >= 0 { q3558 } else { -1 };
                    q3558 = t3576;
                }
                if q3558 < 0 { self.ast_restore(sv3559); }
                let a3556 = q3558;
                if a3556 < 0 { self.ast_restore(sv3557); }
                n3289 = a3556;
            }
            if n3289 < 0 {
                let sv3581 = self.ast_checkpoint();
                let mut q3582: i32 = r3287;
                let sv3583 = self.ast_checkpoint();
                let sv3586 = self.ast_checkpoint();
                let sm3587 = self.ast_mode;
                self.ast_mode = false;
                let l3585 = self.r_BAI(s, q3582);
                self.ast_mode = sm3587;
                self.ast_restore(sv3586);
                let t3584 = if l3585 >= 0 { q3582 } else { -1 };
                q3582 = t3584;
                if q3582 >= 0 {
                    let mut r3589: i32 = q3582;
                    let sa3593 = self.ast_checkpoint();
                    let mut k3590: i32 = 0;
                    loop {
                        let sv3592 = self.ast_checkpoint();
                        let n3591 = self.r_sa_word(s, r3589);
                        if n3591 < 0 || n3591 == r3589 { self.ast_restore(sv3592); break; }
                        r3589 = n3591; k3590 += 1;
                    }
                    if k3590 < 1 { self.ast_restore(sa3593); }
                    let t3588 = if k3590 >= 1 { r3589 } else { -1 };
                    q3582 = t3588;
                }
                if q3582 >= 0 {
                    let t3594 = self.r_SA(s, q3582);
                    q3582 = t3594;
                }
                if q3582 >= 0 {
                    let mut r3596: i32 = q3582;
                    let sv3599 = self.ast_checkpoint();
                    let n3598 = self.r_spaces(s, r3596);
                    if n3598 < 0 { self.ast_restore(sv3599); }
                    let t3595 = if n3598 >= 0 { n3598 } else { r3596 };
                    q3582 = t3595;
                }
                if q3582 >= 0 {
                    let sv3602 = self.ast_checkpoint();
                    let sm3603 = self.ast_mode;
                    self.ast_mode = false;
                    let l3601 = self.r_BAI(s, q3582);
                    self.ast_mode = sm3603;
                    self.ast_restore(sv3602);
                    let t3600 = if l3601 >= 0 { q3582 } else { -1 };
                    q3582 = t3600;
                }
                if q3582 < 0 { self.ast_restore(sv3583); }
                let a3580 = q3582;
                if a3580 < 0 { self.ast_restore(sv3581); }
                n3289 = a3580;
            }
            if n3289 < 0 {
                let sv3605 = self.ast_checkpoint();
                let mut q3606: i32 = r3287;
                let sv3607 = self.ast_checkpoint();
                let sv3610 = self.ast_checkpoint();
                let sm3611 = self.ast_mode;
                self.ast_mode = false;
                let l3609 = self.r_A(s, q3606);
                self.ast_mode = sm3611;
                self.ast_restore(sv3610);
                let t3608 = if l3609 >= 0 { q3606 } else { -1 };
                q3606 = t3608;
                if q3606 >= 0 {
                    let mut r3613: i32 = q3606;
                    let sa3617 = self.ast_checkpoint();
                    let mut k3614: i32 = 0;
                    loop {
                        let sv3616 = self.ast_checkpoint();
                        let n3615 = self.r_sa_word(s, r3613);
                        if n3615 < 0 || n3615 == r3613 { self.ast_restore(sv3616); break; }
                        r3613 = n3615; k3614 += 1;
                    }
                    if k3614 < 1 { self.ast_restore(sa3617); }
                    let t3612 = if k3614 >= 1 { r3613 } else { -1 };
                    q3606 = t3612;
                }
                if q3606 >= 0 {
                    let t3618 = self.r_SA(s, q3606);
                    q3606 = t3618;
                }
                if q3606 >= 0 {
                    let mut r3620: i32 = q3606;
                    let sv3623 = self.ast_checkpoint();
                    let n3622 = self.r_spaces(s, r3620);
                    if n3622 < 0 { self.ast_restore(sv3623); }
                    let t3619 = if n3622 >= 0 { n3622 } else { r3620 };
                    q3606 = t3619;
                }
                if q3606 >= 0 {
                    let sv3626 = self.ast_checkpoint();
                    let sm3627 = self.ast_mode;
                    self.ast_mode = false;
                    let l3625 = self.r_A(s, q3606);
                    self.ast_mode = sm3627;
                    self.ast_restore(sv3626);
                    let t3624 = if l3625 >= 0 { q3606 } else { -1 };
                    q3606 = t3624;
                }
                if q3606 < 0 { self.ast_restore(sv3607); }
                let a3604 = q3606;
                if a3604 < 0 { self.ast_restore(sv3605); }
                n3289 = a3604;
            }
            if n3289 < 0 {
                let sv3629 = self.ast_checkpoint();
                let mut q3630: i32 = r3287;
                let sv3631 = self.ast_checkpoint();
                let sv3634 = self.ast_checkpoint();
                let sm3635 = self.ast_mode;
                self.ast_mode = false;
                let l3633 = self.r_JA(s, q3630);
                self.ast_mode = sm3635;
                self.ast_restore(sv3634);
                let t3632 = if l3633 >= 0 { q3630 } else { -1 };
                q3630 = t3632;
                if q3630 >= 0 {
                    let mut r3637: i32 = q3630;
                    let sa3641 = self.ast_checkpoint();
                    let mut k3638: i32 = 0;
                    loop {
                        let sv3640 = self.ast_checkpoint();
                        let n3639 = self.r_sa_word(s, r3637);
                        if n3639 < 0 || n3639 == r3637 { self.ast_restore(sv3640); break; }
                        r3637 = n3639; k3638 += 1;
                    }
                    if k3638 < 1 { self.ast_restore(sa3641); }
                    let t3636 = if k3638 >= 1 { r3637 } else { -1 };
                    q3630 = t3636;
                }
                if q3630 >= 0 {
                    let t3642 = self.r_SA(s, q3630);
                    q3630 = t3642;
                }
                if q3630 >= 0 {
                    let mut r3644: i32 = q3630;
                    let sv3647 = self.ast_checkpoint();
                    let n3646 = self.r_spaces(s, r3644);
                    if n3646 < 0 { self.ast_restore(sv3647); }
                    let t3643 = if n3646 >= 0 { n3646 } else { r3644 };
                    q3630 = t3643;
                }
                if q3630 >= 0 {
                    let sv3650 = self.ast_checkpoint();
                    let sm3651 = self.ast_mode;
                    self.ast_mode = false;
                    let l3649 = self.r_JA(s, q3630);
                    self.ast_mode = sm3651;
                    self.ast_restore(sv3650);
                    let t3648 = if l3649 >= 0 { q3630 } else { -1 };
                    q3630 = t3648;
                }
                if q3630 < 0 { self.ast_restore(sv3631); }
                let a3628 = q3630;
                if a3628 < 0 { self.ast_restore(sv3629); }
                n3289 = a3628;
            }
            if n3289 < 0 {
                let sv3653 = self.ast_checkpoint();
                let mut q3654: i32 = r3287;
                let sv3655 = self.ast_checkpoint();
                let sv3658 = self.ast_checkpoint();
                let sm3659 = self.ast_mode;
                self.ast_mode = false;
                let l3657 = self.r_GIhA(s, q3654);
                self.ast_mode = sm3659;
                self.ast_restore(sv3658);
                let t3656 = if l3657 >= 0 { q3654 } else { -1 };
                q3654 = t3656;
                if q3654 >= 0 {
                    let mut r3661: i32 = q3654;
                    let sa3665 = self.ast_checkpoint();
                    let mut k3662: i32 = 0;
                    loop {
                        let sv3664 = self.ast_checkpoint();
                        let n3663 = self.r_sa_word(s, r3661);
                        if n3663 < 0 || n3663 == r3661 { self.ast_restore(sv3664); break; }
                        r3661 = n3663; k3662 += 1;
                    }
                    if k3662 < 1 { self.ast_restore(sa3665); }
                    let t3660 = if k3662 >= 1 { r3661 } else { -1 };
                    q3654 = t3660;
                }
                if q3654 >= 0 {
                    let t3666 = self.r_SA(s, q3654);
                    q3654 = t3666;
                }
                if q3654 >= 0 {
                    let mut r3668: i32 = q3654;
                    let sv3671 = self.ast_checkpoint();
                    let n3670 = self.r_spaces(s, r3668);
                    if n3670 < 0 { self.ast_restore(sv3671); }
                    let t3667 = if n3670 >= 0 { n3670 } else { r3668 };
                    q3654 = t3667;
                }
                if q3654 >= 0 {
                    let sv3674 = self.ast_checkpoint();
                    let sm3675 = self.ast_mode;
                    self.ast_mode = false;
                    let l3673 = self.r_GIhA(s, q3654);
                    self.ast_mode = sm3675;
                    self.ast_restore(sv3674);
                    let t3672 = if l3673 >= 0 { q3654 } else { -1 };
                    q3654 = t3672;
                }
                if q3654 < 0 { self.ast_restore(sv3655); }
                let a3652 = q3654;
                if a3652 < 0 { self.ast_restore(sv3653); }
                n3289 = a3652;
            }
            if n3289 < 0 {
                let sv3677 = self.ast_checkpoint();
                let mut q3678: i32 = r3287;
                let sv3679 = self.ast_checkpoint();
                let sv3682 = self.ast_checkpoint();
                let sm3683 = self.ast_mode;
                self.ast_mode = false;
                let l3681 = self.r_JOI(s, q3678);
                self.ast_mode = sm3683;
                self.ast_restore(sv3682);
                let t3680 = if l3681 >= 0 { q3678 } else { -1 };
                q3678 = t3680;
                if q3678 >= 0 {
                    let mut r3685: i32 = q3678;
                    let sa3689 = self.ast_checkpoint();
                    let mut k3686: i32 = 0;
                    loop {
                        let sv3688 = self.ast_checkpoint();
                        let n3687 = self.r_sa_word(s, r3685);
                        if n3687 < 0 || n3687 == r3685 { self.ast_restore(sv3688); break; }
                        r3685 = n3687; k3686 += 1;
                    }
                    if k3686 < 1 { self.ast_restore(sa3689); }
                    let t3684 = if k3686 >= 1 { r3685 } else { -1 };
                    q3678 = t3684;
                }
                if q3678 >= 0 {
                    let t3690 = self.r_SA(s, q3678);
                    q3678 = t3690;
                }
                if q3678 >= 0 {
                    let mut r3692: i32 = q3678;
                    let sv3695 = self.ast_checkpoint();
                    let n3694 = self.r_spaces(s, r3692);
                    if n3694 < 0 { self.ast_restore(sv3695); }
                    let t3691 = if n3694 >= 0 { n3694 } else { r3692 };
                    q3678 = t3691;
                }
                if q3678 >= 0 {
                    let sv3698 = self.ast_checkpoint();
                    let sm3699 = self.ast_mode;
                    self.ast_mode = false;
                    let l3697 = self.r_JOI(s, q3678);
                    self.ast_mode = sm3699;
                    self.ast_restore(sv3698);
                    let t3696 = if l3697 >= 0 { q3678 } else { -1 };
                    q3678 = t3696;
                }
                if q3678 < 0 { self.ast_restore(sv3679); }
                let a3676 = q3678;
                if a3676 < 0 { self.ast_restore(sv3677); }
                n3289 = a3676;
            }
            if n3289 < 0 {
                let sv3701 = self.ast_checkpoint();
                let mut q3702: i32 = r3287;
                let sv3703 = self.ast_checkpoint();
                let sv3706 = self.ast_checkpoint();
                let sm3707 = self.ast_mode;
                self.ast_mode = false;
                let l3705 = self.r_GA(s, q3702);
                self.ast_mode = sm3707;
                self.ast_restore(sv3706);
                let t3704 = if l3705 >= 0 { q3702 } else { -1 };
                q3702 = t3704;
                if q3702 >= 0 {
                    let mut r3709: i32 = q3702;
                    let sa3713 = self.ast_checkpoint();
                    let mut k3710: i32 = 0;
                    loop {
                        let sv3712 = self.ast_checkpoint();
                        let n3711 = self.r_sa_word(s, r3709);
                        if n3711 < 0 || n3711 == r3709 { self.ast_restore(sv3712); break; }
                        r3709 = n3711; k3710 += 1;
                    }
                    if k3710 < 1 { self.ast_restore(sa3713); }
                    let t3708 = if k3710 >= 1 { r3709 } else { -1 };
                    q3702 = t3708;
                }
                if q3702 >= 0 {
                    let t3714 = self.r_SA(s, q3702);
                    q3702 = t3714;
                }
                if q3702 >= 0 {
                    let mut r3716: i32 = q3702;
                    let sv3719 = self.ast_checkpoint();
                    let n3718 = self.r_spaces(s, r3716);
                    if n3718 < 0 { self.ast_restore(sv3719); }
                    let t3715 = if n3718 >= 0 { n3718 } else { r3716 };
                    q3702 = t3715;
                }
                if q3702 >= 0 {
                    let sv3722 = self.ast_checkpoint();
                    let sm3723 = self.ast_mode;
                    self.ast_mode = false;
                    let l3721 = self.r_GA(s, q3702);
                    self.ast_mode = sm3723;
                    self.ast_restore(sv3722);
                    let t3720 = if l3721 >= 0 { q3702 } else { -1 };
                    q3702 = t3720;
                }
                if q3702 < 0 { self.ast_restore(sv3703); }
                let a3700 = q3702;
                if a3700 < 0 { self.ast_restore(sv3701); }
                n3289 = a3700;
            }
            if n3289 < 0 {
                let sv3725 = self.ast_checkpoint();
                let mut q3726: i32 = r3287;
                let sv3727 = self.ast_checkpoint();
                let sv3730 = self.ast_checkpoint();
                let sm3731 = self.ast_mode;
                self.ast_mode = false;
                let l3729 = self.r_KE(s, q3726);
                self.ast_mode = sm3731;
                self.ast_restore(sv3730);
                let t3728 = if l3729 >= 0 { q3726 } else { -1 };
                q3726 = t3728;
                if q3726 >= 0 {
                    let mut r3733: i32 = q3726;
                    let sa3737 = self.ast_checkpoint();
                    let mut k3734: i32 = 0;
                    loop {
                        let sv3736 = self.ast_checkpoint();
                        let n3735 = self.r_sa_word(s, r3733);
                        if n3735 < 0 || n3735 == r3733 { self.ast_restore(sv3736); break; }
                        r3733 = n3735; k3734 += 1;
                    }
                    if k3734 < 1 { self.ast_restore(sa3737); }
                    let t3732 = if k3734 >= 1 { r3733 } else { -1 };
                    q3726 = t3732;
                }
                if q3726 >= 0 {
                    let t3738 = self.r_SA(s, q3726);
                    q3726 = t3738;
                }
                if q3726 >= 0 {
                    let mut r3740: i32 = q3726;
                    let sv3743 = self.ast_checkpoint();
                    let n3742 = self.r_spaces(s, r3740);
                    if n3742 < 0 { self.ast_restore(sv3743); }
                    let t3739 = if n3742 >= 0 { n3742 } else { r3740 };
                    q3726 = t3739;
                }
                if q3726 >= 0 {
                    let sv3746 = self.ast_checkpoint();
                    let sm3747 = self.ast_mode;
                    self.ast_mode = false;
                    let l3745 = self.r_KE(s, q3726);
                    self.ast_mode = sm3747;
                    self.ast_restore(sv3746);
                    let t3744 = if l3745 >= 0 { q3726 } else { -1 };
                    q3726 = t3744;
                }
                if q3726 < 0 { self.ast_restore(sv3727); }
                let a3724 = q3726;
                if a3724 < 0 { self.ast_restore(sv3725); }
                n3289 = a3724;
            }
            if n3289 < 0 {
                let sv3749 = self.ast_checkpoint();
                let mut q3750: i32 = r3287;
                let sv3751 = self.ast_checkpoint();
                let sv3754 = self.ast_checkpoint();
                let sm3755 = self.ast_mode;
                self.ast_mode = false;
                let l3753 = self.r_TO(s, q3750);
                self.ast_mode = sm3755;
                self.ast_restore(sv3754);
                let t3752 = if l3753 >= 0 { q3750 } else { -1 };
                q3750 = t3752;
                if q3750 >= 0 {
                    let mut r3757: i32 = q3750;
                    let sa3761 = self.ast_checkpoint();
                    let mut k3758: i32 = 0;
                    loop {
                        let sv3760 = self.ast_checkpoint();
                        let n3759 = self.r_sa_word(s, r3757);
                        if n3759 < 0 || n3759 == r3757 { self.ast_restore(sv3760); break; }
                        r3757 = n3759; k3758 += 1;
                    }
                    if k3758 < 1 { self.ast_restore(sa3761); }
                    let t3756 = if k3758 >= 1 { r3757 } else { -1 };
                    q3750 = t3756;
                }
                if q3750 >= 0 {
                    let t3762 = self.r_SA(s, q3750);
                    q3750 = t3762;
                }
                if q3750 >= 0 {
                    let mut r3764: i32 = q3750;
                    let sv3767 = self.ast_checkpoint();
                    let n3766 = self.r_spaces(s, r3764);
                    if n3766 < 0 { self.ast_restore(sv3767); }
                    let t3763 = if n3766 >= 0 { n3766 } else { r3764 };
                    q3750 = t3763;
                }
                if q3750 >= 0 {
                    let sv3770 = self.ast_checkpoint();
                    let sm3771 = self.ast_mode;
                    self.ast_mode = false;
                    let l3769 = self.r_TO(s, q3750);
                    self.ast_mode = sm3771;
                    self.ast_restore(sv3770);
                    let t3768 = if l3769 >= 0 { q3750 } else { -1 };
                    q3750 = t3768;
                }
                if q3750 < 0 { self.ast_restore(sv3751); }
                let a3748 = q3750;
                if a3748 < 0 { self.ast_restore(sv3749); }
                n3289 = a3748;
            }
            if n3289 < 0 {
                let sv3773 = self.ast_checkpoint();
                let mut q3774: i32 = r3287;
                let sv3775 = self.ast_checkpoint();
                let sv3778 = self.ast_checkpoint();
                let sm3779 = self.ast_mode;
                self.ast_mode = false;
                let l3777 = self.r_SEI(s, q3774);
                self.ast_mode = sm3779;
                self.ast_restore(sv3778);
                let t3776 = if l3777 >= 0 { q3774 } else { -1 };
                q3774 = t3776;
                if q3774 >= 0 {
                    let mut r3781: i32 = q3774;
                    let sa3785 = self.ast_checkpoint();
                    let mut k3782: i32 = 0;
                    loop {
                        let sv3784 = self.ast_checkpoint();
                        let n3783 = self.r_sa_word(s, r3781);
                        if n3783 < 0 || n3783 == r3781 { self.ast_restore(sv3784); break; }
                        r3781 = n3783; k3782 += 1;
                    }
                    if k3782 < 1 { self.ast_restore(sa3785); }
                    let t3780 = if k3782 >= 1 { r3781 } else { -1 };
                    q3774 = t3780;
                }
                if q3774 >= 0 {
                    let t3786 = self.r_SA(s, q3774);
                    q3774 = t3786;
                }
                if q3774 >= 0 {
                    let mut r3788: i32 = q3774;
                    let sv3791 = self.ast_checkpoint();
                    let n3790 = self.r_spaces(s, r3788);
                    if n3790 < 0 { self.ast_restore(sv3791); }
                    let t3787 = if n3790 >= 0 { n3790 } else { r3788 };
                    q3774 = t3787;
                }
                if q3774 >= 0 {
                    let sv3794 = self.ast_checkpoint();
                    let sm3795 = self.ast_mode;
                    self.ast_mode = false;
                    let l3793 = self.r_SEI(s, q3774);
                    self.ast_mode = sm3795;
                    self.ast_restore(sv3794);
                    let t3792 = if l3793 >= 0 { q3774 } else { -1 };
                    q3774 = t3792;
                }
                if q3774 < 0 { self.ast_restore(sv3775); }
                let a3772 = q3774;
                if a3772 < 0 { self.ast_restore(sv3773); }
                n3289 = a3772;
            }
            if n3289 < 0 {
                let sv3797 = self.ast_checkpoint();
                let mut q3798: i32 = r3287;
                let sv3799 = self.ast_checkpoint();
                let sv3802 = self.ast_checkpoint();
                let sm3803 = self.ast_mode;
                self.ast_mode = false;
                let l3801 = self.r_LU(s, q3798);
                self.ast_mode = sm3803;
                self.ast_restore(sv3802);
                let t3800 = if l3801 >= 0 { q3798 } else { -1 };
                q3798 = t3800;
                if q3798 >= 0 {
                    let mut r3805: i32 = q3798;
                    let sa3809 = self.ast_checkpoint();
                    let mut k3806: i32 = 0;
                    loop {
                        let sv3808 = self.ast_checkpoint();
                        let n3807 = self.r_sa_word(s, r3805);
                        if n3807 < 0 || n3807 == r3805 { self.ast_restore(sv3808); break; }
                        r3805 = n3807; k3806 += 1;
                    }
                    if k3806 < 1 { self.ast_restore(sa3809); }
                    let t3804 = if k3806 >= 1 { r3805 } else { -1 };
                    q3798 = t3804;
                }
                if q3798 >= 0 {
                    let t3810 = self.r_SA(s, q3798);
                    q3798 = t3810;
                }
                if q3798 >= 0 {
                    let mut r3812: i32 = q3798;
                    let sv3815 = self.ast_checkpoint();
                    let n3814 = self.r_spaces(s, r3812);
                    if n3814 < 0 { self.ast_restore(sv3815); }
                    let t3811 = if n3814 >= 0 { n3814 } else { r3812 };
                    q3798 = t3811;
                }
                if q3798 >= 0 {
                    let sv3818 = self.ast_checkpoint();
                    let sm3819 = self.ast_mode;
                    self.ast_mode = false;
                    let l3817 = self.r_LU(s, q3798);
                    self.ast_mode = sm3819;
                    self.ast_restore(sv3818);
                    let t3816 = if l3817 >= 0 { q3798 } else { -1 };
                    q3798 = t3816;
                }
                if q3798 < 0 { self.ast_restore(sv3799); }
                let a3796 = q3798;
                if a3796 < 0 { self.ast_restore(sv3797); }
                n3289 = a3796;
            }
            if n3289 < 0 {
                let sv3821 = self.ast_checkpoint();
                let mut q3822: i32 = r3287;
                let sv3823 = self.ast_checkpoint();
                let sv3826 = self.ast_checkpoint();
                let sm3827 = self.ast_mode;
                self.ast_mode = false;
                let l3825 = self.r_ZO(s, q3822);
                self.ast_mode = sm3827;
                self.ast_restore(sv3826);
                let t3824 = if l3825 >= 0 { q3822 } else { -1 };
                q3822 = t3824;
                if q3822 >= 0 {
                    let mut r3829: i32 = q3822;
                    let sa3833 = self.ast_checkpoint();
                    let mut k3830: i32 = 0;
                    loop {
                        let sv3832 = self.ast_checkpoint();
                        let n3831 = self.r_sa_word(s, r3829);
                        if n3831 < 0 || n3831 == r3829 { self.ast_restore(sv3832); break; }
                        r3829 = n3831; k3830 += 1;
                    }
                    if k3830 < 1 { self.ast_restore(sa3833); }
                    let t3828 = if k3830 >= 1 { r3829 } else { -1 };
                    q3822 = t3828;
                }
                if q3822 >= 0 {
                    let t3834 = self.r_SA(s, q3822);
                    q3822 = t3834;
                }
                if q3822 >= 0 {
                    let mut r3836: i32 = q3822;
                    let sv3839 = self.ast_checkpoint();
                    let n3838 = self.r_spaces(s, r3836);
                    if n3838 < 0 { self.ast_restore(sv3839); }
                    let t3835 = if n3838 >= 0 { n3838 } else { r3836 };
                    q3822 = t3835;
                }
                if q3822 >= 0 {
                    let sv3842 = self.ast_checkpoint();
                    let sm3843 = self.ast_mode;
                    self.ast_mode = false;
                    let l3841 = self.r_ZO(s, q3822);
                    self.ast_mode = sm3843;
                    self.ast_restore(sv3842);
                    let t3840 = if l3841 >= 0 { q3822 } else { -1 };
                    q3822 = t3840;
                }
                if q3822 < 0 { self.ast_restore(sv3823); }
                let a3820 = q3822;
                if a3820 < 0 { self.ast_restore(sv3821); }
                n3289 = a3820;
            }
            if n3289 < 0 {
                let sv3845 = self.ast_checkpoint();
                let mut q3846: i32 = r3287;
                let sv3847 = self.ast_checkpoint();
                let sv3850 = self.ast_checkpoint();
                let sm3851 = self.ast_mode;
                self.ast_mode = false;
                let l3849 = self.r_ZOI(s, q3846);
                self.ast_mode = sm3851;
                self.ast_restore(sv3850);
                let t3848 = if l3849 >= 0 { q3846 } else { -1 };
                q3846 = t3848;
                if q3846 >= 0 {
                    let mut r3853: i32 = q3846;
                    let sa3857 = self.ast_checkpoint();
                    let mut k3854: i32 = 0;
                    loop {
                        let sv3856 = self.ast_checkpoint();
                        let n3855 = self.r_sa_word(s, r3853);
                        if n3855 < 0 || n3855 == r3853 { self.ast_restore(sv3856); break; }
                        r3853 = n3855; k3854 += 1;
                    }
                    if k3854 < 1 { self.ast_restore(sa3857); }
                    let t3852 = if k3854 >= 1 { r3853 } else { -1 };
                    q3846 = t3852;
                }
                if q3846 >= 0 {
                    let t3858 = self.r_SA(s, q3846);
                    q3846 = t3858;
                }
                if q3846 >= 0 {
                    let mut r3860: i32 = q3846;
                    let sv3863 = self.ast_checkpoint();
                    let n3862 = self.r_spaces(s, r3860);
                    if n3862 < 0 { self.ast_restore(sv3863); }
                    let t3859 = if n3862 >= 0 { n3862 } else { r3860 };
                    q3846 = t3859;
                }
                if q3846 >= 0 {
                    let sv3866 = self.ast_checkpoint();
                    let sm3867 = self.ast_mode;
                    self.ast_mode = false;
                    let l3865 = self.r_ZOI(s, q3846);
                    self.ast_mode = sm3867;
                    self.ast_restore(sv3866);
                    let t3864 = if l3865 >= 0 { q3846 } else { -1 };
                    q3846 = t3864;
                }
                if q3846 < 0 { self.ast_restore(sv3847); }
                let a3844 = q3846;
                if a3844 < 0 { self.ast_restore(sv3845); }
                n3289 = a3844;
            }
            if n3289 < 0 {
                let sv3869 = self.ast_checkpoint();
                let mut q3870: i32 = r3287;
                let sv3871 = self.ast_checkpoint();
                let sv3874 = self.ast_checkpoint();
                let sm3875 = self.ast_mode;
                self.ast_mode = false;
                let l3873 = self.r_LOhU(s, q3870);
                self.ast_mode = sm3875;
                self.ast_restore(sv3874);
                let t3872 = if l3873 >= 0 { q3870 } else { -1 };
                q3870 = t3872;
                if q3870 >= 0 {
                    let mut r3877: i32 = q3870;
                    let sa3881 = self.ast_checkpoint();
                    let mut k3878: i32 = 0;
                    loop {
                        let sv3880 = self.ast_checkpoint();
                        let n3879 = self.r_sa_word(s, r3877);
                        if n3879 < 0 || n3879 == r3877 { self.ast_restore(sv3880); break; }
                        r3877 = n3879; k3878 += 1;
                    }
                    if k3878 < 1 { self.ast_restore(sa3881); }
                    let t3876 = if k3878 >= 1 { r3877 } else { -1 };
                    q3870 = t3876;
                }
                if q3870 >= 0 {
                    let t3882 = self.r_SA(s, q3870);
                    q3870 = t3882;
                }
                if q3870 >= 0 {
                    let mut r3884: i32 = q3870;
                    let sv3887 = self.ast_checkpoint();
                    let n3886 = self.r_spaces(s, r3884);
                    if n3886 < 0 { self.ast_restore(sv3887); }
                    let t3883 = if n3886 >= 0 { n3886 } else { r3884 };
                    q3870 = t3883;
                }
                if q3870 >= 0 {
                    let sv3890 = self.ast_checkpoint();
                    let sm3891 = self.ast_mode;
                    self.ast_mode = false;
                    let l3889 = self.r_LOhU(s, q3870);
                    self.ast_mode = sm3891;
                    self.ast_restore(sv3890);
                    let t3888 = if l3889 >= 0 { q3870 } else { -1 };
                    q3870 = t3888;
                }
                if q3870 < 0 { self.ast_restore(sv3871); }
                let a3868 = q3870;
                if a3868 < 0 { self.ast_restore(sv3869); }
                n3289 = a3868;
            }
            if n3289 < 0 {
                let sv3893 = self.ast_checkpoint();
                let mut q3894: i32 = r3287;
                let sv3895 = self.ast_checkpoint();
                let sv3898 = self.ast_checkpoint();
                let sm3899 = self.ast_mode;
                self.ast_mode = false;
                let l3897 = self.r_COI(s, q3894);
                self.ast_mode = sm3899;
                self.ast_restore(sv3898);
                let t3896 = if l3897 >= 0 { q3894 } else { -1 };
                q3894 = t3896;
                if q3894 >= 0 {
                    let mut r3901: i32 = q3894;
                    let sa3905 = self.ast_checkpoint();
                    let mut k3902: i32 = 0;
                    loop {
                        let sv3904 = self.ast_checkpoint();
                        let n3903 = self.r_sa_word(s, r3901);
                        if n3903 < 0 || n3903 == r3901 { self.ast_restore(sv3904); break; }
                        r3901 = n3903; k3902 += 1;
                    }
                    if k3902 < 1 { self.ast_restore(sa3905); }
                    let t3900 = if k3902 >= 1 { r3901 } else { -1 };
                    q3894 = t3900;
                }
                if q3894 >= 0 {
                    let t3906 = self.r_SA(s, q3894);
                    q3894 = t3906;
                }
                if q3894 >= 0 {
                    let mut r3908: i32 = q3894;
                    let sv3911 = self.ast_checkpoint();
                    let n3910 = self.r_spaces(s, r3908);
                    if n3910 < 0 { self.ast_restore(sv3911); }
                    let t3907 = if n3910 >= 0 { n3910 } else { r3908 };
                    q3894 = t3907;
                }
                if q3894 >= 0 {
                    let sv3914 = self.ast_checkpoint();
                    let sm3915 = self.ast_mode;
                    self.ast_mode = false;
                    let l3913 = self.r_COI(s, q3894);
                    self.ast_mode = sm3915;
                    self.ast_restore(sv3914);
                    let t3912 = if l3913 >= 0 { q3894 } else { -1 };
                    q3894 = t3912;
                }
                if q3894 < 0 { self.ast_restore(sv3895); }
                let a3892 = q3894;
                if a3892 < 0 { self.ast_restore(sv3893); }
                n3289 = a3892;
            }
            if n3289 < 0 {
                let sv3917 = self.ast_checkpoint();
                let mut q3918: i32 = r3287;
                let sv3919 = self.ast_checkpoint();
                let sv3922 = self.ast_checkpoint();
                let sm3923 = self.ast_mode;
                self.ast_mode = false;
                let l3921 = self.r_PA(s, q3918);
                self.ast_mode = sm3923;
                self.ast_restore(sv3922);
                let t3920 = if l3921 >= 0 { q3918 } else { -1 };
                q3918 = t3920;
                if q3918 >= 0 {
                    let mut r3925: i32 = q3918;
                    let sa3929 = self.ast_checkpoint();
                    let mut k3926: i32 = 0;
                    loop {
                        let sv3928 = self.ast_checkpoint();
                        let n3927 = self.r_sa_word(s, r3925);
                        if n3927 < 0 || n3927 == r3925 { self.ast_restore(sv3928); break; }
                        r3925 = n3927; k3926 += 1;
                    }
                    if k3926 < 1 { self.ast_restore(sa3929); }
                    let t3924 = if k3926 >= 1 { r3925 } else { -1 };
                    q3918 = t3924;
                }
                if q3918 >= 0 {
                    let t3930 = self.r_SA(s, q3918);
                    q3918 = t3930;
                }
                if q3918 >= 0 {
                    let mut r3932: i32 = q3918;
                    let sv3935 = self.ast_checkpoint();
                    let n3934 = self.r_spaces(s, r3932);
                    if n3934 < 0 { self.ast_restore(sv3935); }
                    let t3931 = if n3934 >= 0 { n3934 } else { r3932 };
                    q3918 = t3931;
                }
                if q3918 >= 0 {
                    let sv3938 = self.ast_checkpoint();
                    let sm3939 = self.ast_mode;
                    self.ast_mode = false;
                    let l3937 = self.r_PA(s, q3918);
                    self.ast_mode = sm3939;
                    self.ast_restore(sv3938);
                    let t3936 = if l3937 >= 0 { q3918 } else { -1 };
                    q3918 = t3936;
                }
                if q3918 < 0 { self.ast_restore(sv3919); }
                let a3916 = q3918;
                if a3916 < 0 { self.ast_restore(sv3917); }
                n3289 = a3916;
            }
            if n3289 < 0 {
                let sv3941 = self.ast_checkpoint();
                let mut q3942: i32 = r3287;
                let sv3943 = self.ast_checkpoint();
                let sv3946 = self.ast_checkpoint();
                let sm3947 = self.ast_mode;
                self.ast_mode = false;
                let l3945 = self.r_LI(s, q3942);
                self.ast_mode = sm3947;
                self.ast_restore(sv3946);
                let t3944 = if l3945 >= 0 { q3942 } else { -1 };
                q3942 = t3944;
                if q3942 >= 0 {
                    let mut r3949: i32 = q3942;
                    let sa3953 = self.ast_checkpoint();
                    let mut k3950: i32 = 0;
                    loop {
                        let sv3952 = self.ast_checkpoint();
                        let n3951 = self.r_sa_word(s, r3949);
                        if n3951 < 0 || n3951 == r3949 { self.ast_restore(sv3952); break; }
                        r3949 = n3951; k3950 += 1;
                    }
                    if k3950 < 1 { self.ast_restore(sa3953); }
                    let t3948 = if k3950 >= 1 { r3949 } else { -1 };
                    q3942 = t3948;
                }
                if q3942 >= 0 {
                    let t3954 = self.r_SA(s, q3942);
                    q3942 = t3954;
                }
                if q3942 >= 0 {
                    let mut r3956: i32 = q3942;
                    let sv3959 = self.ast_checkpoint();
                    let n3958 = self.r_spaces(s, r3956);
                    if n3958 < 0 { self.ast_restore(sv3959); }
                    let t3955 = if n3958 >= 0 { n3958 } else { r3956 };
                    q3942 = t3955;
                }
                if q3942 >= 0 {
                    let sv3962 = self.ast_checkpoint();
                    let sm3963 = self.ast_mode;
                    self.ast_mode = false;
                    let l3961 = self.r_LI(s, q3942);
                    self.ast_mode = sm3963;
                    self.ast_restore(sv3962);
                    let t3960 = if l3961 >= 0 { q3942 } else { -1 };
                    q3942 = t3960;
                }
                if q3942 < 0 { self.ast_restore(sv3943); }
                let a3940 = q3942;
                if a3940 < 0 { self.ast_restore(sv3941); }
                n3289 = a3940;
            }
            if n3289 < 0 {
                let sv3965 = self.ast_checkpoint();
                let mut q3966: i32 = r3287;
                let sv3967 = self.ast_checkpoint();
                let sv3970 = self.ast_checkpoint();
                let sm3971 = self.ast_mode;
                self.ast_mode = false;
                let l3969 = self.r_PEhO(s, q3966);
                self.ast_mode = sm3971;
                self.ast_restore(sv3970);
                let t3968 = if l3969 >= 0 { q3966 } else { -1 };
                q3966 = t3968;
                if q3966 >= 0 {
                    let mut r3973: i32 = q3966;
                    let sa3977 = self.ast_checkpoint();
                    let mut k3974: i32 = 0;
                    loop {
                        let sv3976 = self.ast_checkpoint();
                        let n3975 = self.r_sa_word(s, r3973);
                        if n3975 < 0 || n3975 == r3973 { self.ast_restore(sv3976); break; }
                        r3973 = n3975; k3974 += 1;
                    }
                    if k3974 < 1 { self.ast_restore(sa3977); }
                    let t3972 = if k3974 >= 1 { r3973 } else { -1 };
                    q3966 = t3972;
                }
                if q3966 >= 0 {
                    let t3978 = self.r_SA(s, q3966);
                    q3966 = t3978;
                }
                if q3966 >= 0 {
                    let mut r3980: i32 = q3966;
                    let sv3983 = self.ast_checkpoint();
                    let n3982 = self.r_spaces(s, r3980);
                    if n3982 < 0 { self.ast_restore(sv3983); }
                    let t3979 = if n3982 >= 0 { n3982 } else { r3980 };
                    q3966 = t3979;
                }
                if q3966 >= 0 {
                    let sv3986 = self.ast_checkpoint();
                    let sm3987 = self.ast_mode;
                    self.ast_mode = false;
                    let l3985 = self.r_PEhO(s, q3966);
                    self.ast_mode = sm3987;
                    self.ast_restore(sv3986);
                    let t3984 = if l3985 >= 0 { q3966 } else { -1 };
                    q3966 = t3984;
                }
                if q3966 < 0 { self.ast_restore(sv3967); }
                let a3964 = q3966;
                if a3964 < 0 { self.ast_restore(sv3965); }
                n3289 = a3964;
            }
            if n3289 < 0 {
                let sv3989 = self.ast_checkpoint();
                let mut q3990: i32 = r3287;
                let sv3991 = self.ast_checkpoint();
                let sv3994 = self.ast_checkpoint();
                let sm3995 = self.ast_mode;
                self.ast_mode = false;
                let l3993 = self.r_VEI(s, q3990);
                self.ast_mode = sm3995;
                self.ast_restore(sv3994);
                let t3992 = if l3993 >= 0 { q3990 } else { -1 };
                q3990 = t3992;
                if q3990 >= 0 {
                    let mut r3997: i32 = q3990;
                    let sa4001 = self.ast_checkpoint();
                    let mut k3998: i32 = 0;
                    loop {
                        let sv4000 = self.ast_checkpoint();
                        let n3999 = self.r_sa_word(s, r3997);
                        if n3999 < 0 || n3999 == r3997 { self.ast_restore(sv4000); break; }
                        r3997 = n3999; k3998 += 1;
                    }
                    if k3998 < 1 { self.ast_restore(sa4001); }
                    let t3996 = if k3998 >= 1 { r3997 } else { -1 };
                    q3990 = t3996;
                }
                if q3990 >= 0 {
                    let t4002 = self.r_SA(s, q3990);
                    q3990 = t4002;
                }
                if q3990 >= 0 {
                    let mut r4004: i32 = q3990;
                    let sv4007 = self.ast_checkpoint();
                    let n4006 = self.r_spaces(s, r4004);
                    if n4006 < 0 { self.ast_restore(sv4007); }
                    let t4003 = if n4006 >= 0 { n4006 } else { r4004 };
                    q3990 = t4003;
                }
                if q3990 >= 0 {
                    let sv4010 = self.ast_checkpoint();
                    let sm4011 = self.ast_mode;
                    self.ast_mode = false;
                    let l4009 = self.r_VEI(s, q3990);
                    self.ast_mode = sm4011;
                    self.ast_restore(sv4010);
                    let t4008 = if l4009 >= 0 { q3990 } else { -1 };
                    q3990 = t4008;
                }
                if q3990 < 0 { self.ast_restore(sv3991); }
                let a3988 = q3990;
                if a3988 < 0 { self.ast_restore(sv3989); }
                n3289 = a3988;
            }
            if n3289 < 0 {
                let sv4013 = self.ast_checkpoint();
                let mut q4014: i32 = r3287;
                let sv4015 = self.ast_checkpoint();
                let sv4018 = self.ast_checkpoint();
                let sm4019 = self.ast_mode;
                self.ast_mode = false;
                let l4017 = self.r_NUhI(s, q4014);
                self.ast_mode = sm4019;
                self.ast_restore(sv4018);
                let t4016 = if l4017 >= 0 { q4014 } else { -1 };
                q4014 = t4016;
                if q4014 >= 0 {
                    let mut r4021: i32 = q4014;
                    let sa4025 = self.ast_checkpoint();
                    let mut k4022: i32 = 0;
                    loop {
                        let sv4024 = self.ast_checkpoint();
                        let n4023 = self.r_sa_word(s, r4021);
                        if n4023 < 0 || n4023 == r4021 { self.ast_restore(sv4024); break; }
                        r4021 = n4023; k4022 += 1;
                    }
                    if k4022 < 1 { self.ast_restore(sa4025); }
                    let t4020 = if k4022 >= 1 { r4021 } else { -1 };
                    q4014 = t4020;
                }
                if q4014 >= 0 {
                    let t4026 = self.r_SA(s, q4014);
                    q4014 = t4026;
                }
                if q4014 >= 0 {
                    let mut r4028: i32 = q4014;
                    let sv4031 = self.ast_checkpoint();
                    let n4030 = self.r_spaces(s, r4028);
                    if n4030 < 0 { self.ast_restore(sv4031); }
                    let t4027 = if n4030 >= 0 { n4030 } else { r4028 };
                    q4014 = t4027;
                }
                if q4014 >= 0 {
                    let sv4034 = self.ast_checkpoint();
                    let sm4035 = self.ast_mode;
                    self.ast_mode = false;
                    let l4033 = self.r_NUhI(s, q4014);
                    self.ast_mode = sm4035;
                    self.ast_restore(sv4034);
                    let t4032 = if l4033 >= 0 { q4014 } else { -1 };
                    q4014 = t4032;
                }
                if q4014 < 0 { self.ast_restore(sv4015); }
                let a4012 = q4014;
                if a4012 < 0 { self.ast_restore(sv4013); }
                n3289 = a4012;
            }
            if n3289 < 0 {
                let sv4037 = self.ast_checkpoint();
                let mut q4038: i32 = r3287;
                let sv4039 = self.ast_checkpoint();
                let sv4042 = self.ast_checkpoint();
                let sm4043 = self.ast_mode;
                self.ast_mode = false;
                let l4041 = self.r_FIhO(s, q4038);
                self.ast_mode = sm4043;
                self.ast_restore(sv4042);
                let t4040 = if l4041 >= 0 { q4038 } else { -1 };
                q4038 = t4040;
                if q4038 >= 0 {
                    let mut r4045: i32 = q4038;
                    let sa4049 = self.ast_checkpoint();
                    let mut k4046: i32 = 0;
                    loop {
                        let sv4048 = self.ast_checkpoint();
                        let n4047 = self.r_sa_word(s, r4045);
                        if n4047 < 0 || n4047 == r4045 { self.ast_restore(sv4048); break; }
                        r4045 = n4047; k4046 += 1;
                    }
                    if k4046 < 1 { self.ast_restore(sa4049); }
                    let t4044 = if k4046 >= 1 { r4045 } else { -1 };
                    q4038 = t4044;
                }
                if q4038 >= 0 {
                    let t4050 = self.r_SA(s, q4038);
                    q4038 = t4050;
                }
                if q4038 >= 0 {
                    let mut r4052: i32 = q4038;
                    let sv4055 = self.ast_checkpoint();
                    let n4054 = self.r_spaces(s, r4052);
                    if n4054 < 0 { self.ast_restore(sv4055); }
                    let t4051 = if n4054 >= 0 { n4054 } else { r4052 };
                    q4038 = t4051;
                }
                if q4038 >= 0 {
                    let sv4058 = self.ast_checkpoint();
                    let sm4059 = self.ast_mode;
                    self.ast_mode = false;
                    let l4057 = self.r_FIhO(s, q4038);
                    self.ast_mode = sm4059;
                    self.ast_restore(sv4058);
                    let t4056 = if l4057 >= 0 { q4038 } else { -1 };
                    q4038 = t4056;
                }
                if q4038 < 0 { self.ast_restore(sv4039); }
                let a4036 = q4038;
                if a4036 < 0 { self.ast_restore(sv4037); }
                n3289 = a4036;
            }
            if n3289 < 0 {
                let sv4061 = self.ast_checkpoint();
                let mut q4062: i32 = r3287;
                let sv4063 = self.ast_checkpoint();
                let sv4066 = self.ast_checkpoint();
                let sm4067 = self.ast_mode;
                self.ast_mode = false;
                let l4065 = self.r_TUhE(s, q4062);
                self.ast_mode = sm4067;
                self.ast_restore(sv4066);
                let t4064 = if l4065 >= 0 { q4062 } else { -1 };
                q4062 = t4064;
                if q4062 >= 0 {
                    let mut r4069: i32 = q4062;
                    let sa4073 = self.ast_checkpoint();
                    let mut k4070: i32 = 0;
                    loop {
                        let sv4072 = self.ast_checkpoint();
                        let n4071 = self.r_sa_word(s, r4069);
                        if n4071 < 0 || n4071 == r4069 { self.ast_restore(sv4072); break; }
                        r4069 = n4071; k4070 += 1;
                    }
                    if k4070 < 1 { self.ast_restore(sa4073); }
                    let t4068 = if k4070 >= 1 { r4069 } else { -1 };
                    q4062 = t4068;
                }
                if q4062 >= 0 {
                    let t4074 = self.r_SA(s, q4062);
                    q4062 = t4074;
                }
                if q4062 >= 0 {
                    let mut r4076: i32 = q4062;
                    let sv4079 = self.ast_checkpoint();
                    let n4078 = self.r_spaces(s, r4076);
                    if n4078 < 0 { self.ast_restore(sv4079); }
                    let t4075 = if n4078 >= 0 { n4078 } else { r4076 };
                    q4062 = t4075;
                }
                if q4062 >= 0 {
                    let sv4082 = self.ast_checkpoint();
                    let sm4083 = self.ast_mode;
                    self.ast_mode = false;
                    let l4081 = self.r_TUhE(s, q4062);
                    self.ast_mode = sm4083;
                    self.ast_restore(sv4082);
                    let t4080 = if l4081 >= 0 { q4062 } else { -1 };
                    q4062 = t4080;
                }
                if q4062 < 0 { self.ast_restore(sv4063); }
                let a4060 = q4062;
                if a4060 < 0 { self.ast_restore(sv4061); }
                n3289 = a4060;
            }
            if n3289 < 0 || n3289 == r3287 { self.ast_restore(sv3290); break; }
            r3287 = n3289; k3288 += 1;
        }
        if k3288 < 1 { self.ast_restore(sa3291); }
        let res = if k3288 >= 1 { r3287 } else { -1 };
        if self.ast_mode {
            if res >= 0 { self.ast_push_exit(160, res); } else { self.ast_restore(ast_mark); }
        }
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline]
    fn r_si_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if !self.enter_recursive_rule() { return -1; }
        let res = self.r_si_clause_impl(s, pos);
        self.recursion_depth -= 1;
        res
    }
    fn r_si_clause_impl(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_si { return -1; }
        let memo_idx = Self::memo_idx(pos, 236);
        let memo_key = self.memo_key(pos, 236);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let ast_mark = self.ast_checkpoint();
        if self.ast_mode { self.ast_push_enter(163, pos); }
        let mut r4084: i32 = pos;
        let sa4088 = self.ast_checkpoint();
        let mut k4085: i32 = 0;
        loop {
            let sv4087 = self.ast_checkpoint();
            let mut q4089: i32 = r4084;
            let sv4090 = self.ast_checkpoint();
            let t4091 = self.r_erasable_clause(s, q4089);
            q4089 = t4091;
            if q4089 >= 0 {
                let mut r4093: i32 = q4089;
                let sv4096 = self.ast_checkpoint();
                let n4095 = self.r_si_clause(s, r4093);
                if n4095 < 0 { self.ast_restore(sv4096); }
                let t4092 = if n4095 >= 0 { n4095 } else { r4093 };
                q4089 = t4092;
            }
            if q4089 >= 0 {
                let t4097 = self.r_SI(s, q4089);
                q4089 = t4097;
            }
            if q4089 >= 0 {
                let mut r4099: i32 = q4089;
                let sv4102 = self.ast_checkpoint();
                let n4101 = self.r_spaces(s, r4099);
                if n4101 < 0 { self.ast_restore(sv4102); }
                let t4098 = if n4101 >= 0 { n4101 } else { r4099 };
                q4089 = t4098;
            }
            if q4089 < 0 { self.ast_restore(sv4090); }
            let n4086 = q4089;
            if n4086 < 0 || n4086 == r4084 { self.ast_restore(sv4087); break; }
            r4084 = n4086; k4085 += 1;
        }
        if k4085 < 1 { self.ast_restore(sa4088); }
        let res = if k4085 >= 1 { r4084 } else { -1 };
        if self.ast_mode {
            if res >= 0 { self.ast_push_exit(163, res); } else { self.ast_restore(ast_mark); }
        }
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    fn r_erasable_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 156);
        let memo_key = self.memo_key(pos, 156);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q4103: i32 = pos;
        let sv4104 = self.ast_checkpoint();
        let sv4107 = self.ast_checkpoint();
        let sm4108 = self.ast_mode;
        self.ast_mode = false;
        let l4106 = self.r_SI(s, q4103);
        self.ast_mode = sm4108;
        self.ast_restore(sv4107);
        let t4105 = if l4106 < 0 { q4103 } else { -1 };
        q4103 = t4105;
        if q4103 >= 0 {
            let sv4111 = self.ast_checkpoint();
            let sm4112 = self.ast_mode;
            self.ast_mode = false;
            let l4110 = self.r_SU(s, q4103);
            self.ast_mode = sm4112;
            self.ast_restore(sv4111);
            let t4109 = if l4110 < 0 { q4103 } else { -1 };
            q4103 = t4109;
        }
        if q4103 >= 0 {
            let mut t4113: i32 = -1;
            let sv4115 = self.ast_checkpoint();
            let mut q4116: i32 = q4103;
            let sv4117 = self.ast_checkpoint();
            let t4118 = self.r_ZO(s, q4116);
            q4116 = t4118;
            if q4116 >= 0 {
                let mut r4120: i32 = q4116;
                let sv4123 = self.ast_checkpoint();
                let n4122 = self.r_initial_spaces(s, r4120);
                if n4122 < 0 { self.ast_restore(sv4123); }
                let t4119 = if n4122 >= 0 { n4122 } else { r4120 };
                q4116 = t4119;
            }
            if q4116 >= 0 {
                let t4124 = self.r_any_word(s, q4116);
                q4116 = t4124;
            }
            if q4116 < 0 { self.ast_restore(sv4117); }
            let a4114 = q4116;
            if a4114 < 0 { self.ast_restore(sv4115); }
            t4113 = a4114;
            if t4113 < 0 {
                let sv4126 = self.ast_checkpoint();
                let mut q4127: i32 = q4103;
                let sv4128 = self.ast_checkpoint();
                let t4129 = self.r_ZOI(s, q4127);
                q4127 = t4129;
                if q4127 >= 0 {
                    let mut r4131: i32 = q4127;
                    let sv4134 = self.ast_checkpoint();
                    let n4133 = self.r_spaces(s, r4131);
                    if n4133 < 0 { self.ast_restore(sv4134); }
                    let t4130 = if n4133 >= 0 { n4133 } else { r4131 };
                    q4127 = t4130;
                }
                let mut zoi_delim: &[u8] = &[];
                if q4127 >= 0 {
                    let (t4135, delim) = self.r_zoi_open(s, q4127);
                    zoi_delim = delim;
                    q4127 = t4135;
                }
                if q4127 >= 0 {
                    let mut r4137: i32 = q4127;
                    let sa4141 = self.ast_checkpoint();
                    let mut k4138: i32 = 0;
                    loop {
                        let sv4140 = self.ast_checkpoint();
                        let n4139 = self.r_zoi_word(s, r4137, zoi_delim);
                        if n4139 < 0 || n4139 == r4137 { self.ast_restore(sv4140); break; }
                        r4137 = n4139; k4138 += 1;
                    }
                    let t4136 = r4137;
                    q4127 = t4136;
                }
                if q4127 >= 0 {
                    let t4142 = self.r_zoi_close(s, q4127, zoi_delim);
                    q4127 = t4142;
                }
                if q4127 < 0 { self.ast_restore(sv4128); }
                let a4125 = q4127;
                if a4125 < 0 { self.ast_restore(sv4126); }
                t4113 = a4125;
            }
            if t4113 < 0 {
                let sv4144 = self.ast_checkpoint();
                let mut q4145: i32 = q4103;
                let sv4146 = self.ast_checkpoint();
                let t4147 = self.r_LOhU(s, q4145);
                q4145 = t4147;
                if q4145 >= 0 {
                    let mut r4149: i32 = q4145;
                    let sv4152 = self.ast_checkpoint();
                    let n4151 = self.r_spaces(s, r4149);
                    if n4151 < 0 { self.ast_restore(sv4152); }
                    let t4148 = if n4151 >= 0 { n4151 } else { r4149 };
                    q4145 = t4148;
                }
                if q4145 >= 0 {
                    let mut r4154: i32 = q4145;
                    let sa4158 = self.ast_checkpoint();
                    let mut k4155: i32 = 0;
                    loop {
                        let sv4157 = self.ast_checkpoint();
                        let mut q4159: i32 = r4154;
                        let sv4160 = self.ast_checkpoint();
                        let sv4163 = self.ast_checkpoint();
                        let sm4164 = self.ast_mode;
                        self.ast_mode = false;
                        let l4162 = self.r_LEhU(s, q4159);
                        self.ast_mode = sm4164;
                        self.ast_restore(sv4163);
                        let t4161 = if l4162 < 0 { q4159 } else { -1 };
                        q4159 = t4161;
                        if q4159 >= 0 {
                            let t4165 = self.r_any_word(s, q4159);
                            q4159 = t4165;
                        }
                        if q4159 < 0 { self.ast_restore(sv4160); }
                        let n4156 = q4159;
                        if n4156 < 0 || n4156 == r4154 { self.ast_restore(sv4157); break; }
                        r4154 = n4156; k4155 += 1;
                    }
                    let t4153 = r4154;
                    q4145 = t4153;
                }
                if q4145 >= 0 {
                    let t4166 = self.r_LEhU(s, q4145);
                    q4145 = t4166;
                }
                if q4145 >= 0 {
                    let mut r4168: i32 = q4145;
                    let sv4171 = self.ast_checkpoint();
                    let n4170 = self.r_spaces(s, r4168);
                    if n4170 < 0 { self.ast_restore(sv4171); }
                    let t4167 = if n4170 >= 0 { n4170 } else { r4168 };
                    q4145 = t4167;
                }
                if q4145 < 0 { self.ast_restore(sv4146); }
                let a4143 = q4145;
                if a4143 < 0 { self.ast_restore(sv4144); }
                t4113 = a4143;
            }
            if t4113 < 0 {
                let sv4173 = self.ast_checkpoint();
                let a4172 = self.r_zei_clause(s, q4103);
                if a4172 < 0 { self.ast_restore(sv4173); }
                t4113 = a4172;
            }
            if t4113 < 0 {
                let sv4175 = self.ast_checkpoint();
                let a4174 = self.r_bu_clause(s, q4103);
                if a4174 < 0 { self.ast_restore(sv4175); }
                t4113 = a4174;
            }
            if t4113 < 0 {
                let sv4177 = self.ast_checkpoint();
                let mut q4178: i32 = q4103;
                let sv4179 = self.ast_checkpoint();
                let sv4182 = self.ast_checkpoint();
                let sm4183 = self.ast_mode;
                self.ast_mode = false;
                let l4181 = self.r_ZO(s, q4178);
                self.ast_mode = sm4183;
                self.ast_restore(sv4182);
                let t4180 = if l4181 < 0 { q4178 } else { -1 };
                q4178 = t4180;
                if q4178 >= 0 {
                    let sv4186 = self.ast_checkpoint();
                    let sm4187 = self.ast_mode;
                    self.ast_mode = false;
                    let l4185 = self.r_ZOI(s, q4178);
                    self.ast_mode = sm4187;
                    self.ast_restore(sv4186);
                    let t4184 = if l4185 < 0 { q4178 } else { -1 };
                    q4178 = t4184;
                }
                if q4178 >= 0 {
                    let sv4190 = self.ast_checkpoint();
                    let sm4191 = self.ast_mode;
                    self.ast_mode = false;
                    let l4189 = self.r_LOhU(s, q4178);
                    self.ast_mode = sm4191;
                    self.ast_restore(sv4190);
                    let t4188 = if l4189 < 0 { q4178 } else { -1 };
                    q4178 = t4188;
                }
                if q4178 >= 0 {
                    let t4192 = self.r_any_word(s, q4178);
                    q4178 = t4192;
                }
                if q4178 < 0 { self.ast_restore(sv4179); }
                let a4176 = q4178;
                if a4176 < 0 { self.ast_restore(sv4177); }
                t4113 = a4176;
            }
            q4103 = t4113;
        }
        if q4103 < 0 { self.ast_restore(sv4104); }
        let res = q4103;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    fn r_faho_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 157);
        let memo_key = self.memo_key(pos, 157);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut r4193: i32 = pos;
        let sv4196 = self.ast_checkpoint();
        let mut q4197: i32 = r4193;
        let sv4198 = self.ast_checkpoint();
        let t4199 = self.r_FAhO_clause(s, q4197);
        q4197 = t4199;
        if q4197 >= 0 {
            let mut r4201: i32 = q4197;
            let sa4205 = self.ast_checkpoint();
            let mut k4202: i32 = 0;
            loop {
                let sv4204 = self.ast_checkpoint();
                let mut q4206: i32 = r4201;
                let sv4207 = self.ast_checkpoint();
                let sv4210 = self.ast_checkpoint();
                let sm4211 = self.ast_mode;
                self.ast_mode = false;
                let l4209 = self.r_EOF(s, q4206);
                self.ast_mode = sm4211;
                self.ast_restore(sv4210);
                let t4208 = if l4209 < 0 { q4206 } else { -1 };
                q4206 = t4208;
                if q4206 >= 0 {
                    let t4212: i32 = if (q4206 as usize) < s.len() { q4206 + 1 } else { -1 };
                    q4206 = t4212;
                }
                if q4206 < 0 { self.ast_restore(sv4207); }
                let n4203 = q4206;
                if n4203 < 0 || n4203 == r4201 { self.ast_restore(sv4204); break; }
                r4201 = n4203; k4202 += 1;
            }
            let t4200 = r4201;
            q4197 = t4200;
        }
        if q4197 < 0 { self.ast_restore(sv4198); }
        let n4195 = q4197;
        if n4195 < 0 { self.ast_restore(sv4196); }
        let res = if n4195 >= 0 { n4195 } else { r4193 };
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    fn r_lojban_word(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 194);
        let memo_key = self.memo_key(pos, 194);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut res: i32 = -1;
        let sv4214 = self.ast_checkpoint();
        let a4213 = self.r_CMEVLA(s, pos);
        if a4213 < 0 { self.ast_restore(sv4214); }
        res = a4213;
        if res < 0 {
            let sv4216 = self.ast_checkpoint();
            let a4215 = self.r_CMAVO(s, pos);
            if a4215 < 0 { self.ast_restore(sv4216); }
            res = a4215;
        }
        if res < 0 {
            let sv4218 = self.ast_checkpoint();
            let a4217 = self.r_BRIVLA(s, pos);
            if a4217 < 0 { self.ast_restore(sv4218); }
            res = a4217;
        }
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    // Atomic lexical AST nodes: recognize with recording disabled (memoization
    // remains available), then emit exactly one enter/exit pair in the caller's
    // mode. Internal lexical matches and lookahead must not become children.
    fn r_any_word(&mut self, s: &[u8], pos: i32) -> i32 {
        let record = self.ast_mode;
        self.ast_mode = false;
        let res = self.r_any_word_recognize(s, pos);
        self.ast_mode = record;
        if record && res >= 0 { self.ast_push_leaf(126, pos, res); }
        res
    }
    fn r_any_word_recognize(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 135);
        let memo_key = self.memo_key(pos, 135);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q4219: i32 = pos;
        let sv4220 = self.ast_checkpoint();
        let mut t4221 = self.r_lojban_word(s, q4219);
        if t4221 < 0 {
            self.ast_restore(sv4220);
            // any_word <- (lojban_word / y+ &pause) spaces?
            let mut end = q4219;
            loop {
                let next = self.r_y(s, end);
                if next <= end { break; }
                end = next;
            }
            if end > q4219 && self.r_pause(s, end) >= 0 {
                t4221 = end;
            }
        }
        q4219 = t4221;
        if q4219 >= 0 {
            let mut r4223: i32 = q4219;
            let sv4226 = self.ast_checkpoint();
            let n4225 = self.r_spaces(s, r4223);
            if n4225 < 0 { self.ast_restore(sv4226); }
            let t4222 = if n4225 >= 0 { n4225 } else { r4223 };
            q4219 = t4222;
        }
        if q4219 < 0 { self.ast_restore(sv4220); }
        let res = q4219;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    fn r_CMENE_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 21);
        let memo_key = self.memo_key(pos, 21);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let res = self.r_CMEVLA_clause(s, pos);
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    fn r_CMEVLA_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 23);
        let memo_key = self.memo_key(pos, 23);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q4227: i32 = pos;
        let sv4228 = self.ast_checkpoint();
        let t4229 = self.r_pre_clause(s, q4227);
        q4227 = t4229;
        if q4227 >= 0 {
            let t4230 = self.r_CMEVLA(s, q4227);
            q4227 = t4230;
        }
        if q4227 >= 0 {
            let t4231 = self.r_post_clause(s, q4227);
            q4227 = t4231;
        }
        if q4227 < 0 { self.ast_restore(sv4228); }
        let res = q4227;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    fn r_CMEVLA(&mut self, s: &[u8], pos: i32) -> i32 {
        let record = self.ast_mode;
        self.ast_mode = false;
        let res = self.r_CMEVLA_recognize(s, pos);
        self.ast_mode = record;
        if record && res >= 0 { self.ast_push_leaf(16, pos, res); }
        res
    }
    fn r_CMEVLA_recognize(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 22);
        let memo_key = self.memo_key(pos, 22);
        if let Some(v) = self.memo_get_pure(memo_idx, memo_key) { return v; }
        let res = self.r_cmevla(s, pos);
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    fn r_cmevla(&mut self, s: &[u8], pos: i32) -> i32 {
        // 高速プリチェック: cmevla は必ず「子音 + pause」で終わる。
        // 次の空白文字(またはEOF)の直前(空白前のカンマを除外)が子音でなければ絶対に不成立。
        let start = pos as usize;
        let len = s.len();
        if start >= len { return -1; }
        let mut scan = start;
        while scan < len && (CHAR_FLAGS[s[scan] as usize] & F_SPACE) == 0 {
            scan += 1;
        }
        let mut last = scan;
        if scan < len {
            while last > start && s[last - 1] == b',' {
                last -= 1;
            }
        }
        if last == start || (CHAR_FLAGS[s[last - 1] as usize] & F_CONS) == 0 {
            return -1;
        }
        if self.r_h(s, pos) >= 0 { return -1; }
        if self.r_cmevla_forbidden(s, pos) >= 0 { return -1; }
        let mut cur = pos;
        loop {
            let n = self.r_cmevla_char(s, cur);
            if n <= cur { break; }
            cur = n;
        }
        let c = self.r_consonant(s, cur);
        if c >= 0 && self.r_pause(s, c) >= 0 {
            if c > self.max_pos { self.max_pos = c; }
            c
        } else {
            -1
        }
    }
    #[inline(always)]
    fn r_cmevla_char(&mut self, s: &[u8], pos: i32) -> i32 {
        let n = self.r_nucleus(s, pos);
        let a = if n >= 0 { n } else { self.r_h(s, pos) };
        if a >= 0 {
            if self.r_cmevla_forbidden(s, a) < 0 { return a; }
        }
        let g = self.r_glide(s, pos);
        if g >= 0 { return g; }
        let c = self.r_consonant(s, pos);
        if c >= 0 && self.r_pause(s, c) < 0 { return c; }
        -1
    }
    #[inline(always)]
    fn r_cmevla_forbidden(&mut self, s: &[u8], pos: i32) -> i32 {
        let p = pos as usize;
        let len = s.len();
        if p + 1 >= len { return -1; }
        let c0 = s[p] | 32;
        if c0 == b'l' && (s[p + 1] | 32) == b'a' {
            let end = if p + 2 < len && (s[p + 2] | 32) == b'i' { pos + 3 } else { pos + 2 };
            return if self.r_nucleus(s, end) < 0 { end } else { -1 };
        }
        if c0 == b'd' && p + 2 < len && (s[p + 1] | 32) == b'o' && (s[p + 2] | 32) == b'i' {
            return if self.r_nucleus(s, pos + 3) < 0 { pos + 3 } else { -1 };
        }
        -1
    }
    fn r_BRIVLA_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 11);
        let memo_key = self.memo_key(pos, 11);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q4304: i32 = pos;
        let sv4305 = self.ast_checkpoint();
        let t4306 = self.r_pre_clause(s, q4304);
        q4304 = t4306;
        if q4304 >= 0 {
            let mut t4307: i32 = -1;
            let sv4309 = self.ast_checkpoint();
            let a4308 = self.r_zei_clause(s, q4304);
            if a4308 < 0 { self.ast_restore(sv4309); }
            t4307 = a4308;
            if t4307 < 0 {
                let sv4311 = self.ast_checkpoint();
                let a4310 = self.r_BRIVLA(s, q4304);
                if a4310 < 0 { self.ast_restore(sv4311); }
                t4307 = a4310;
            }
            q4304 = t4307;
        }
        if q4304 >= 0 {
            let t4312 = self.r_post_clause(s, q4304);
            q4304 = t4312;
        }
        if q4304 < 0 { self.ast_restore(sv4305); }
        let res = q4304;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    fn r_zei_tail(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 300);
        let memo_key = self.memo_key(pos, 300);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut r4313: i32 = pos;
        let sa4317 = self.ast_checkpoint();
        let mut k4314: i32 = 0;
        loop {
            let sv4316 = self.ast_checkpoint();
            let mut q4318: i32 = r4313;
            let sv4319 = self.ast_checkpoint();
            let t4320 = self.r_ZEI(s, q4318);
            q4318 = t4320;
            if q4318 >= 0 {
                let mut r4322: i32 = q4318;
                let sv4325 = self.ast_checkpoint();
                let n4324 = self.r_spaces(s, r4322);
                if n4324 < 0 { self.ast_restore(sv4325); }
                let t4321 = if n4324 >= 0 { n4324 } else { r4322 };
                q4318 = t4321;
            }
            if q4318 >= 0 {
                let mut q4327: i32 = q4318;
                let sv4328 = self.ast_checkpoint();
                let sv4331 = self.ast_checkpoint();
                let sm4332 = self.ast_mode;
                self.ast_mode = false;
                let l4330 = self.r_ZEI(s, q4327);
                self.ast_mode = sm4332;
                self.ast_restore(sv4331);
                let t4329 = if l4330 < 0 { q4327 } else { -1 };
                q4327 = t4329;
                if q4327 >= 0 {
                    let sv4335 = self.ast_checkpoint();
                    let sm4336 = self.ast_mode;
                    self.ast_mode = false;
                    let l4334 = self.r_BU(s, q4327);
                    self.ast_mode = sm4336;
                    self.ast_restore(sv4335);
                    let t4333 = if l4334 < 0 { q4327 } else { -1 };
                    q4327 = t4333;
                }
                if q4327 >= 0 {
                    let t4337 = self.r_any_word(s, q4327);
                    q4327 = t4337;
                }
                if q4327 < 0 { self.ast_restore(sv4328); }
                let t4326 = q4327;
                q4318 = t4326;
            }
            if q4318 < 0 { self.ast_restore(sv4319); }
            let n4315 = q4318;
            if n4315 < 0 || n4315 == r4313 { self.ast_restore(sv4316); break; }
            r4313 = n4315; k4314 += 1;
        }
        if k4314 < 1 { self.ast_restore(sa4317); }
        let res = if k4314 >= 1 { r4313 } else { -1 };
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    fn r_bu_tail(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 143);
        let memo_key = self.memo_key(pos, 143);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut r4338: i32 = pos;
        let sa4342 = self.ast_checkpoint();
        let mut k4339: i32 = 0;
        loop {
            let sv4341 = self.ast_checkpoint();
            let mut q4343: i32 = r4338;
            let sv4344 = self.ast_checkpoint();
            let t4345 = self.r_BU(s, q4343);
            q4343 = t4345;
            if q4343 >= 0 {
                let mut r4347: i32 = q4343;
                let sv4350 = self.ast_checkpoint();
                let n4349 = self.r_spaces(s, r4347);
                if n4349 < 0 { self.ast_restore(sv4350); }
                let t4346 = if n4349 >= 0 { n4349 } else { r4347 };
                q4343 = t4346;
            }
            if q4343 < 0 { self.ast_restore(sv4344); }
            let n4340 = q4343;
            if n4340 < 0 || n4340 == r4338 { self.ast_restore(sv4341); break; }
            r4338 = n4340; k4339 += 1;
        }
        if k4339 < 1 { self.ast_restore(sa4342); }
        let res = if k4339 >= 1 { r4338 } else { -1 };
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_zei_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_zei { return -1; }
        self.r_zei_clause_slow(s, pos)
    }
    #[inline(never)]
    fn r_zei_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 299);
        let memo_key = self.memo_key(pos, 299);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let ast_mark = self.ast_checkpoint();
        if self.ast_mode { self.ast_push_enter(183, pos); }
        let mut q4351: i32 = pos;
        let sv4352 = self.ast_checkpoint();
        let mut q4354: i32 = q4351;
        let sv4355 = self.ast_checkpoint();
        let sv4358 = self.ast_checkpoint();
        let sm4359 = self.ast_mode;
        self.ast_mode = false;
        let l4357 = self.r_ZEI(s, q4354);
        self.ast_mode = sm4359;
        self.ast_restore(sv4358);
        let t4356 = if l4357 < 0 { q4354 } else { -1 };
        q4354 = t4356;
        if q4354 >= 0 {
            let sv4362 = self.ast_checkpoint();
            let sm4363 = self.ast_mode;
            self.ast_mode = false;
            let l4361 = self.r_BU(s, q4354);
            self.ast_mode = sm4363;
            self.ast_restore(sv4362);
            let t4360 = if l4361 < 0 { q4354 } else { -1 };
            q4354 = t4360;
        }
        if q4354 >= 0 {
            let t4364 = self.r_any_word(s, q4354);
            q4354 = t4364;
        }
        if q4354 < 0 { self.ast_restore(sv4355); }
        let t4353 = q4354;
        q4351 = t4353;
        if q4351 >= 0 {
            let mut r4366: i32 = q4351;
            let sv4369 = self.ast_checkpoint();
            let n4368 = self.r_bu_tail(s, r4366);
            if n4368 < 0 { self.ast_restore(sv4369); }
            let t4365 = if n4368 >= 0 { n4368 } else { r4366 };
            q4351 = t4365;
        }
        if q4351 >= 0 {
            let t4370 = self.r_zei_tail(s, q4351);
            q4351 = t4370;
        }
        if q4351 < 0 { self.ast_restore(sv4352); }
        let res = q4351;
        if self.ast_mode {
            if res >= 0 { self.ast_push_exit(183, res); } else { self.ast_restore(ast_mark); }
        }
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    fn r_BRIVLA(&mut self, s: &[u8], pos: i32) -> i32 {
        if !has_2_vowels_in_word(s, pos) { return -1; }
        let memo_idx = Self::memo_idx(pos, 10);
        let memo_key = self.memo_key(pos, 10);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut res: i32 = -1;
        let sv4372 = self.ast_checkpoint();
        let a4371 = self.r_gismu(s, pos);
        if a4371 < 0 { self.ast_restore(sv4372); }
        res = a4371;
        if res < 0 {
            let sv4374 = self.ast_checkpoint();
            let a4373 = self.r_lujvo(s, pos);
            if a4373 < 0 { self.ast_restore(sv4374); }
            res = a4373;
        }
        if res < 0 {
            let sv4376 = self.ast_checkpoint();
            let a4375 = self.r_fuhivla(s, pos);
            if a4375 < 0 { self.ast_restore(sv4376); }
            res = a4375;
        }
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline]
    fn r_gismu(&mut self, s: &[u8], pos: i32) -> i32 {
        if !self.enter_recursive_rule() { return -1; }
        let res = self.r_gismu_impl(s, pos);
        self.recursion_depth -= 1;
        res
    }
    fn r_gismu_impl(&mut self, s: &[u8], pos: i32) -> i32 {
        let record = self.ast_mode;
        self.ast_mode = false;
        let res = self.r_gismu_impl_recognize(s, pos);
        self.ast_mode = record;
        if record && res >= 0 { self.ast_push_leaf(137, pos, res); }
        res
    }
    #[inline(always)]
    fn r_gismu_impl_recognize(&mut self, s: &[u8], pos: i32) -> i32 {
        let p = pos as usize;
        let len = s.len();
        if p + 5 <= len {
            let b0 = s[p];
            let f0 = CHAR_FLAGS[b0 as usize];
            if (f0 & F_CONS) != 0 {
                // 5文字小文字 + 空白/EOF の高速パス（全実在gismuの99%以上を一撃認識）
                if p + 5 == len || (CHAR_FLAGS[s[p + 5] as usize] & F_SPACE) != 0 {
                    let b1 = s[p + 1];
                    let b2 = s[p + 2];
                    let b3 = s[p + 3];
                    let b4 = s[p + 4];
                    let f1 = CHAR_FLAGS[b1 as usize];
                    let f2 = CHAR_FLAGS[b2 as usize];
                    let f3 = CHAR_FLAGS[b3 as usize];
                    let f4 = CHAR_FLAGS[b4 as usize];
                    // 大文字・カンマが無い純粋5文字小文字の場合に完全厳密判定
                    if ((f0 | f1 | f2 | f3 | f4) & F_STRESSED) == 0
                        && b1 != b',' && b2 != b',' && b3 != b',' && b4 != b','
                    {
                        if (f4 & F_VOWEL) != 0 && (f3 & F_CONS) != 0 {
                            // CCVCV
                            if (f1 & F_CONS) != 0 && (f2 & F_VOWEL) != 0
                                && (INITIAL_PAIR_MASK[(b0 & 31) as usize] & (1u32 << (b1 & 31))) != 0
                            {
                                let end = pos + 5;
                                if end > self.max_pos { self.max_pos = end; }
                                return end;
                            }
                            // CVCCV
                            if (f1 & F_VOWEL) != 0 && (f2 & F_CONS) != 0
                                && (FORBIDDEN_PAIR_MASK[(b2 & 31) as usize] & (1u32 << (b3 & 31))) == 0
                            {
                                let end = pos + 5;
                                if end > self.max_pos { self.max_pos = end; }
                                return end;
                            }
                        }
                        return -1;
                    }
                }
            } else if b0 != b',' {
                return -1;
            }
        } else {
            return -1;
        }
        if !has_2_vowels_in_word(s, pos) { return -1; }
        self.r_gismu_impl_recognize_slow(s, pos)
    }
    #[inline(never)]
    fn r_gismu_impl_recognize_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 170);
        let memo_key = self.memo_key(pos, 170);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q4377: i32 = pos;
        let sv4378 = self.ast_checkpoint();
        let mut t4379: i32 = -1;
        let sv4381 = self.ast_checkpoint();
        let mut q4382: i32 = q4377;
        let sv4383 = self.ast_checkpoint();
        let t4384 = self.r_initial_pair(s, q4382);
        q4382 = t4384;
        if q4382 >= 0 {
            let t4385 = self.r_stressed_vowel(s, q4382);
            q4382 = t4385;
        }
        if q4382 < 0 { self.ast_restore(sv4383); }
        let a4380 = q4382;
        if a4380 < 0 { self.ast_restore(sv4381); }
        t4379 = a4380;
        if t4379 < 0 {
            let sv4387 = self.ast_checkpoint();
            let mut q4388: i32 = q4377;
            let sv4389 = self.ast_checkpoint();
            let t4390 = self.r_consonant(s, q4388);
            q4388 = t4390;
            if q4388 >= 0 {
                let t4391 = self.r_stressed_vowel(s, q4388);
                q4388 = t4391;
            }
            if q4388 >= 0 {
                let t4392 = self.r_consonant(s, q4388);
                q4388 = t4392;
            }
            if q4388 < 0 { self.ast_restore(sv4389); }
            let a4386 = q4388;
            if a4386 < 0 { self.ast_restore(sv4387); }
            t4379 = a4386;
        }
        q4377 = t4379;
        if q4377 >= 0 {
            let sv4395 = self.ast_checkpoint();
            let sm4396 = self.ast_mode;
            self.ast_mode = false;
            let l4394 = self.r_final_syllable(s, q4377);
            self.ast_mode = sm4396;
            self.ast_restore(sv4395);
            let t4393 = if l4394 >= 0 { q4377 } else { -1 };
            q4377 = t4393;
        }
        if q4377 >= 0 {
            let t4397 = self.r_consonant(s, q4377);
            q4377 = t4397;
        }
        if q4377 >= 0 {
            let t4398 = self.r_vowel(s, q4377);
            q4377 = t4398;
        }
        if q4377 >= 0 {
            let sv4401 = self.ast_checkpoint();
            let sm4402 = self.ast_mode;
            self.ast_mode = false;
            let l4400 = self.r_post_word(s, q4377);
            self.ast_mode = sm4402;
            self.ast_restore(sv4401);
            let t4399 = if l4400 >= 0 { q4377 } else { -1 };
            q4377 = t4399;
        }
        if q4377 < 0 { self.ast_restore(sv4378); }
        let res = q4377;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline]
    fn r_lujvo(&mut self, s: &[u8], pos: i32) -> i32 {
        if !self.enter_recursive_rule() { return -1; }
        let res = self.r_lujvo_impl(s, pos);
        self.recursion_depth -= 1;
        res
    }
    fn r_lujvo_impl(&mut self, s: &[u8], pos: i32) -> i32 {
        let record = self.ast_mode;
        self.ast_mode = false;
        let res = self.r_lujvo_impl_recognize(s, pos);
        self.ast_mode = record;
        if record && res >= 0 { self.ast_push_leaf(147, pos, res); }
        res
    }
    fn r_lujvo_impl_recognize(&mut self, s: &[u8], pos: i32) -> i32 {
        if !has_2_vowels_in_word(s, pos) { return -1; }
        let memo_idx = Self::memo_idx(pos, 196);
        let memo_key = self.memo_key(pos, 196);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q4403: i32 = pos;
        let sv4404 = self.ast_checkpoint();
        let sv4407 = self.ast_checkpoint();
        let sm4408 = self.ast_mode;
        self.ast_mode = false;
        let l4406 = self.r_gismu(s, q4403);
        self.ast_mode = sm4408;
        self.ast_restore(sv4407);
        let t4405 = if l4406 < 0 { q4403 } else { -1 };
        q4403 = t4405;
        if q4403 >= 0 {
            let sv4411 = self.ast_checkpoint();
            let sm4412 = self.ast_mode;
            self.ast_mode = false;
            let l4410 = self.r_fuhivla(s, q4403);
            self.ast_mode = sm4412;
            self.ast_restore(sv4411);
            let t4409 = if l4410 < 0 { q4403 } else { -1 };
            q4403 = t4409;
        }
        if q4403 >= 0 {
            let sv4415 = self.ast_checkpoint();
            let sm4416 = self.ast_mode;
            self.ast_mode = false;
            let l4414 = self.r_cmavo(s, q4403);
            self.ast_mode = sm4416;
            self.ast_restore(sv4415);
            let t4413 = if l4414 < 0 { q4403 } else { -1 };
            q4403 = t4413;
        }
        if q4403 >= 0 {
            let mut r4418: i32 = q4403;
            let sa4422 = self.ast_checkpoint();
            let mut k4419: i32 = 0;
            loop {
                let sv4421 = self.ast_checkpoint();
                let n4420 = self.r_initial_rafsi(s, r4418);
                if n4420 < 0 || n4420 == r4418 { self.ast_restore(sv4421); break; }
                r4418 = n4420; k4419 += 1;
            }
            let t4417 = r4418;
            q4403 = t4417;
        }
        if q4403 >= 0 {
            let mut t4423: i32 = -1;
            let sv4425 = self.ast_checkpoint();
            let a4424 = self.r_brivla_core(s, q4403);
            if a4424 < 0 { self.ast_restore(sv4425); }
            t4423 = a4424;
            if t4423 < 0 {
                let sv4427 = self.ast_checkpoint();
                let mut q4428: i32 = q4403;
                let sv4429 = self.ast_checkpoint();
                let t4430 = self.r_stressed_brivla_rafsi(s, q4428);
                q4428 = t4430;
                if q4428 >= 0 {
                    let mut t4431: i32 = -1;
                    let sv4433 = self.ast_checkpoint();
                    let a4432 = self.r_brivla_core(s, q4428);
                    if a4432 < 0 { self.ast_restore(sv4433); }
                    t4431 = a4432;
                    if t4431 < 0 {
                        let sv4435 = self.ast_checkpoint();
                        let a4434 = self.r_short_final_rafsi(s, q4428);
                        if a4434 < 0 { self.ast_restore(sv4435); }
                        t4431 = a4434;
                    }
                    q4428 = t4431;
                }
                if q4428 < 0 { self.ast_restore(sv4429); }
                let a4426 = q4428;
                if a4426 < 0 { self.ast_restore(sv4427); }
                t4423 = a4426;
            }
            q4403 = t4423;
        }
        if q4403 >= 0 {
            let sv4438 = self.ast_checkpoint();
            let sm4439 = self.ast_mode;
            self.ast_mode = false;
            let l4437 = self.r_post_word(s, q4403);
            self.ast_mode = sm4439;
            self.ast_restore(sv4438);
            let t4436 = if l4437 >= 0 { q4403 } else { -1 };
            q4403 = t4436;
        }
        if q4403 < 0 { self.ast_restore(sv4404); }
        let res = q4403;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline]
    fn r_fuhivla(&mut self, s: &[u8], pos: i32) -> i32 {
        if !self.enter_recursive_rule() { return -1; }
        let res = self.r_fuhivla_impl(s, pos);
        self.recursion_depth -= 1;
        res
    }
    fn r_fuhivla_impl(&mut self, s: &[u8], pos: i32) -> i32 {
        let record = self.ast_mode;
        self.ast_mode = false;
        let res = self.r_fuhivla_impl_recognize(s, pos);
        self.ast_mode = record;
        if record && res >= 0 { self.ast_push_leaf(132, pos, res); }
        res
    }
    fn r_fuhivla_impl_recognize(&mut self, s: &[u8], pos: i32) -> i32 {
        if !has_2_vowels_in_word(s, pos) { return -1; }
        let memo_idx = Self::memo_idx(pos, 164);
        let memo_key = self.memo_key(pos, 164);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q4440: i32 = pos;
        let sv4441 = self.ast_checkpoint();
        let sv4444 = self.ast_checkpoint();
        let sm4445 = self.ast_mode;
        self.ast_mode = false;
        let l4443 = self.r_has_cluster_in_5(s, q4440);
        self.ast_mode = sm4445;
        self.ast_restore(sv4444);
        let t4442 = if l4443 >= 0 { q4440 } else { -1 };
        q4440 = t4442;
        if q4440 >= 0 {
            let t4446 = self.r_fuhivla_head(s, q4440);
            q4440 = t4446;
        }
        if q4440 >= 0 {
            let t4447 = self.r_stressed_syllable(s, q4440);
            q4440 = t4447;
        }
        if q4440 >= 0 {
            let mut r4449: i32 = q4440;
            let sa4453 = self.ast_checkpoint();
            let mut k4450: i32 = 0;
            loop {
                let sv4452 = self.ast_checkpoint();
                let n4451 = self.r_consonantal_syllable(s, r4449);
                if n4451 < 0 || n4451 == r4449 { self.ast_restore(sv4452); break; }
                r4449 = n4451; k4450 += 1;
            }
            let t4448 = r4449;
            q4440 = t4448;
        }
        if q4440 >= 0 {
            let t4454 = self.r_final_syllable(s, q4440);
            q4440 = t4454;
        }
        if q4440 >= 0 {
            let sv4457 = self.ast_checkpoint();
            let sm4458 = self.ast_mode;
            self.ast_mode = false;
            let l4456 = self.r_post_word(s, q4440);
            self.ast_mode = sm4458;
            self.ast_restore(sv4457);
            let t4455 = if l4456 >= 0 { q4440 } else { -1 };
            q4440 = t4455;
        }
        if q4440 < 0 { self.ast_restore(sv4441); }
        let res = q4440;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_has_cluster_in_5(&mut self, s: &[u8], pos: i32) -> i32 {
        let mut cur = pos;
        for step in 0..4 {
            loop {
                let n = self.r_y_or_h(s, cur);
                if n <= cur { break; }
                cur = n;
            }
            let cl = self.r_cluster(s, cur);
            if cl >= 0 { return cl; }
            if step == 3 { return -1; }
            let cv = self.r_c_or_v(s, cur);
            if cv < 0 { return -1; }
            cur = cv;
        }
        -1
    }
    #[inline(always)]
    fn r_y_or_h(&mut self, s: &[u8], pos: i32) -> i32 {
        let r = self.r_y(s, pos);
        if r >= 0 { return r; }
        let r = self.r_h(s, pos);
        if r >= 0 { return r; }
        let p = pos as usize;
        if p < s.len() && s[p] == b',' { pos + 1 } else { -1 }
    }
    #[inline(always)]
    fn r_c_or_v(&mut self, s: &[u8], pos: i32) -> i32 {
        let r = self.r_consonant(s, pos);
        if r >= 0 { r } else { self.r_vowel(s, pos) }
    }
    fn r_fuhivla_head(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 165);
        let memo_key = self.memo_key(pos, 165);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q4520: i32 = pos;
        let sv4521 = self.ast_checkpoint();
        let sv4524 = self.ast_checkpoint();
        let sm4525 = self.ast_mode;
        self.ast_mode = false;
        let l4523 = self.r_rafsi_string(s, q4520);
        self.ast_mode = sm4525;
        self.ast_restore(sv4524);
        let t4522 = if l4523 < 0 { q4520 } else { -1 };
        q4520 = t4522;
        if q4520 >= 0 {
            let t4526 = self.r_brivla_head(s, q4520);
            q4520 = t4526;
        }
        if q4520 < 0 { self.ast_restore(sv4521); }
        let res = q4520;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    fn r_brivla_head(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 141);
        let memo_key = self.memo_key(pos, 141);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q4527: i32 = pos;
        let sv4528 = self.ast_checkpoint();
        let sv4531 = self.ast_checkpoint();
        let sm4532 = self.ast_mode;
        self.ast_mode = false;
        let l4530 = self.r_cmavo(s, q4527);
        self.ast_mode = sm4532;
        self.ast_restore(sv4531);
        let t4529 = if l4530 < 0 { q4527 } else { -1 };
        q4527 = t4529;
        if q4527 >= 0 {
            let sv4535 = self.ast_checkpoint();
            let sm4536 = self.ast_mode;
            self.ast_mode = false;
            let l4534 = self.r_slinkuhi(s, q4527);
            self.ast_mode = sm4536;
            self.ast_restore(sv4535);
            let t4533 = if l4534 < 0 { q4527 } else { -1 };
            q4527 = t4533;
        }
        if q4527 >= 0 {
            let sv4539 = self.ast_checkpoint();
            let sm4540 = self.ast_mode;
            self.ast_mode = false;
            let l4538 = self.r_h(s, q4527);
            self.ast_mode = sm4540;
            self.ast_restore(sv4539);
            let t4537 = if l4538 < 0 { q4527 } else { -1 };
            q4527 = t4537;
        }
        if q4527 >= 0 {
            let sv4543 = self.ast_checkpoint();
            let sm4544 = self.ast_mode;
            self.ast_mode = false;
            let l4542 = self.r_onset(s, q4527);
            self.ast_mode = sm4544;
            self.ast_restore(sv4543);
            let t4541 = if l4542 >= 0 { q4527 } else { -1 };
            q4527 = t4541;
        }
        if q4527 >= 0 {
            let mut r4546: i32 = q4527;
            let sa4550 = self.ast_checkpoint();
            let mut k4547: i32 = 0;
            loop {
                let sv4549 = self.ast_checkpoint();
                let n4548 = self.r_unstressed_syllable(s, r4546);
                if n4548 < 0 || n4548 == r4546 { self.ast_restore(sv4549); break; }
                r4546 = n4548; k4547 += 1;
            }
            let t4545 = r4546;
            q4527 = t4545;
        }
        if q4527 < 0 { self.ast_restore(sv4528); }
        let res = q4527;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    fn r_brivla_core(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 140);
        let memo_key = self.memo_key(pos, 140);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut res: i32 = -1;
        let sv4552 = self.ast_checkpoint();
        let a4551 = self.r_fuhivla(s, pos);
        if a4551 < 0 { self.ast_restore(sv4552); }
        res = a4551;
        if res < 0 {
            let sv4554 = self.ast_checkpoint();
            let a4553 = self.r_gismu(s, pos);
            if a4553 < 0 { self.ast_restore(sv4554); }
            res = a4553;
        }
        if res < 0 {
            let sv4556 = self.ast_checkpoint();
            let a4555 = self.r_CVV_final_rafsi(s, pos);
            if a4555 < 0 { self.ast_restore(sv4556); }
            res = a4555;
        }
        if res < 0 {
            let sv4558 = self.ast_checkpoint();
            let mut q4559: i32 = pos;
            let sv4560 = self.ast_checkpoint();
            let t4561 = self.r_stressed_brivla_rafsi(s, q4559);
            q4559 = t4561;
            if q4559 >= 0 {
                let t4562 = self.r_short_final_rafsi(s, q4559);
                q4559 = t4562;
            }
            if q4559 < 0 { self.ast_restore(sv4560); }
            let a4557 = q4559;
            if a4557 < 0 { self.ast_restore(sv4558); }
            res = a4557;
        }
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    fn r_slinkuhi(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 238);
        let memo_key = self.memo_key(pos, 238);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q4563: i32 = pos;
        let sv4564 = self.ast_checkpoint();
        let sv4567 = self.ast_checkpoint();
        let sm4568 = self.ast_mode;
        self.ast_mode = false;
        let l4566 = self.r_rafsi_string(s, q4563);
        self.ast_mode = sm4568;
        self.ast_restore(sv4567);
        let t4565 = if l4566 < 0 { q4563 } else { -1 };
        q4563 = t4565;
        if q4563 >= 0 {
            let t4569 = self.r_consonant(s, q4563);
            q4563 = t4569;
        }
        if q4563 >= 0 {
            let t4570 = self.r_rafsi_string(s, q4563);
            q4563 = t4570;
        }
        if q4563 < 0 { self.ast_restore(sv4564); }
        let res = q4563;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline]
    fn r_rafsi_string(&mut self, s: &[u8], pos: i32) -> i32 {
        if !self.enter_recursive_rule() { return -1; }
        let res = self.r_rafsi_string_impl(s, pos);
        self.recursion_depth -= 1;
        res
    }
    fn r_rafsi_string_impl(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 220);
        let memo_key = self.memo_key(pos, 220);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q4571: i32 = pos;
        let sv4572 = self.ast_checkpoint();
        let mut r4574: i32 = q4571;
        let sa4578 = self.ast_checkpoint();
        let mut k4575: i32 = 0;
        loop {
            let sv4577 = self.ast_checkpoint();
            let mut n4576: i32 = -1;
            let sv4580 = self.ast_checkpoint();
            let a4579 = self.r_y_rafsi(s, r4574);
            if a4579 < 0 { self.ast_restore(sv4580); }
            n4576 = a4579;
            if n4576 < 0 {
                let sv4582 = self.ast_checkpoint();
                let a4581 = self.r_y_less_rafsi(s, r4574);
                if a4581 < 0 { self.ast_restore(sv4582); }
                n4576 = a4581;
            }
            if n4576 < 0 || n4576 == r4574 { self.ast_restore(sv4577); break; }
            r4574 = n4576; k4575 += 1;
        }
        let t4573 = r4574;
        q4571 = t4573;
        if q4571 >= 0 {
            let mut t4583: i32 = -1;
            let sv4585 = self.ast_checkpoint();
            let a4584 = self.r_gismu(s, q4571);
            if a4584 < 0 { self.ast_restore(sv4585); }
            t4583 = a4584;
            if t4583 < 0 {
                let sv4587 = self.ast_checkpoint();
                let a4586 = self.r_CVV_final_rafsi(s, q4571);
                if a4586 < 0 { self.ast_restore(sv4587); }
                t4583 = a4586;
            }
            if t4583 < 0 {
                let sv4589 = self.ast_checkpoint();
                let mut q4590: i32 = q4571;
                let sv4591 = self.ast_checkpoint();
                let t4592 = self.r_stressed_brivla_rafsi(s, q4590);
                q4590 = t4592;
                if q4590 >= 0 {
                    let mut t4593: i32 = -1;
                    let sv4595 = self.ast_checkpoint();
                    let a4594 = self.r_gismu(s, q4590);
                    if a4594 < 0 { self.ast_restore(sv4595); }
                    t4593 = a4594;
                    if t4593 < 0 {
                        let sv4597 = self.ast_checkpoint();
                        let a4596 = self.r_CVV_final_rafsi(s, q4590);
                        if a4596 < 0 { self.ast_restore(sv4597); }
                        t4593 = a4596;
                    }
                    if t4593 < 0 {
                        let sv4599 = self.ast_checkpoint();
                        let a4598 = self.r_short_final_rafsi(s, q4590);
                        if a4598 < 0 { self.ast_restore(sv4599); }
                        t4593 = a4598;
                    }
                    q4590 = t4593;
                }
                if q4590 < 0 { self.ast_restore(sv4591); }
                let a4588 = q4590;
                if a4588 < 0 { self.ast_restore(sv4589); }
                t4583 = a4588;
            }
            if t4583 < 0 {
                let sv4601 = self.ast_checkpoint();
                let a4600 = self.r_short_final_rafsi(s, q4571);
                if a4600 < 0 { self.ast_restore(sv4601); }
                t4583 = a4600;
            }
            q4571 = t4583;
        }
        if q4571 >= 0 {
            let sv4604 = self.ast_checkpoint();
            let sm4605 = self.ast_mode;
            self.ast_mode = false;
            let l4603 = self.r_post_word(s, q4571);
            self.ast_mode = sm4605;
            self.ast_restore(sv4604);
            let t4602 = if l4603 >= 0 { q4571 } else { -1 };
            q4571 = t4602;
        }
        if q4571 < 0 { self.ast_restore(sv4572); }
        let res = q4571;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    fn r_stressed_brivla_rafsi(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 253);
        let memo_key = self.memo_key(pos, 253);
        if let Some(v) = self.memo_get_pure(memo_idx, memo_key) { return v; }
        let mut res: i32 = -1;
        let sv4607 = self.ast_checkpoint();
        let a4606 = self.r_stressed_y_rafsi(s, pos);
        if a4606 < 0 { self.ast_restore(sv4607); }
        res = a4606;
        if res < 0 {
            let sv4609 = self.ast_checkpoint();
            let a4608 = self.r_stressed_y_less_rafsi(s, pos);
            if a4608 < 0 { self.ast_restore(sv4609); }
            res = a4608;
        }
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    fn r_stressed_y_rafsi(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 259);
        let memo_key = self.memo_key(pos, 259);
        if let Some(v) = self.memo_get_pure(memo_idx, memo_key) { return v; }
        let mut q4610: i32 = pos;
        let sv4611 = self.ast_checkpoint();
        let mut t4612: i32 = -1;
        let sv4614 = self.ast_checkpoint();
        let a4613 = self.r_stressed_long_rafsi(s, q4610);
        if a4613 < 0 { self.ast_restore(sv4614); }
        t4612 = a4613;
        if t4612 < 0 {
            let sv4616 = self.ast_checkpoint();
            let a4615 = self.r_stressed_CVC_rafsi(s, q4610);
            if a4615 < 0 { self.ast_restore(sv4616); }
            t4612 = a4615;
        }
        q4610 = t4612;
        if q4610 >= 0 {
            let t4617 = self.r_y(s, q4610);
            q4610 = t4617;
        }
        if q4610 < 0 { self.ast_restore(sv4611); }
        let res = q4610;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    fn r_stressed_y_less_rafsi(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 258);
        let memo_key = self.memo_key(pos, 258);
        if let Some(v) = self.memo_get_pure(memo_idx, memo_key) { return v; }
        let mut res: i32 = -1;
        let sv4619 = self.ast_checkpoint();
        let mut q4620: i32 = pos;
        let sv4621 = self.ast_checkpoint();
        let t4622 = self.r_stressed_CVC_rafsi(s, q4620);
        q4620 = t4622;
        if q4620 >= 0 {
            let sv4625 = self.ast_checkpoint();
            let sm4626 = self.ast_mode;
            self.ast_mode = false;
            let l4624 = self.r_y(s, q4620);
            self.ast_mode = sm4626;
            self.ast_restore(sv4625);
            let t4623 = if l4624 < 0 { q4620 } else { -1 };
            q4620 = t4623;
        }
        if q4620 < 0 { self.ast_restore(sv4621); }
        let a4618 = q4620;
        if a4618 < 0 { self.ast_restore(sv4619); }
        res = a4618;
        if res < 0 {
            let sv4628 = self.ast_checkpoint();
            let a4627 = self.r_stressed_CCV_rafsi(s, pos);
            if a4627 < 0 { self.ast_restore(sv4628); }
            res = a4627;
        }
        if res < 0 {
            let sv4630 = self.ast_checkpoint();
            let a4629 = self.r_stressed_CVV_rafsi(s, pos);
            if a4629 < 0 { self.ast_restore(sv4630); }
            res = a4629;
        }
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    fn r_stressed_long_rafsi(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 255);
        let memo_key = self.memo_key(pos, 255);
        if let Some(v) = self.memo_get_pure(memo_idx, memo_key) { return v; }
        let mut res: i32 = -1;
        let sv4632 = self.ast_checkpoint();
        let mut q4633: i32 = pos;
        let sv4634 = self.ast_checkpoint();
        let t4635 = self.r_initial_pair(s, q4633);
        q4633 = t4635;
        if q4633 >= 0 {
            let t4636 = self.r_stressed_vowel(s, q4633);
            q4633 = t4636;
        }
        if q4633 >= 0 {
            let t4637 = self.r_consonant(s, q4633);
            q4633 = t4637;
        }
        if q4633 < 0 { self.ast_restore(sv4634); }
        let a4631 = q4633;
        if a4631 < 0 { self.ast_restore(sv4632); }
        res = a4631;
        if res < 0 {
            let sv4639 = self.ast_checkpoint();
            let mut q4640: i32 = pos;
            let sv4641 = self.ast_checkpoint();
            let t4642 = self.r_consonant(s, q4640);
            q4640 = t4642;
            if q4640 >= 0 {
                let t4643 = self.r_stressed_vowel(s, q4640);
                q4640 = t4643;
            }
            if q4640 >= 0 {
                let t4644 = self.r_consonant(s, q4640);
                q4640 = t4644;
            }
            if q4640 >= 0 {
                let t4645 = self.r_consonant(s, q4640);
                q4640 = t4645;
            }
            if q4640 < 0 { self.ast_restore(sv4641); }
            let a4638 = q4640;
            if a4638 < 0 { self.ast_restore(sv4639); }
            res = a4638;
        }
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    fn r_stressed_CVC_rafsi(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 251);
        let memo_key = self.memo_key(pos, 251);
        if let Some(v) = self.memo_get_pure(memo_idx, memo_key) { return v; }
        let mut q4646: i32 = pos;
        let sv4647 = self.ast_checkpoint();
        let t4648 = self.r_consonant(s, q4646);
        q4646 = t4648;
        if q4646 >= 0 {
            let t4649 = self.r_stressed_vowel(s, q4646);
            q4646 = t4649;
        }
        if q4646 >= 0 {
            let t4650 = self.r_consonant(s, q4646);
            q4646 = t4650;
        }
        if q4646 < 0 { self.ast_restore(sv4647); }
        let res = q4646;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    fn r_stressed_CCV_rafsi(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 250);
        let memo_key = self.memo_key(pos, 250);
        if let Some(v) = self.memo_get_pure(memo_idx, memo_key) { return v; }
        let mut q4651: i32 = pos;
        let sv4652 = self.ast_checkpoint();
        let t4653 = self.r_initial_pair(s, q4651);
        q4651 = t4653;
        if q4651 >= 0 {
            let t4654 = self.r_stressed_vowel(s, q4651);
            q4651 = t4654;
        }
        if q4651 < 0 { self.ast_restore(sv4652); }
        let res = q4651;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    fn r_stressed_CVV_rafsi(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 252);
        let memo_key = self.memo_key(pos, 252);
        if let Some(v) = self.memo_get_pure(memo_idx, memo_key) { return v; }
        let mut q4655: i32 = pos;
        let sv4656 = self.ast_checkpoint();
        let t4657 = self.r_consonant(s, q4655);
        q4655 = t4657;
        if q4655 >= 0 {
            let mut t4658: i32 = -1;
            let sv4660 = self.ast_checkpoint();
            let mut q4661: i32 = q4655;
            let sv4662 = self.ast_checkpoint();
            let t4663 = self.r_unstressed_vowel(s, q4661);
            q4661 = t4663;
            if q4661 >= 0 {
                let t4664 = self.r_h(s, q4661);
                q4661 = t4664;
            }
            if q4661 >= 0 {
                let t4665 = self.r_stressed_vowel(s, q4661);
                q4661 = t4665;
            }
            if q4661 < 0 { self.ast_restore(sv4662); }
            let a4659 = q4661;
            if a4659 < 0 { self.ast_restore(sv4660); }
            t4658 = a4659;
            if t4658 < 0 {
                let sv4667 = self.ast_checkpoint();
                let a4666 = self.r_stressed_diphthong(s, q4655);
                if a4666 < 0 { self.ast_restore(sv4667); }
                t4658 = a4666;
            }
            q4655 = t4658;
        }
        if q4655 >= 0 {
            let mut r4669: i32 = q4655;
            let sv4672 = self.ast_checkpoint();
            let n4671 = self.r_r_hyphen(s, r4669);
            if n4671 < 0 { self.ast_restore(sv4672); }
            let t4668 = if n4671 >= 0 { n4671 } else { r4669 };
            q4655 = t4668;
        }
        if q4655 < 0 { self.ast_restore(sv4656); }
        let res = q4655;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    fn r_y_rafsi(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 297);
        let memo_key = self.memo_key(pos, 297);
        if let Some(v) = self.memo_get_pure(memo_idx, memo_key) { return v; }
        let mut q4673: i32 = pos;
        let sv4674 = self.ast_checkpoint();
        let mut t4675: i32 = -1;
        let sv4677 = self.ast_checkpoint();
        let a4676 = self.r_long_rafsi(s, q4673);
        if a4676 < 0 { self.ast_restore(sv4677); }
        t4675 = a4676;
        if t4675 < 0 {
            let sv4679 = self.ast_checkpoint();
            let a4678 = self.r_CVC_rafsi(s, q4673);
            if a4678 < 0 { self.ast_restore(sv4679); }
            t4675 = a4678;
        }
        q4673 = t4675;
        if q4673 >= 0 {
            let t4680 = self.r_y(s, q4673);
            q4673 = t4680;
        }
        if q4673 >= 0 {
            let mut r4682: i32 = q4673;
            let sv4685 = self.ast_checkpoint();
            let n4684 = self.r_h(s, r4682);
            if n4684 < 0 { self.ast_restore(sv4685); }
            let t4681 = if n4684 >= 0 { n4684 } else { r4682 };
            q4673 = t4681;
        }
        if q4673 < 0 { self.ast_restore(sv4674); }
        let res = q4673;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    fn r_y_less_rafsi(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 295);
        let memo_key = self.memo_key(pos, 295);
        if let Some(v) = self.memo_get_pure(memo_idx, memo_key) { return v; }
        let mut q4686: i32 = pos;
        let sv4687 = self.ast_checkpoint();
        let sv4690 = self.ast_checkpoint();
        let sm4691 = self.ast_mode;
        self.ast_mode = false;
        let l4689 = self.r_y_rafsi(s, q4686);
        self.ast_mode = sm4691;
        self.ast_restore(sv4690);
        let t4688 = if l4689 < 0 { q4686 } else { -1 };
        q4686 = t4688;
        if q4686 >= 0 {
            let sv4694 = self.ast_checkpoint();
            let sm4695 = self.ast_mode;
            self.ast_mode = false;
            let l4693 = self.r_stressed_y_rafsi(s, q4686);
            self.ast_mode = sm4695;
            self.ast_restore(sv4694);
            let t4692 = if l4693 < 0 { q4686 } else { -1 };
            q4686 = t4692;
        }
        if q4686 >= 0 {
            let sv4698 = self.ast_checkpoint();
            let sm4699 = self.ast_mode;
            self.ast_mode = false;
            let l4697 = self.r_stressed_y_less_rafsi(s, q4686);
            self.ast_mode = sm4699;
            self.ast_restore(sv4698);
            let t4696 = if l4697 < 0 { q4686 } else { -1 };
            q4686 = t4696;
        }
        if q4686 >= 0 {
            let mut t4700: i32 = -1;
            let sv4702 = self.ast_checkpoint();
            let a4701 = self.r_CVC_rafsi(s, q4686);
            if a4701 < 0 { self.ast_restore(sv4702); }
            t4700 = a4701;
            if t4700 < 0 {
                let sv4704 = self.ast_checkpoint();
                let a4703 = self.r_CCV_rafsi(s, q4686);
                if a4703 < 0 { self.ast_restore(sv4704); }
                t4700 = a4703;
            }
            if t4700 < 0 {
                let sv4706 = self.ast_checkpoint();
                let a4705 = self.r_CVV_rafsi(s, q4686);
                if a4705 < 0 { self.ast_restore(sv4706); }
                t4700 = a4705;
            }
            q4686 = t4700;
        }
        if q4686 < 0 { self.ast_restore(sv4687); }
        let res = q4686;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    fn r_long_rafsi(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 195);
        let memo_key = self.memo_key(pos, 195);
        if let Some(v) = self.memo_get_pure(memo_idx, memo_key) { return v; }
        let mut res: i32 = -1;
        let sv4708 = self.ast_checkpoint();
        let mut q4709: i32 = pos;
        let sv4710 = self.ast_checkpoint();
        let t4711 = self.r_initial_pair(s, q4709);
        q4709 = t4711;
        if q4709 >= 0 {
            let t4712 = self.r_unstressed_vowel(s, q4709);
            q4709 = t4712;
        }
        if q4709 >= 0 {
            let t4713 = self.r_consonant(s, q4709);
            q4709 = t4713;
        }
        if q4709 < 0 { self.ast_restore(sv4710); }
        let a4707 = q4709;
        if a4707 < 0 { self.ast_restore(sv4708); }
        res = a4707;
        if res < 0 {
            let sv4715 = self.ast_checkpoint();
            let mut q4716: i32 = pos;
            let sv4717 = self.ast_checkpoint();
            let t4718 = self.r_consonant(s, q4716);
            q4716 = t4718;
            if q4716 >= 0 {
                let t4719 = self.r_unstressed_vowel(s, q4716);
                q4716 = t4719;
            }
            if q4716 >= 0 {
                let t4720 = self.r_consonant(s, q4716);
                q4716 = t4720;
            }
            if q4716 >= 0 {
                let t4721 = self.r_consonant(s, q4716);
                q4716 = t4721;
            }
            if q4716 < 0 { self.ast_restore(sv4717); }
            let a4714 = q4716;
            if a4714 < 0 { self.ast_restore(sv4715); }
            res = a4714;
        }
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    fn r_CVC_rafsi(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 28);
        let memo_key = self.memo_key(pos, 28);
        if let Some(v) = self.memo_get_pure(memo_idx, memo_key) { return v; }
        let mut q4722: i32 = pos;
        let sv4723 = self.ast_checkpoint();
        let t4724 = self.r_consonant(s, q4722);
        q4722 = t4724;
        if q4722 >= 0 {
            let t4725 = self.r_unstressed_vowel(s, q4722);
            q4722 = t4725;
        }
        if q4722 >= 0 {
            let t4726 = self.r_consonant(s, q4722);
            q4722 = t4726;
        }
        if q4722 < 0 { self.ast_restore(sv4723); }
        let res = q4722;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    fn r_CCV_rafsi(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 17);
        let memo_key = self.memo_key(pos, 17);
        if let Some(v) = self.memo_get_pure(memo_idx, memo_key) { return v; }
        let mut q4727: i32 = pos;
        let sv4728 = self.ast_checkpoint();
        let t4729 = self.r_initial_pair(s, q4727);
        q4727 = t4729;
        if q4727 >= 0 {
            let t4730 = self.r_unstressed_vowel(s, q4727);
            q4727 = t4730;
        }
        if q4727 < 0 { self.ast_restore(sv4728); }
        let res = q4727;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    fn r_CVV_rafsi(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 31);
        let memo_key = self.memo_key(pos, 31);
        if let Some(v) = self.memo_get_pure(memo_idx, memo_key) { return v; }
        let mut q4731: i32 = pos;
        let sv4732 = self.ast_checkpoint();
        let t4733 = self.r_consonant(s, q4731);
        q4731 = t4733;
        if q4731 >= 0 {
            let mut t4734: i32 = -1;
            let sv4736 = self.ast_checkpoint();
            let mut q4737: i32 = q4731;
            let sv4738 = self.ast_checkpoint();
            let t4739 = self.r_unstressed_vowel(s, q4737);
            q4737 = t4739;
            if q4737 >= 0 {
                let t4740 = self.r_h(s, q4737);
                q4737 = t4740;
            }
            if q4737 >= 0 {
                let t4741 = self.r_unstressed_vowel(s, q4737);
                q4737 = t4741;
            }
            if q4737 < 0 { self.ast_restore(sv4738); }
            let a4735 = q4737;
            if a4735 < 0 { self.ast_restore(sv4736); }
            t4734 = a4735;
            if t4734 < 0 {
                let sv4743 = self.ast_checkpoint();
                let a4742 = self.r_unstressed_diphthong(s, q4731);
                if a4742 < 0 { self.ast_restore(sv4743); }
                t4734 = a4742;
            }
            q4731 = t4734;
        }
        if q4731 >= 0 {
            let mut r4745: i32 = q4731;
            let sv4748 = self.ast_checkpoint();
            let n4747 = self.r_r_hyphen(s, r4745);
            if n4747 < 0 { self.ast_restore(sv4748); }
            let t4744 = if n4747 >= 0 { n4747 } else { r4745 };
            q4731 = t4744;
        }
        if q4731 < 0 { self.ast_restore(sv4732); }
        let res = q4731;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    fn r_CVV_final_rafsi(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 30);
        let memo_key = self.memo_key(pos, 30);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q4749: i32 = pos;
        let sv4750 = self.ast_checkpoint();
        let t4751 = self.r_consonant(s, q4749);
        q4749 = t4751;
        if q4749 >= 0 {
            let mut t4752: i32 = -1;
            let sv4754 = self.ast_checkpoint();
            let mut q4755: i32 = q4749;
            let sv4756 = self.ast_checkpoint();
            let t4757 = self.r_stressed_vowel(s, q4755);
            q4755 = t4757;
            if q4755 >= 0 {
                let t4758 = self.r_h(s, q4755);
                q4755 = t4758;
            }
            if q4755 >= 0 {
                let t4759 = self.r_unstressed_vowel(s, q4755);
                q4755 = t4759;
            }
            if q4755 < 0 { self.ast_restore(sv4756); }
            let a4753 = q4755;
            if a4753 < 0 { self.ast_restore(sv4754); }
            t4752 = a4753;
            if t4752 < 0 {
                let sv4761 = self.ast_checkpoint();
                let a4760 = self.r_stressed_diphthong(s, q4749);
                if a4760 < 0 { self.ast_restore(sv4761); }
                t4752 = a4760;
            }
            q4749 = t4752;
        }
        if q4749 >= 0 {
            let sv4764 = self.ast_checkpoint();
            let sm4765 = self.ast_mode;
            self.ast_mode = false;
            let l4763 = self.r_post_word(s, q4749);
            self.ast_mode = sm4765;
            self.ast_restore(sv4764);
            let t4762 = if l4763 >= 0 { q4749 } else { -1 };
            q4749 = t4762;
        }
        if q4749 < 0 { self.ast_restore(sv4750); }
        let res = q4749;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    fn r_r_hyphen(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 219);
        let memo_key = self.memo_key(pos, 219);
        if let Some(v) = self.memo_get_pure(memo_idx, memo_key) { return v; }
        let mut res: i32 = -1;
        let sv4767 = self.ast_checkpoint();
        let mut q4768: i32 = pos;
        let sv4769 = self.ast_checkpoint();
        let t4770: i32 = if (q4768 as usize) < s.len() && (s[q4768 as usize] | 32) == 114 { q4768 + 1 } else { -1 };
        q4768 = t4770;
        if q4768 >= 0 {
            let sv4773 = self.ast_checkpoint();
            let sm4774 = self.ast_mode;
            self.ast_mode = false;
            let l4772: i32 = if (q4768 as usize) < s.len() && (s[q4768 as usize] | 32) == 114 { q4768 + 1 } else { -1 };
            self.ast_mode = sm4774;
            self.ast_restore(sv4773);
            let t4771 = if l4772 < 0 { q4768 } else { -1 };
            q4768 = t4771;
        }
        if q4768 >= 0 {
            let sv4777 = self.ast_checkpoint();
            let sm4778 = self.ast_mode;
            self.ast_mode = false;
            let l4776 = self.r_consonant(s, q4768);
            self.ast_mode = sm4778;
            self.ast_restore(sv4777);
            let t4775 = if l4776 >= 0 { q4768 } else { -1 };
            q4768 = t4775;
        }
        if q4768 < 0 { self.ast_restore(sv4769); }
        let a4766 = q4768;
        if a4766 < 0 { self.ast_restore(sv4767); }
        res = a4766;
        if res < 0 {
            let sv4780 = self.ast_checkpoint();
            let mut q4781: i32 = pos;
            let sv4782 = self.ast_checkpoint();
            let t4783: i32 = if (q4781 as usize) < s.len() && (s[q4781 as usize] | 32) == 110 { q4781 + 1 } else { -1 };
            q4781 = t4783;
            if q4781 >= 0 {
                let sv4786 = self.ast_checkpoint();
                let sm4787 = self.ast_mode;
                self.ast_mode = false;
                let l4785: i32 = if (q4781 as usize) < s.len() && (s[q4781 as usize] | 32) == 114 { q4781 + 1 } else { -1 };
                self.ast_mode = sm4787;
                self.ast_restore(sv4786);
                let t4784 = if l4785 >= 0 { q4781 } else { -1 };
                q4781 = t4784;
            }
            if q4781 < 0 { self.ast_restore(sv4782); }
            let a4779 = q4781;
            if a4779 < 0 { self.ast_restore(sv4780); }
            res = a4779;
        }
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline]
    fn r_CMAVO(&mut self, s: &[u8], pos: i32) -> i32 {
        if !self.enter_recursive_rule() { return -1; }
        let res = self.r_CMAVO_impl(s, pos);
        self.recursion_depth -= 1;
        res
    }
    #[inline(always)]
    fn r_CMAVO_impl(&mut self, s: &[u8], pos: i32) -> i32 {
        let end = self.r_cmavo_form(s, pos);
        if end < 0 { return -1; }
        let eu = end as usize;
        if (eu == s.len() || (CHAR_FLAGS[s[eu] as usize] & F_SPACE) != 0) && (end - pos) < 7 {
            if end > self.max_pos { self.max_pos = end; }
            return end;
        }
        self.r_CMAVO_impl_slow(s, pos, end)
    }
    #[inline(never)]
    fn r_CMAVO_impl_slow(&mut self, s: &[u8], pos: i32, end: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 20);
        let memo_key = self.memo_key(pos, 20);
        if let Some(v) = self.memo_get_pure(memo_idx, memo_key) { return v; }
        let saved_ast = self.ast_mode;
        self.ast_mode = false;
        let ok = self.r_cmevla(s, pos) < 0
            && self.r_CVCy_lujvo(s, pos) < 0
            && self.r_post_word(s, end) >= 0;
        self.ast_mode = saved_ast;
        let res = if ok { end } else { -1 };
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_cmavo_form(&mut self, s: &[u8], pos: i32) -> i32 {
        let len = s.len();
        let p = pos as usize;
        if p >= len { return -1; }
        // 第1代替: !h !cluster onset? (nucleus h)* (!stressed nucleus / nucleus !cluster)
        if self.r_h(s, pos) < 0 && self.r_cluster(s, pos) < 0 {
            let mut cur = pos;
            let o = self.r_onset(s, cur);
            if o >= 0 { cur = o; }
            loop {
                let n = self.r_nucleus(s, cur);
                if n < 0 { break; }
                let h = self.r_h(s, n);
                if h >= 0 {
                    cur = h;
                    continue;
                }
                // !stressed nucleus / nucleus !cluster
                if (CHAR_FLAGS[s[cur as usize] as usize] & F_STRESSED) == 0 || self.r_cluster(s, n) < 0 {
                    return n;
                }
                break;
            }
        }
        // 第2代替: y+
        let mut cur = pos;
        let mut cnt = 0i32;
        loop {
            let n = self.r_y(s, cur);
            if n <= cur { break; }
            cur = n;
            cnt += 1;
        }
        if cnt >= 1 { cur } else { -1 }
    }
    fn r_CVCy_lujvo(&mut self, s: &[u8], pos: i32) -> i32 {
        let c1 = self.r_consonant(s, pos);
        if c1 < 0 { return -1; }
        let v1 = self.r_vowel(s, c1);
        if v1 < 0 { return -1; }
        let c2 = self.r_consonant(s, v1);
        if c2 < 0 { return -1; }
        if self.r_y(s, c2) < 0 { return -1; }
        let memo_idx = Self::memo_idx(pos, 29);
        let memo_key = self.memo_key(pos, 29);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut res: i32 = -1;
        let sv4857 = self.ast_checkpoint();
        let mut q4858: i32 = pos;
        let sv4859 = self.ast_checkpoint();
        let t4860 = self.r_CVC_rafsi(s, q4858);
        q4858 = t4860;
        if q4858 >= 0 {
            let t4861 = self.r_y(s, q4858);
            q4858 = t4861;
        }
        if q4858 >= 0 {
            let mut r4863: i32 = q4858;
            let sv4866 = self.ast_checkpoint();
            let n4865 = self.r_h(s, r4863);
            if n4865 < 0 { self.ast_restore(sv4866); }
            let t4862 = if n4865 >= 0 { n4865 } else { r4863 };
            q4858 = t4862;
        }
        if q4858 >= 0 {
            let mut r4868: i32 = q4858;
            let sa4872 = self.ast_checkpoint();
            let mut k4869: i32 = 0;
            loop {
                let sv4871 = self.ast_checkpoint();
                let n4870 = self.r_initial_rafsi(s, r4868);
                if n4870 < 0 || n4870 == r4868 { self.ast_restore(sv4871); break; }
                r4868 = n4870; k4869 += 1;
            }
            let t4867 = r4868;
            q4858 = t4867;
        }
        if q4858 >= 0 {
            let t4873 = self.r_brivla_core(s, q4858);
            q4858 = t4873;
        }
        if q4858 < 0 { self.ast_restore(sv4859); }
        let a4856 = q4858;
        if a4856 < 0 { self.ast_restore(sv4857); }
        res = a4856;
        if res < 0 {
            let sv4875 = self.ast_checkpoint();
            let mut q4876: i32 = pos;
            let sv4877 = self.ast_checkpoint();
            let t4878 = self.r_stressed_CVC_rafsi(s, q4876);
            q4876 = t4878;
            if q4876 >= 0 {
                let t4879 = self.r_y(s, q4876);
                q4876 = t4879;
            }
            if q4876 >= 0 {
                let t4880 = self.r_short_final_rafsi(s, q4876);
                q4876 = t4880;
            }
            if q4876 < 0 { self.ast_restore(sv4877); }
            let a4874 = q4876;
            if a4874 < 0 { self.ast_restore(sv4875); }
            res = a4874;
        }
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    fn r_initial_rafsi(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 179);
        let memo_key = self.memo_key(pos, 179);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut res: i32 = -1;
        let sv4882 = self.ast_checkpoint();
        let a4881 = self.r_y_rafsi(s, pos);
        if a4881 < 0 { self.ast_restore(sv4882); }
        res = a4881;
        if res < 0 {
            let sv4884 = self.ast_checkpoint();
            let mut q4885: i32 = pos;
            let sv4886 = self.ast_checkpoint();
            let sv4889 = self.ast_checkpoint();
            let sm4890 = self.ast_mode;
            self.ast_mode = false;
            let l4888 = self.r_any_fuhivla_head(s, q4885);
            self.ast_mode = sm4890;
            self.ast_restore(sv4889);
            let t4887 = if l4888 < 0 { q4885 } else { -1 };
            q4885 = t4887;
            if q4885 >= 0 {
                let t4891 = self.r_y_less_rafsi(s, q4885);
                q4885 = t4891;
            }
            if q4885 < 0 { self.ast_restore(sv4886); }
            let a4883 = q4885;
            if a4883 < 0 { self.ast_restore(sv4884); }
            res = a4883;
        }
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    fn r_any_fuhivla_head(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 133);
        let memo_key = self.memo_key(pos, 133);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let res = self.r_fuhivla_head(s, pos);
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline]
    fn r_short_final_rafsi(&mut self, s: &[u8], pos: i32) -> i32 {
        if !self.enter_recursive_rule() { return -1; }
        let res = self.r_short_final_rafsi_impl(s, pos);
        self.recursion_depth -= 1;
        res
    }
    fn r_short_final_rafsi_impl(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 235);
        let memo_key = self.memo_key(pos, 235);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q4892: i32 = pos;
        let sv4893 = self.ast_checkpoint();
        let sv4896 = self.ast_checkpoint();
        let sm4897 = self.ast_mode;
        self.ast_mode = false;
        let l4895 = self.r_final_syllable(s, q4892);
        self.ast_mode = sm4897;
        self.ast_restore(sv4896);
        let t4894 = if l4895 >= 0 { q4892 } else { -1 };
        q4892 = t4894;
        if q4892 >= 0 {
            let mut t4898: i32 = -1;
            let sv4900 = self.ast_checkpoint();
            let mut q4901: i32 = q4892;
            let sv4902 = self.ast_checkpoint();
            let t4903 = self.r_consonant(s, q4901);
            q4901 = t4903;
            if q4901 >= 0 {
                let t4904 = self.r_falling_diphthong(s, q4901);
                q4901 = t4904;
            }
            if q4901 < 0 { self.ast_restore(sv4902); }
            let a4899 = q4901;
            if a4899 < 0 { self.ast_restore(sv4900); }
            t4898 = a4899;
            if t4898 < 0 {
                let sv4906 = self.ast_checkpoint();
                let mut q4907: i32 = q4892;
                let sv4908 = self.ast_checkpoint();
                let t4909 = self.r_initial_pair(s, q4907);
                q4907 = t4909;
                if q4907 >= 0 {
                    let t4910 = self.r_vowel(s, q4907);
                    q4907 = t4910;
                }
                if q4907 < 0 { self.ast_restore(sv4908); }
                let a4905 = q4907;
                if a4905 < 0 { self.ast_restore(sv4906); }
                t4898 = a4905;
            }
            q4892 = t4898;
        }
        if q4892 >= 0 {
            let sv4913 = self.ast_checkpoint();
            let sm4914 = self.ast_mode;
            self.ast_mode = false;
            let l4912 = self.r_post_word(s, q4892);
            self.ast_mode = sm4914;
            self.ast_restore(sv4913);
            let t4911 = if l4912 >= 0 { q4892 } else { -1 };
            q4892 = t4911;
        }
        if q4892 < 0 { self.ast_restore(sv4893); }
        let res = q4892;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    fn r_final_syllable(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 159);
        let memo_key = self.memo_key(pos, 159);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q4915: i32 = pos;
        let sv4916 = self.ast_checkpoint();
        let t4917 = self.r_onset(s, q4915);
        q4915 = t4917;
        if q4915 >= 0 {
            let sv4920 = self.ast_checkpoint();
            let sm4921 = self.ast_mode;
            self.ast_mode = false;
            let l4919 = self.r_y(s, q4915);
            self.ast_mode = sm4921;
            self.ast_restore(sv4920);
            let t4918 = if l4919 < 0 { q4915 } else { -1 };
            q4915 = t4918;
        }
        if q4915 >= 0 {
            let sv4924 = self.ast_checkpoint();
            let sm4925 = self.ast_mode;
            self.ast_mode = false;
            let l4923 = self.r_stressed(s, q4915);
            self.ast_mode = sm4925;
            self.ast_restore(sv4924);
            let t4922 = if l4923 < 0 { q4915 } else { -1 };
            q4915 = t4922;
        }
        if q4915 >= 0 {
            let t4926 = self.r_nucleus(s, q4915);
            q4915 = t4926;
        }
        if q4915 >= 0 {
            let sv4929 = self.ast_checkpoint();
            let sm4930 = self.ast_mode;
            self.ast_mode = false;
            let l4928 = self.r_cmevla(s, q4915);
            self.ast_mode = sm4930;
            self.ast_restore(sv4929);
            let t4927 = if l4928 < 0 { q4915 } else { -1 };
            q4915 = t4927;
        }
        if q4915 >= 0 {
            let sv4933 = self.ast_checkpoint();
            let sm4934 = self.ast_mode;
            self.ast_mode = false;
            let l4932 = self.r_post_word(s, q4915);
            self.ast_mode = sm4934;
            self.ast_restore(sv4933);
            let t4931 = if l4932 >= 0 { q4915 } else { -1 };
            q4915 = t4931;
        }
        if q4915 < 0 { self.ast_restore(sv4916); }
        let res = q4915;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    fn r_stressed_syllable(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 256);
        let memo_key = self.memo_key(pos, 256);
        if let Some(v) = self.memo_get_pure(memo_idx, memo_key) { return v; }
        let mut res: i32 = -1;
        let sv4936 = self.ast_checkpoint();
        let mut q4937: i32 = pos;
        let sv4938 = self.ast_checkpoint();
        let sv4941 = self.ast_checkpoint();
        let sm4942 = self.ast_mode;
        self.ast_mode = false;
        let l4940 = self.r_stressed(s, q4937);
        self.ast_mode = sm4942;
        self.ast_restore(sv4941);
        let t4939 = if l4940 >= 0 { q4937 } else { -1 };
        q4937 = t4939;
        if q4937 >= 0 {
            let t4943 = self.r_syllable(s, q4937);
            q4937 = t4943;
        }
        if q4937 < 0 { self.ast_restore(sv4938); }
        let a4935 = q4937;
        if a4935 < 0 { self.ast_restore(sv4936); }
        res = a4935;
        if res < 0 {
            let sv4945 = self.ast_checkpoint();
            let mut q4946: i32 = pos;
            let sv4947 = self.ast_checkpoint();
            let t4948 = self.r_syllable(s, q4946);
            q4946 = t4948;
            if q4946 >= 0 {
                let sv4951 = self.ast_checkpoint();
                let sm4952 = self.ast_mode;
                self.ast_mode = false;
                let l4950 = self.r_stress(s, q4946);
                self.ast_mode = sm4952;
                self.ast_restore(sv4951);
                let t4949 = if l4950 >= 0 { q4946 } else { -1 };
                q4946 = t4949;
            }
            if q4946 < 0 { self.ast_restore(sv4947); }
            let a4944 = q4946;
            if a4944 < 0 { self.ast_restore(sv4945); }
            res = a4944;
        }
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    fn r_stressed_diphthong(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 254);
        let memo_key = self.memo_key(pos, 254);
        if let Some(v) = self.memo_get_pure(memo_idx, memo_key) { return v; }
        let mut res: i32 = -1;
        let sv4954 = self.ast_checkpoint();
        let mut q4955: i32 = pos;
        let sv4956 = self.ast_checkpoint();
        let sv4959 = self.ast_checkpoint();
        let sm4960 = self.ast_mode;
        self.ast_mode = false;
        let l4958 = self.r_stressed(s, q4955);
        self.ast_mode = sm4960;
        self.ast_restore(sv4959);
        let t4957 = if l4958 >= 0 { q4955 } else { -1 };
        q4955 = t4957;
        if q4955 >= 0 {
            let t4961 = self.r_falling_diphthong(s, q4955);
            q4955 = t4961;
        }
        if q4955 < 0 { self.ast_restore(sv4956); }
        let a4953 = q4955;
        if a4953 < 0 { self.ast_restore(sv4954); }
        res = a4953;
        if res < 0 {
            let sv4963 = self.ast_checkpoint();
            let mut q4964: i32 = pos;
            let sv4965 = self.ast_checkpoint();
            let t4966 = self.r_falling_diphthong(s, q4964);
            q4964 = t4966;
            if q4964 >= 0 {
                let sv4969 = self.ast_checkpoint();
                let sm4970 = self.ast_mode;
                self.ast_mode = false;
                let l4968 = self.r_stress(s, q4964);
                self.ast_mode = sm4970;
                self.ast_restore(sv4969);
                let t4967 = if l4968 >= 0 { q4964 } else { -1 };
                q4964 = t4967;
            }
            if q4964 < 0 { self.ast_restore(sv4965); }
            let a4962 = q4964;
            if a4962 < 0 { self.ast_restore(sv4963); }
            res = a4962;
        }
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    fn r_stressed_vowel(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 257);
        let memo_key = self.memo_key(pos, 257);
        if let Some(v) = self.memo_get_pure(memo_idx, memo_key) { return v; }
        let mut res: i32 = -1;
        let sv4972 = self.ast_checkpoint();
        let mut q4973: i32 = pos;
        let sv4974 = self.ast_checkpoint();
        let sv4977 = self.ast_checkpoint();
        let sm4978 = self.ast_mode;
        self.ast_mode = false;
        let l4976 = self.r_stressed(s, q4973);
        self.ast_mode = sm4978;
        self.ast_restore(sv4977);
        let t4975 = if l4976 >= 0 { q4973 } else { -1 };
        q4973 = t4975;
        if q4973 >= 0 {
            let t4979 = self.r_vowel(s, q4973);
            q4973 = t4979;
        }
        if q4973 < 0 { self.ast_restore(sv4974); }
        let a4971 = q4973;
        if a4971 < 0 { self.ast_restore(sv4972); }
        res = a4971;
        if res < 0 {
            let sv4981 = self.ast_checkpoint();
            let mut q4982: i32 = pos;
            let sv4983 = self.ast_checkpoint();
            let t4984 = self.r_vowel(s, q4982);
            q4982 = t4984;
            if q4982 >= 0 {
                let sv4987 = self.ast_checkpoint();
                let sm4988 = self.ast_mode;
                self.ast_mode = false;
                let l4986 = self.r_stress(s, q4982);
                self.ast_mode = sm4988;
                self.ast_restore(sv4987);
                let t4985 = if l4986 >= 0 { q4982 } else { -1 };
                q4982 = t4985;
            }
            if q4982 < 0 { self.ast_restore(sv4983); }
            let a4980 = q4982;
            if a4980 < 0 { self.ast_restore(sv4981); }
            res = a4980;
        }
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    fn r_unstressed_syllable(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 290);
        let memo_key = self.memo_key(pos, 290);
        if let Some(v) = self.memo_get_pure(memo_idx, memo_key) { return v; }
        let mut res: i32 = -1;
        let sv4990 = self.ast_checkpoint();
        let mut q4991: i32 = pos;
        let sv4992 = self.ast_checkpoint();
        let t4993 = self.r_onset(s, q4991);
        q4991 = t4993;
        if q4991 >= 0 {
            let sv4996 = self.ast_checkpoint();
            let sm4997 = self.ast_mode;
            self.ast_mode = false;
            let l4995 = self.r_y(s, q4991);
            self.ast_mode = sm4997;
            self.ast_restore(sv4996);
            let t4994 = if l4995 < 0 { q4991 } else { -1 };
            q4991 = t4994;
        }
        if q4991 >= 0 {
            let sv5000 = self.ast_checkpoint();
            let sm5001 = self.ast_mode;
            self.ast_mode = false;
            let l4999 = self.r_stressed(s, q4991);
            self.ast_mode = sm5001;
            self.ast_restore(sv5000);
            let t4998 = if l4999 < 0 { q4991 } else { -1 };
            q4991 = t4998;
        }
        if q4991 >= 0 {
            let t5002 = self.r_nucleus(s, q4991);
            q4991 = t5002;
        }
        if q4991 >= 0 {
            let sv5005 = self.ast_checkpoint();
            let sm5006 = self.ast_mode;
            self.ast_mode = false;
            let l5004 = self.r_stress(s, q4991);
            self.ast_mode = sm5006;
            self.ast_restore(sv5005);
            let t5003 = if l5004 < 0 { q4991 } else { -1 };
            q4991 = t5003;
        }
        if q4991 >= 0 {
            let mut r5008: i32 = q4991;
            let sv5011 = self.ast_checkpoint();
            let n5010 = self.r_coda(s, r5008);
            if n5010 < 0 { self.ast_restore(sv5011); }
            let t5007 = if n5010 >= 0 { n5010 } else { r5008 };
            q4991 = t5007;
        }
        if q4991 < 0 { self.ast_restore(sv4992); }
        let a4989 = q4991;
        if a4989 < 0 { self.ast_restore(sv4990); }
        res = a4989;
        if res < 0 {
            let sv5013 = self.ast_checkpoint();
            let a5012 = self.r_consonantal_syllable(s, pos);
            if a5012 < 0 { self.ast_restore(sv5013); }
            res = a5012;
        }
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    fn r_unstressed_diphthong(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 289);
        let memo_key = self.memo_key(pos, 289);
        if let Some(v) = self.memo_get_pure(memo_idx, memo_key) { return v; }
        let mut q5014: i32 = pos;
        let sv5015 = self.ast_checkpoint();
        let sv5018 = self.ast_checkpoint();
        let sm5019 = self.ast_mode;
        self.ast_mode = false;
        let l5017 = self.r_stressed(s, q5014);
        self.ast_mode = sm5019;
        self.ast_restore(sv5018);
        let t5016 = if l5017 < 0 { q5014 } else { -1 };
        q5014 = t5016;
        if q5014 >= 0 {
            let t5020 = self.r_falling_diphthong(s, q5014);
            q5014 = t5020;
        }
        if q5014 >= 0 {
            let sv5023 = self.ast_checkpoint();
            let sm5024 = self.ast_mode;
            self.ast_mode = false;
            let l5022 = self.r_stress(s, q5014);
            self.ast_mode = sm5024;
            self.ast_restore(sv5023);
            let t5021 = if l5022 < 0 { q5014 } else { -1 };
            q5014 = t5021;
        }
        if q5014 < 0 { self.ast_restore(sv5015); }
        let res = q5014;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    fn r_unstressed_vowel(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 291);
        let memo_key = self.memo_key(pos, 291);
        if let Some(v) = self.memo_get_pure(memo_idx, memo_key) { return v; }
        let mut q5025: i32 = pos;
        let sv5026 = self.ast_checkpoint();
        let sv5029 = self.ast_checkpoint();
        let sm5030 = self.ast_mode;
        self.ast_mode = false;
        let l5028 = self.r_stressed(s, q5025);
        self.ast_mode = sm5030;
        self.ast_restore(sv5029);
        let t5027 = if l5028 < 0 { q5025 } else { -1 };
        q5025 = t5027;
        if q5025 >= 0 {
            let t5031 = self.r_vowel(s, q5025);
            q5025 = t5031;
        }
        if q5025 >= 0 {
            let sv5034 = self.ast_checkpoint();
            let sm5035 = self.ast_mode;
            self.ast_mode = false;
            let l5033 = self.r_stress(s, q5025);
            self.ast_mode = sm5035;
            self.ast_restore(sv5034);
            let t5032 = if l5033 < 0 { q5025 } else { -1 };
            q5025 = t5032;
        }
        if q5025 < 0 { self.ast_restore(sv5026); }
        let res = q5025;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    fn r_stress(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 249);
        let memo_key = self.memo_key(pos, 249);
        if let Some(v) = self.memo_get_pure(memo_idx, memo_key) { return v; }
        let mut q5036: i32 = pos;
        let sv5037 = self.ast_checkpoint();
        let mut r5039: i32 = q5036;
        let sa5043 = self.ast_checkpoint();
        let mut k5040: i32 = 0;
        loop {
            let sv5042 = self.ast_checkpoint();
            let mut q5044: i32 = r5039;
            let sv5045 = self.ast_checkpoint();
            let sv5048 = self.ast_checkpoint();
            let sm5049 = self.ast_mode;
            self.ast_mode = false;
            let l5047 = self.r_syllable(s, q5044);
            self.ast_mode = sm5049;
            self.ast_restore(sv5048);
            let t5046 = if l5047 < 0 { q5044 } else { -1 };
            q5044 = t5046;
            if q5044 >= 0 {
                let mut t5050: i32 = -1;
                let sv5052 = self.ast_checkpoint();
                let a5051 = self.r_consonant(s, q5044);
                if a5051 < 0 { self.ast_restore(sv5052); }
                t5050 = a5051;
                if t5050 < 0 {
                    let sv5054 = self.ast_checkpoint();
                    let a5053 = self.r_glide(s, q5044);
                    if a5053 < 0 { self.ast_restore(sv5054); }
                    t5050 = a5053;
                }
                q5044 = t5050;
            }
            if q5044 < 0 { self.ast_restore(sv5045); }
            let n5041 = q5044;
            if n5041 < 0 || n5041 == r5039 { self.ast_restore(sv5042); break; }
            r5039 = n5041; k5040 += 1;
        }
        let t5038 = r5039;
        q5036 = t5038;
        if q5036 >= 0 {
            let mut r5056: i32 = q5036;
            let sv5059 = self.ast_checkpoint();
            let n5058 = self.r_y(s, r5056);
            if n5058 < 0 { self.ast_restore(sv5059); }
            let t5055 = if n5058 >= 0 { n5058 } else { r5056 };
            q5036 = t5055;
        }
        if q5036 >= 0 {
            let t5060 = self.r_syllable(s, q5036);
            q5036 = t5060;
        }
        if q5036 >= 0 {
            let t5061 = self.r_pause(s, q5036);
            q5036 = t5061;
        }
        if q5036 < 0 { self.ast_restore(sv5037); }
        let res = q5036;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline]
    fn r_any_syllable(&mut self, s: &[u8], pos: i32) -> i32 {
        if !self.enter_recursive_rule() { return -1; }
        let res = self.r_any_syllable_impl(s, pos);
        self.recursion_depth -= 1;
        res
    }
    fn r_any_syllable_impl(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 134);
        let memo_key = self.memo_key(pos, 134);
        if let Some(v) = self.memo_get_pure(memo_idx, memo_key) { return v; }
        let mut res: i32 = -1;
        let sv5063 = self.ast_checkpoint();
        let mut q5064: i32 = pos;
        let sv5065 = self.ast_checkpoint();
        let mut r5067: i32 = q5064;
        let sv5070 = self.ast_checkpoint();
        let n5069 = self.r_onset(s, r5067);
        if n5069 < 0 { self.ast_restore(sv5070); }
        let t5066 = if n5069 >= 0 { n5069 } else { r5067 };
        q5064 = t5066;
        if q5064 >= 0 {
            let t5071 = self.r_nucleus(s, q5064);
            q5064 = t5071;
        }
        if q5064 >= 0 {
            let mut r5073: i32 = q5064;
            let sv5076 = self.ast_checkpoint();
            let n5075 = self.r_coda(s, r5073);
            if n5075 < 0 { self.ast_restore(sv5076); }
            let t5072 = if n5075 >= 0 { n5075 } else { r5073 };
            q5064 = t5072;
        }
        if q5064 < 0 { self.ast_restore(sv5065); }
        let a5062 = q5064;
        if a5062 < 0 { self.ast_restore(sv5063); }
        res = a5062;
        if res < 0 {
            let sv5078 = self.ast_checkpoint();
            let a5077 = self.r_consonantal_syllable(s, pos);
            if a5077 < 0 { self.ast_restore(sv5078); }
            res = a5077;
        }
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    fn r_syllable(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 271);
        let memo_key = self.memo_key(pos, 271);
        if let Some(v) = self.memo_get_pure(memo_idx, memo_key) { return v; }
        let mut q5079: i32 = pos;
        let sv5080 = self.ast_checkpoint();
        let t5081 = self.r_onset(s, q5079);
        q5079 = t5081;
        if q5079 >= 0 {
            let sv5084 = self.ast_checkpoint();
            let sm5085 = self.ast_mode;
            self.ast_mode = false;
            let l5083 = self.r_y(s, q5079);
            self.ast_mode = sm5085;
            self.ast_restore(sv5084);
            let t5082 = if l5083 < 0 { q5079 } else { -1 };
            q5079 = t5082;
        }
        if q5079 >= 0 {
            let t5086 = self.r_nucleus(s, q5079);
            q5079 = t5086;
        }
        if q5079 >= 0 {
            let mut r5088: i32 = q5079;
            let sv5091 = self.ast_checkpoint();
            let n5090 = self.r_coda(s, r5088);
            if n5090 < 0 { self.ast_restore(sv5091); }
            let t5087 = if n5090 >= 0 { n5090 } else { r5088 };
            q5079 = t5087;
        }
        if q5079 < 0 { self.ast_restore(sv5080); }
        let res = q5079;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    fn r_consonantal_syllable(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 153);
        let memo_key = self.memo_key(pos, 153);
        if let Some(v) = self.memo_get_pure(memo_idx, memo_key) { return v; }
        let mut q5092: i32 = pos;
        let sv5093 = self.ast_checkpoint();
        let t5094 = self.r_consonant(s, q5092);
        q5092 = t5094;
        if q5092 >= 0 {
            let sv5097 = self.ast_checkpoint();
            let sm5098 = self.ast_mode;
            self.ast_mode = false;
            let l5096 = self.r_syllabic(s, q5092);
            self.ast_mode = sm5098;
            self.ast_restore(sv5097);
            let t5095 = if l5096 >= 0 { q5092 } else { -1 };
            q5092 = t5095;
        }
        if q5092 >= 0 {
            let t5099 = self.r_coda(s, q5092);
            q5092 = t5099;
        }
        if q5092 < 0 { self.ast_restore(sv5093); }
        let res = q5092;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    fn r_coda(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 151);
        let memo_key = self.memo_key(pos, 151);
        if let Some(v) = self.memo_get_pure(memo_idx, memo_key) { return v; }
        let mut res: i32 = -1;
        let sv5101 = self.ast_checkpoint();
        let mut q5102: i32 = pos;
        let sv5103 = self.ast_checkpoint();
        let sv5106 = self.ast_checkpoint();
        let sm5107 = self.ast_mode;
        self.ast_mode = false;
        let l5105 = self.r_any_syllable(s, q5102);
        self.ast_mode = sm5107;
        self.ast_restore(sv5106);
        let t5104 = if l5105 < 0 { q5102 } else { -1 };
        q5102 = t5104;
        if q5102 >= 0 {
            let t5108 = self.r_consonant(s, q5102);
            q5102 = t5108;
        }
        if q5102 >= 0 {
            let sv5111 = self.ast_checkpoint();
            let sm5112 = self.ast_mode;
            self.ast_mode = false;
            let l5110 = self.r_any_syllable(s, q5102);
            self.ast_mode = sm5112;
            self.ast_restore(sv5111);
            let t5109 = if l5110 >= 0 { q5102 } else { -1 };
            q5102 = t5109;
        }
        if q5102 < 0 { self.ast_restore(sv5103); }
        let a5100 = q5102;
        if a5100 < 0 { self.ast_restore(sv5101); }
        res = a5100;
        if res < 0 {
            let sv5114 = self.ast_checkpoint();
            let mut q5115: i32 = pos;
            let sv5116 = self.ast_checkpoint();
            let mut r5118: i32 = q5115;
            let sv5121 = self.ast_checkpoint();
            let n5120 = self.r_syllabic(s, r5118);
            if n5120 < 0 { self.ast_restore(sv5121); }
            let t5117 = if n5120 >= 0 { n5120 } else { r5118 };
            q5115 = t5117;
            if q5115 >= 0 {
                let mut r5123: i32 = q5115;
                let sv5126 = self.ast_checkpoint();
                let n5125 = self.r_consonant(s, r5123);
                if n5125 < 0 { self.ast_restore(sv5126); }
                let t5122 = if n5125 >= 0 { n5125 } else { r5123 };
                q5115 = t5122;
            }
            if q5115 >= 0 {
                let sv5129 = self.ast_checkpoint();
                let sm5130 = self.ast_mode;
                self.ast_mode = false;
                let l5128 = self.r_pause(s, q5115);
                self.ast_mode = sm5130;
                self.ast_restore(sv5129);
                let t5127 = if l5128 >= 0 { q5115 } else { -1 };
                q5115 = t5127;
            }
            if q5115 < 0 { self.ast_restore(sv5116); }
            let a5113 = q5115;
            if a5113 < 0 { self.ast_restore(sv5114); }
            res = a5113;
        }
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_onset(&mut self, s: &[u8], pos: i32) -> i32 {
        let len = s.len();
        let mut p = pos as usize;
        if p >= len { return -1; }
        if s[p] == b',' {
            p += 1;
            if p >= len { return -1; }
        }
        let pi = p as i32;
        let b = s[p];
        if b == b',' || (CHAR_FLAGS[b as usize] & F_H) != 0 {
            let r = self.r_h(s, pi);
            if r >= 0 { return r; }
        }
        let c = b | 32;
        if c == b'i' || c == b'u' {
            let r = self.r_glide(s, pi);
            if r >= 0 { return r; }
        }
        self.r_initial(s, pi)
    }
    #[inline(always)]
    fn r_initial(&mut self, s: &[u8], pos: i32) -> i32 {
        let p = pos as usize;
        if p >= s.len() { return -1; }
        let b = s[p];
        if b != b',' && (CHAR_FLAGS[b as usize] & F_CONS) == 0 { return -1; }
        let mut r = self.r_initial_triple(s, pos);
        if r < 0 { r = self.r_initial_pair(s, pos); }
        if r < 0 { r = self.r_consonant(s, pos); }
        if r >= 0 && self.r_consonant(s, r) < 0 && self.r_glide(s, r) < 0 { r } else { -1 }
    }
    #[inline(always)]
    fn r_initial_triple(&mut self, s: &[u8], pos: i32) -> i32 {
        let p = pos as usize;
        if p + 2 >= s.len() || !is_sibilant_byte(s[p]) { return -1; }
        if self.r_consonant(s, pos) < 0 { return -1; }
        let p1 = pos + 1;
        if self.r_initial_pair(s, p1) < 0 { return -1; }
        let p2 = self.r_consonant(s, p1);
        if p2 < 0 { return -1; }
        self.r_consonant(s, p2)
    }
    #[inline(always)]
    fn r_initial_pair(&mut self, s: &[u8], pos: i32) -> i32 {
        let p = pos as usize;
        if p + 1 >= s.len() { return -1; }
        let b0 = s[p];
        let b1 = s[p + 1];
        if (CHAR_FLAGS[b0 as usize] & F_CONS) == 0 || (CHAR_FLAGS[b1 as usize] & F_CONS) == 0 {
            return -1;
        }
        if (INITIAL_PAIR_MASK[(b0 & 31) as usize] & (1u32 << (b1 & 31))) == 0 {
            return -1;
        }
        if self.r_consonant(s, pos + 2) < 0 { pos + 2 } else { -1 }
    }
    #[inline(always)]
    fn r_nucleus(&mut self, s: &[u8], pos: i32) -> i32 {
        let p = pos as usize;
        let len = s.len();
        if p >= len || (CHAR_FLAGS[s[p] as usize] & F_VY) == 0 { return -1; }
        if p + 1 >= len || (CHAR_FLAGS[s[p + 1] as usize] & F_VY) == 0 { return pos + 1; }
        if p + 2 >= len || (CHAR_FLAGS[s[p + 2] as usize] & F_VY) == 0 {
            return if is_d_pair(s[p], s[p + 1]) { pos + 2 } else { -1 };
        }
        let n = eval_vy_run(s, p).4;
        if n != 0 { pos + n } else { -1 }
    }
    fn r_nucleus_impl(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 201);
        let memo_key = self.memo_key(pos, 201);
        if let Some(v) = self.memo_get_pure(memo_idx, memo_key) { return v; }
        let mut res: i32 = -1;
        let sv5471 = self.ast_checkpoint();
        let a5470 = self.r_vowel(s, pos);
        if a5470 < 0 { self.ast_restore(sv5471); }
        res = a5470;
        if res < 0 {
            let sv5473 = self.ast_checkpoint();
            let a5472 = self.r_diphthong(s, pos);
            if a5472 < 0 { self.ast_restore(sv5473); }
            res = a5472;
        }
        if res < 0 {
            let sv5475 = self.ast_checkpoint();
            let mut q5476: i32 = pos;
            let sv5477 = self.ast_checkpoint();
            let t5478 = self.r_y(s, q5476);
            q5476 = t5478;
            if q5476 >= 0 {
                let sv5481 = self.ast_checkpoint();
                let sm5482 = self.ast_mode;
                self.ast_mode = false;
                let l5480 = self.r_nucleus(s, q5476);
                self.ast_mode = sm5482;
                self.ast_restore(sv5481);
                let t5479 = if l5480 < 0 { q5476 } else { -1 };
                q5476 = t5479;
            }
            if q5476 < 0 { self.ast_restore(sv5477); }
            let a5474 = q5476;
            if a5474 < 0 { self.ast_restore(sv5475); }
            res = a5474;
        }
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_glide(&mut self, s: &[u8], pos: i32) -> i32 {
        let p = pos as usize;
        let len = s.len();
        if p + 1 >= len { return -1; }
        let c0 = s[p] | 32;
        if c0 != b'i' && c0 != b'u' { return -1; }
        if (CHAR_FLAGS[s[p + 1] as usize] & F_VY) == 0 { return -1; }
        if p + 2 >= len || (CHAR_FLAGS[s[p + 2] as usize] & F_VY) == 0 { return pos + 1; }
        if eval_vy_run(s, p).5 { pos + 1 } else { -1 }
    }
    fn r_glide_impl(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 171);
        let memo_key = self.memo_key(pos, 171);
        if let Some(v) = self.memo_get_pure(memo_idx, memo_key) { return v; }
        let mut q5483: i32 = pos;
        let sv5484 = self.ast_checkpoint();
        let mut t5485: i32 = -1;
        let sv5487 = self.ast_checkpoint();
        let a5486: i32 = if (q5483 as usize) < s.len() && (s[q5483 as usize] | 32) == 105 { q5483 + 1 } else { -1 };
        if a5486 < 0 { self.ast_restore(sv5487); }
        t5485 = a5486;
        if t5485 < 0 {
            let sv5489 = self.ast_checkpoint();
            let a5488: i32 = if (q5483 as usize) < s.len() && (s[q5483 as usize] | 32) == 117 { q5483 + 1 } else { -1 };
            if a5488 < 0 { self.ast_restore(sv5489); }
            t5485 = a5488;
        }
        q5483 = t5485;
        if q5483 >= 0 {
            let sv5492 = self.ast_checkpoint();
            let sm5493 = self.ast_mode;
            self.ast_mode = false;
            let l5491 = self.r_nucleus(s, q5483);
            self.ast_mode = sm5493;
            self.ast_restore(sv5492);
            let t5490 = if l5491 >= 0 { q5483 } else { -1 };
            q5483 = t5490;
        }
        if q5483 >= 0 {
            let sv5496 = self.ast_checkpoint();
            let sm5497 = self.ast_mode;
            self.ast_mode = false;
            let l5495 = self.r_glide(s, q5483);
            self.ast_mode = sm5497;
            self.ast_restore(sv5496);
            let t5494 = if l5495 < 0 { q5483 } else { -1 };
            q5483 = t5494;
        }
        if q5483 < 0 { self.ast_restore(sv5484); }
        let res = q5483;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_falling_diphthong(&mut self, s: &[u8], pos: i32) -> i32 {
        let p = pos as usize;
        let len = s.len();
        if p + 1 >= len || !is_fd_pair(s[p], s[p + 1]) { return -1; }
        if p + 2 >= len || (CHAR_FLAGS[s[p + 2] as usize] & F_VY) == 0 { return pos + 2; }
        if eval_vy_run(s, p).2 { pos + 2 } else { -1 }
    }
    #[inline(always)]
    fn r_diphthong(&mut self, s: &[u8], pos: i32) -> i32 {
        let p = pos as usize;
        let len = s.len();
        if p + 1 >= len || !is_d_pair(s[p], s[p + 1]) { return -1; }
        if p + 2 >= len || (CHAR_FLAGS[s[p + 2] as usize] & F_VY) == 0 { return pos + 2; }
        if eval_vy_run(s, p).3 { pos + 2 } else { -1 }
    }
    #[inline(always)]
    fn r_vowel(&mut self, s: &[u8], pos: i32) -> i32 {
        let p = pos as usize;
        let len = s.len();
        if p >= len || (CHAR_FLAGS[s[p] as usize] & F_VOWEL) == 0 { return -1; }
        if p + 1 >= len || (CHAR_FLAGS[s[p + 1] as usize] & F_VY) == 0 { return pos + 1; }
        if p + 2 >= len || (CHAR_FLAGS[s[p + 2] as usize] & F_VY) == 0 { return -1; }
        if eval_vy_run(s, p).0 { pos + 1 } else { -1 }
    }
    #[inline(always)]
    fn r_a(&mut self, s: &[u8], pos: i32) -> i32 {
        let res: i32 = if (pos as usize) < s.len() && (s[pos as usize] | 32) == 97 { pos + 1 } else { -1 };
        res
    }
    #[inline(always)]
    fn r_e(&mut self, s: &[u8], pos: i32) -> i32 {
        let res: i32 = if (pos as usize) < s.len() && (s[pos as usize] | 32) == 101 { pos + 1 } else { -1 };
        res
    }
    #[inline(always)]
    fn r_i(&mut self, s: &[u8], pos: i32) -> i32 {
        let res: i32 = if (pos as usize) < s.len() && (s[pos as usize] | 32) == 105 { pos + 1 } else { -1 };
        res
    }
    #[inline(always)]
    fn r_o(&mut self, s: &[u8], pos: i32) -> i32 {
        let res: i32 = if (pos as usize) < s.len() && (s[pos as usize] | 32) == 111 { pos + 1 } else { -1 };
        res
    }
    #[inline(always)]
    fn r_u(&mut self, s: &[u8], pos: i32) -> i32 {
        let res: i32 = if (pos as usize) < s.len() && (s[pos as usize] | 32) == 117 { pos + 1 } else { -1 };
        res
    }
    #[inline(always)]
    fn r_y(&mut self, s: &[u8], pos: i32) -> i32 {
        let p = pos as usize;
        let len = s.len();
        if p >= len || (s[p] | 32) != b'y' { return -1; }
        if p + 1 >= len || (CHAR_FLAGS[s[p + 1] as usize] & F_VY) == 0 { return pos + 1; }
        if p + 2 >= len || (CHAR_FLAGS[s[p + 2] as usize] & F_VY) == 0 {
            return if (s[p + 1] | 32) == b'y' { pos + 1 } else { -1 };
        }
        if eval_vy_run(s, p).1 { pos + 1 } else { -1 }
    }
    fn r_y_impl(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 294);
        let memo_key = self.memo_key(pos, 294);
        if let Some(v) = self.memo_get_pure(memo_idx, memo_key) { return v; }
        let mut q5625: i32 = pos;
        let sv5626 = self.ast_checkpoint();
        let t5627: i32 = if (q5625 as usize) < s.len() && (s[q5625 as usize] | 32) == 121 { q5625 + 1 } else { -1 };
        q5625 = t5627;
        if q5625 >= 0 {
            let sv5630 = self.ast_checkpoint();
            let sm5631 = self.ast_mode;
            self.ast_mode = false;
            let mut q5632: i32 = q5625;
            let sv5633 = self.ast_checkpoint();
            let sv5636 = self.ast_checkpoint();
            let sm5637 = self.ast_mode;
            self.ast_mode = false;
            let l5635 = self.r_y(s, q5632);
            self.ast_mode = sm5637;
            self.ast_restore(sv5636);
            let t5634 = if l5635 < 0 { q5632 } else { -1 };
            q5632 = t5634;
            if q5632 >= 0 {
                let t5638 = self.r_nucleus(s, q5632);
                q5632 = t5638;
            }
            if q5632 < 0 { self.ast_restore(sv5633); }
            let l5629 = q5632;
            self.ast_mode = sm5631;
            self.ast_restore(sv5630);
            let t5628 = if l5629 < 0 { q5625 } else { -1 };
            q5625 = t5628;
        }
        if q5625 < 0 { self.ast_restore(sv5626); }
        let res = q5625;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_cluster(&mut self, s: &[u8], pos: i32) -> i32 {
        let c1 = self.r_consonant(s, pos);
        if c1 < 0 { return -1; }
        let mut cur = self.r_consonant(s, c1);
        if cur < 0 { return -1; }
        loop {
            let n = self.r_consonant(s, cur);
            if n < 0 { return cur; }
            cur = n;
        }
    }
    #[inline(always)]
    fn r_forbidden_pair(&mut self, s: &[u8], pos: i32) -> i32 {
        let p = pos as usize;
        if p + 1 >= s.len() { return -1; }
        let b0 = s[p];
        let b1 = s[p + 1];
        if (CHAR_FLAGS[b0 as usize] & F_CONS) != 0 && (CHAR_FLAGS[b1 as usize] & F_CONS) != 0 {
            if (FORBIDDEN_PAIR_MASK[(b0 & 31) as usize] & (1u32 << (b1 & 31))) != 0 {
                return pos + 2;
            }
        }
        -1
    }
    #[inline(always)]
    fn r_forbidden_triple(&mut self, s: &[u8], pos: i32) -> i32 {
        let p = pos as usize;
        if p + 2 >= s.len() { return -1; }
        if (s[p] | 32) == b'n' {
            let c1 = s[p + 1] | 32;
            let c2 = s[p + 2] | 32;
            if (c1 == b'd' && (c2 == b'j' || c2 == b'z')) || (c1 == b't' && (c2 == b'c' || c2 == b's')) {
                return pos + 3;
            }
        }
        -1
    }
    #[inline(always)]
    fn r_consonant(&mut self, s: &[u8], pos: i32) -> i32 {
        let len = s.len();
        let mut p = pos as usize;
        if p >= len { return -1; }
        if s[p] == b',' {
            p += 1;
            if p >= len { return -1; }
        }
        let b0 = s[p];
        if (CHAR_FLAGS[b0 as usize] & F_CONS) == 0 { return -1; }
        if p + 1 < len {
            let b1 = s[p + 1];
            if (CHAR_FLAGS[b1 as usize] & F_CONS) != 0 {
                if (FORBIDDEN_PAIR_MASK[(b0 & 31) as usize] & (1u32 << (b1 & 31))) != 0 {
                    return -1;
                }
                if (b0 | 32) == b'n' && p + 2 < len {
                    let c1 = b1 | 32;
                    let c2 = s[p + 2] | 32;
                    if (c1 == b'd' && (c2 == b'j' || c2 == b'z')) || (c1 == b't' && (c2 == b'c' || c2 == b's')) {
                        return -1;
                    }
                }
            }
        }
        (p + 1) as i32
    }
    #[inline(always)]
    fn r_syllabic(&mut self, s: &[u8], pos: i32) -> i32 {
        let p = pos as usize;
        if p < s.len() && (CHAR_FLAGS[s[p] as usize] & F_SYLLABIC) != 0 { pos + 1 } else { -1 }
    }
    #[inline(always)]
    fn r_voiced(&mut self, s: &[u8], pos: i32) -> i32 {
        let p = pos as usize;
        if p < s.len() && (CHAR_FLAGS[s[p] as usize] & F_VOICED) != 0 { pos + 1 } else { -1 }
    }
    #[inline(always)]
    fn r_unvoiced(&mut self, s: &[u8], pos: i32) -> i32 {
        let p = pos as usize;
        if p < s.len() && (CHAR_FLAGS[s[p] as usize] & F_UNVOICED) != 0 { pos + 1 } else { -1 }
    }
    #[inline(always)]
    fn r_sibilant(&mut self, s: &[u8], pos: i32) -> i32 {
        let p = pos as usize;
        if p < s.len() && is_sibilant_byte(s[p]) { pos + 1 } else { -1 }
    }
    #[inline(always)]
    fn r_b(&mut self, s: &[u8], pos: i32) -> i32 {
        let res: i32 = if (pos as usize) < s.len() && (s[pos as usize] | 32) == 98 { pos + 1 } else { -1 };
        res
    }
    #[inline(always)]
    fn r_c(&mut self, s: &[u8], pos: i32) -> i32 {
        let res: i32 = if (pos as usize) < s.len() && (s[pos as usize] | 32) == 99 { pos + 1 } else { -1 };
        res
    }
    #[inline(always)]
    fn r_d(&mut self, s: &[u8], pos: i32) -> i32 {
        let res: i32 = if (pos as usize) < s.len() && (s[pos as usize] | 32) == 100 { pos + 1 } else { -1 };
        res
    }
    #[inline(always)]
    fn r_f(&mut self, s: &[u8], pos: i32) -> i32 {
        let res: i32 = if (pos as usize) < s.len() && (s[pos as usize] | 32) == 102 { pos + 1 } else { -1 };
        res
    }
    #[inline(always)]
    fn r_g(&mut self, s: &[u8], pos: i32) -> i32 {
        let res: i32 = if (pos as usize) < s.len() && (s[pos as usize] | 32) == 103 { pos + 1 } else { -1 };
        res
    }
    #[inline(always)]
    fn r_j(&mut self, s: &[u8], pos: i32) -> i32 {
        let res: i32 = if (pos as usize) < s.len() && (s[pos as usize] | 32) == 106 { pos + 1 } else { -1 };
        res
    }
    #[inline(always)]
    fn r_k(&mut self, s: &[u8], pos: i32) -> i32 {
        let res: i32 = if (pos as usize) < s.len() && (s[pos as usize] | 32) == 107 { pos + 1 } else { -1 };
        res
    }
    #[inline(always)]
    fn r_l(&mut self, s: &[u8], pos: i32) -> i32 {
        let res: i32 = if (pos as usize) < s.len() && (s[pos as usize] | 32) == 108 { pos + 1 } else { -1 };
        res
    }
    #[inline(always)]
    fn r_m(&mut self, s: &[u8], pos: i32) -> i32 {
        let res: i32 = if (pos as usize) < s.len() && (s[pos as usize] | 32) == 109 { pos + 1 } else { -1 };
        res
    }
    #[inline(always)]
    fn r_n(&mut self, s: &[u8], pos: i32) -> i32 {
        let res: i32 = if (pos as usize) < s.len() && (s[pos as usize] | 32) == 110 { pos + 1 } else { -1 };
        res
    }
    #[inline(always)]
    fn r_p(&mut self, s: &[u8], pos: i32) -> i32 {
        let res: i32 = if (pos as usize) < s.len() && (s[pos as usize] | 32) == 112 { pos + 1 } else { -1 };
        res
    }
    #[inline(always)]
    fn r_r(&mut self, s: &[u8], pos: i32) -> i32 {
        let res: i32 = if (pos as usize) < s.len() && (s[pos as usize] | 32) == 114 { pos + 1 } else { -1 };
        res
    }
    #[inline(always)]
    fn r_s(&mut self, s: &[u8], pos: i32) -> i32 {
        let res: i32 = if (pos as usize) < s.len() && (s[pos as usize] | 32) == 115 { pos + 1 } else { -1 };
        res
    }
    #[inline(always)]
    fn r_t(&mut self, s: &[u8], pos: i32) -> i32 {
        let res: i32 = if (pos as usize) < s.len() && (s[pos as usize] | 32) == 116 { pos + 1 } else { -1 };
        res
    }
    #[inline(always)]
    fn r_v(&mut self, s: &[u8], pos: i32) -> i32 {
        let res: i32 = if (pos as usize) < s.len() && (s[pos as usize] | 32) == 118 { pos + 1 } else { -1 };
        res
    }
    #[inline(always)]
    fn r_x(&mut self, s: &[u8], pos: i32) -> i32 {
        let res: i32 = if (pos as usize) < s.len() && (s[pos as usize] | 32) == 120 { pos + 1 } else { -1 };
        res
    }
    #[inline(always)]
    fn r_z(&mut self, s: &[u8], pos: i32) -> i32 {
        let res: i32 = if (pos as usize) < s.len() && (s[pos as usize] | 32) == 122 { pos + 1 } else { -1 };
        res
    }
    #[inline(always)]
    fn r_h(&mut self, s: &[u8], pos: i32) -> i32 {
        let len = s.len();
        let mut p = pos as usize;
        if p >= len { return -1; }
        if s[p] == b',' {
            p += 1;
            if p >= len { return -1; }
        }
        if (CHAR_FLAGS[s[p] as usize] & F_H) == 0 { return -1; }
        let next = (p + 1) as i32;
        if self.r_nucleus(s, next) >= 0 { next } else { -1 }
    }
    #[inline(always)]
    fn r_stressed(&mut self, s: &[u8], pos: i32) -> i32 {
        let res: i32 = if (pos as usize) < s.len() && CC_LUT_1[s[pos as usize] as usize] { pos + 1 } else { -1 };
        res
    }
    #[inline(always)]
    fn r_post_word(&mut self, s: &[u8], pos: i32) -> i32 {
        let p = pos as usize;
        if p >= s.len() { return pos; }
        if (CHAR_FLAGS[s[p] as usize] & F_SPACE) != 0 {
            return self.r_pause(s, pos);
        }
        self.r_post_word_slow(s, pos)
    }
    #[inline(never)]
    fn r_post_word_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let p = pos as usize;
        let len = s.len();
        let b0 = s[p];
        let f0 = CHAR_FLAGS[b0 as usize];
        if (f0 & F_CONS) != 0 && p + 1 < len {
            let b1 = s[p + 1];
            if (CHAR_FLAGS[b1 as usize] & F_CONS) != 0
                && (FORBIDDEN_PAIR_MASK[(b0 & 31) as usize] & (1u32 << (b1 & 31))) == 0
            {
                let mut scan = p + 2;
                let mut v = 0u32;
                while scan < len {
                    let fs = CHAR_FLAGS[s[scan] as usize];
                    if (fs & F_SPACE) != 0 { break; }
                    if (fs & F_VOWEL) != 0 { v += 1; }
                    scan += 1;
                }
                if v < 2 {
                    let mut last = scan;
                    if scan < len {
                        while last > p && s[last - 1] == b',' { last -= 1; }
                    }
                    if last == p || (CHAR_FLAGS[s[last - 1] as usize] & F_CONS) == 0 {
                        return -1;
                    }
                }
            }
        }
        let memo_idx = Self::memo_idx(pos, 215);
        let memo_key = self.memo_key(pos, 215);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut res = self.r_pause(s, pos);
        if res < 0 && self.r_nucleus(s, pos) < 0 {
            let mark = self.ast_checkpoint();
            res = self.r_lojban_word(s, pos);
            if res < 0 { self.ast_restore(mark); }
        }
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_pause(&mut self, s: &[u8], pos: i32) -> i32 {
        let len = s.len();
        let mut p = pos as usize;
        if p >= len { return pos; }
        while p < len && s[p] == b',' { p += 1; }
        if p < len && (CHAR_FLAGS[s[p] as usize] & F_SPACE) != 0 {
            p += 1;
            while p < len && (CHAR_FLAGS[s[p] as usize] & F_SPACE) != 0 { p += 1; }
            return p as i32;
        }
        -1
    }
    #[inline(always)]
    fn r_initial_spaces(&mut self, s: &[u8], pos: i32) -> i32 {
        let len = s.len();
        let mut p = pos as usize;
        let mut last_ok = -1i32;
        loop {
            while p < len && s[p] == b',' { p += 1; }
            if p < len && (CHAR_FLAGS[s[p] as usize] & F_SPACE) != 0 {
                p += 1;
                last_ok = p as i32;
            } else {
                break;
            }
        }
        last_ok
    }
    #[inline(always)]
    fn r_spaces(&mut self, s: &[u8], pos: i32) -> i32 {
        let n = self.r_initial_spaces(s, pos);
        if n > pos {
            let p = n as usize;
            if p >= s.len() || (s[p] | 32) != b'y' { return n; }
        } else {
            let p = pos as usize;
            if p >= s.len() || (s[p] | 32) != b'y' { return -1; }
        }
        self.r_spaces_slow(s, pos)
    }
    #[inline(never)]
    fn r_spaces_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 243);
        let memo_key = self.memo_key(pos, 243);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut r5963: i32 = pos;
        let sa5967 = self.ast_checkpoint();
        let mut k5964: i32 = 0;
        loop {
            let sv5966 = self.ast_checkpoint();
            let mut n5965: i32 = -1;
            let sv5969 = self.ast_checkpoint();
            let a5968 = self.r_initial_spaces(s, r5963);
            if a5968 < 0 { self.ast_restore(sv5969); }
            n5965 = a5968;
            if n5965 < 0 {
                let sv5971 = self.ast_checkpoint();
                let a5970 = self.r_Y_clause(s, r5963);
                if a5970 < 0 { self.ast_restore(sv5971); }
                n5965 = a5970;
            }
            if n5965 < 0 || n5965 == r5963 { self.ast_restore(sv5966); break; }
            r5963 = n5965; k5964 += 1;
        }
        if k5964 < 1 { self.ast_restore(sa5967); }
        let res = if k5964 >= 1 { r5963 } else { -1 };
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_comma(&mut self, s: &[u8], pos: i32) -> i32 {
        let res: i32 = if (pos as usize) < s.len() && s[pos as usize] == 44 { pos + 1 } else { -1 };
        res
    }
    #[inline(always)]
    fn r_space_char(&mut self, s: &[u8], pos: i32) -> i32 {
        let res: i32 = if (pos as usize) < s.len() && CC_LUT_2[s[pos as usize] as usize] { pos + 1 } else { -1 };
        res
    }
    #[inline(always)]
    fn r_EOF(&mut self, s: &[u8], pos: i32) -> i32 {
        let sv5973 = self.ast_checkpoint();
        let sm5974 = self.ast_mode;
        self.ast_mode = false;
        let l5972: i32 = if (pos as usize) < s.len() { pos + 1 } else { -1 };
        self.ast_mode = sm5974;
        self.ast_restore(sv5973);
        let res = if l5972 < 0 { pos } else { -1 };
        res
    }
    #[inline(always)]
    fn r_A_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre {
            let (sid, end) = self.classify_selmao(s, pos);
            if sid != SELMAO_A { return -1; }
            return self.finish_selmao_clause(s, pos, end, 0);
        }
        self.r_A_clause_slow(s, pos)
    }
    #[inline(never)]
    fn r_A_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 0);
        let memo_key = self.memo_key(pos, 0);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q5975: i32 = pos;
        let sv5976 = self.ast_checkpoint();
        let t5977 = self.r_pre_clause(s, q5975);
        q5975 = t5977;
        if q5975 >= 0 {
            let t5978 = self.r_A(s, q5975);
            q5975 = t5978;
        }
        if q5975 >= 0 {
            let t5979 = self.r_post_clause(s, q5975);
            q5975 = t5979;
        }
        if q5975 < 0 { self.ast_restore(sv5976); }
        let res = q5975;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_BAI_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre {
            let (sid, end) = self.classify_selmao(s, pos);
            if sid != SELMAO_BAI { return -1; }
            return self.finish_selmao_clause(s, pos, end, 1);
        }
        self.r_BAI_clause_slow(s, pos)
    }
    #[inline(never)]
    fn r_BAI_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 1);
        let memo_key = self.memo_key(pos, 1);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q5980: i32 = pos;
        let sv5981 = self.ast_checkpoint();
        let t5982 = self.r_pre_clause(s, q5980);
        q5980 = t5982;
        if q5980 >= 0 {
            let t5983 = self.r_BAI(s, q5980);
            q5980 = t5983;
        }
        if q5980 >= 0 {
            let t5984 = self.r_post_clause(s, q5980);
            q5980 = t5984;
        }
        if q5980 < 0 { self.ast_restore(sv5981); }
        let res = q5980;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_BAhE_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_bahe { return -1; }
        self.r_BAhE_clause_slow(s, pos)
    }
    #[inline(never)]
    fn r_BAhE_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 2);
        let memo_key = self.memo_key(pos, 2);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q5985: i32 = pos;
        let sv5986 = self.ast_checkpoint();
        let t5987 = self.r_BAhE(s, q5985);
        q5985 = t5987;
        if q5985 >= 0 {
            let t5988 = self.r_post_clause(s, q5985);
            q5985 = t5988;
        }
        if q5985 < 0 { self.ast_restore(sv5986); }
        let res = q5985;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_BE_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre {
            let (sid, end) = self.classify_selmao(s, pos);
            if sid != SELMAO_BE { return -1; }
            return self.finish_selmao_clause(s, pos, end, 3);
        }
        self.r_BE_clause_slow(s, pos)
    }
    #[inline(never)]
    fn r_BE_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 4);
        let memo_key = self.memo_key(pos, 4);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q5989: i32 = pos;
        let sv5990 = self.ast_checkpoint();
        let t5991 = self.r_pre_clause(s, q5989);
        q5989 = t5991;
        if q5989 >= 0 {
            let t5992 = self.r_BE(s, q5989);
            q5989 = t5992;
        }
        if q5989 >= 0 {
            let t5993 = self.r_post_clause(s, q5989);
            q5989 = t5993;
        }
        if q5989 < 0 { self.ast_restore(sv5990); }
        let res = q5989;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_BEI_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre {
            let (sid, end) = self.classify_selmao(s, pos);
            if sid != SELMAO_BEI { return -1; }
            return self.finish_selmao_clause(s, pos, end, 4);
        }
        self.r_BEI_clause_slow(s, pos)
    }
    #[inline(never)]
    fn r_BEI_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 3);
        let memo_key = self.memo_key(pos, 3);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q5994: i32 = pos;
        let sv5995 = self.ast_checkpoint();
        let t5996 = self.r_pre_clause(s, q5994);
        q5994 = t5996;
        if q5994 >= 0 {
            let t5997 = self.r_BEI(s, q5994);
            q5994 = t5997;
        }
        if q5994 >= 0 {
            let t5998 = self.r_post_clause(s, q5994);
            q5994 = t5998;
        }
        if q5994 < 0 { self.ast_restore(sv5995); }
        let res = q5994;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_BEhO_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre {
            let (sid, end) = self.classify_selmao(s, pos);
            if sid != SELMAO_BEhO { return -1; }
            return self.finish_selmao_clause(s, pos, end, 5);
        }
        self.r_BEhO_clause_slow(s, pos)
    }
    #[inline(never)]
    fn r_BEhO_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 5);
        let memo_key = self.memo_key(pos, 5);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q5999: i32 = pos;
        let sv6000 = self.ast_checkpoint();
        let t6001 = self.r_pre_clause(s, q5999);
        q5999 = t6001;
        if q5999 >= 0 {
            let t6002 = self.r_BEhO(s, q5999);
            q5999 = t6002;
        }
        if q5999 >= 0 {
            let t6003 = self.r_post_clause(s, q5999);
            q5999 = t6003;
        }
        if q5999 < 0 { self.ast_restore(sv6000); }
        let res = q5999;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_BIhE_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre {
            let (sid, end) = self.classify_selmao(s, pos);
            if sid != SELMAO_BIhE { return -1; }
            return self.finish_selmao_clause(s, pos, end, 6);
        }
        self.r_BIhE_clause_slow(s, pos)
    }
    #[inline(never)]
    fn r_BIhE_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 6);
        let memo_key = self.memo_key(pos, 6);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q6004: i32 = pos;
        let sv6005 = self.ast_checkpoint();
        let t6006 = self.r_pre_clause(s, q6004);
        q6004 = t6006;
        if q6004 >= 0 {
            let t6007 = self.r_BIhE(s, q6004);
            q6004 = t6007;
        }
        if q6004 >= 0 {
            let t6008 = self.r_post_clause(s, q6004);
            q6004 = t6008;
        }
        if q6004 < 0 { self.ast_restore(sv6005); }
        let res = q6004;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_BIhI_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre {
            let (sid, end) = self.classify_selmao(s, pos);
            if sid != SELMAO_BIhI { return -1; }
            return self.finish_selmao_clause(s, pos, end, 7);
        }
        self.r_BIhI_clause_slow(s, pos)
    }
    #[inline(never)]
    fn r_BIhI_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 7);
        let memo_key = self.memo_key(pos, 7);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q6009: i32 = pos;
        let sv6010 = self.ast_checkpoint();
        let t6011 = self.r_pre_clause(s, q6009);
        q6009 = t6011;
        if q6009 >= 0 {
            let t6012 = self.r_BIhI(s, q6009);
            q6009 = t6012;
        }
        if q6009 >= 0 {
            let t6013 = self.r_post_clause(s, q6009);
            q6009 = t6013;
        }
        if q6009 < 0 { self.ast_restore(sv6010); }
        let res = q6009;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_BO_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre {
            let (sid, end) = self.classify_selmao(s, pos);
            if sid != SELMAO_BO { return -1; }
            return self.finish_selmao_clause(s, pos, end, 8);
        }
        self.r_BO_clause_slow(s, pos)
    }
    #[inline(never)]
    fn r_BO_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 9);
        let memo_key = self.memo_key(pos, 9);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q6014: i32 = pos;
        let sv6015 = self.ast_checkpoint();
        let t6016 = self.r_pre_clause(s, q6014);
        q6014 = t6016;
        if q6014 >= 0 {
            let t6017 = self.r_BO(s, q6014);
            q6014 = t6017;
        }
        if q6014 >= 0 {
            let t6018 = self.r_post_clause(s, q6014);
            q6014 = t6018;
        }
        if q6014 < 0 { self.ast_restore(sv6015); }
        let res = q6014;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_BOI_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre {
            let (sid, end) = self.classify_selmao(s, pos);
            if sid != SELMAO_BOI { return -1; }
            return self.finish_selmao_clause(s, pos, end, 9);
        }
        self.r_BOI_clause_slow(s, pos)
    }
    #[inline(never)]
    fn r_BOI_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 8);
        let memo_key = self.memo_key(pos, 8);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q6019: i32 = pos;
        let sv6020 = self.ast_checkpoint();
        let t6021 = self.r_pre_clause(s, q6019);
        q6019 = t6021;
        if q6019 >= 0 {
            let t6022 = self.r_BOI(s, q6019);
            q6019 = t6022;
        }
        if q6019 >= 0 {
            let t6023 = self.r_post_clause(s, q6019);
            q6019 = t6023;
        }
        if q6019 < 0 { self.ast_restore(sv6020); }
        let res = q6019;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_BU_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_bu { return -1; }
        if pos > self.last_pre {
            let (sid, end) = self.classify_selmao(s, pos);
            if sid != SELMAO_BU { return -1; }
            return self.finish_selmao_clause(s, pos, end, 10);
        }
        self.r_BU_clause_slow(s, pos)
    }
    #[inline(never)]
    fn r_BU_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 12);
        let memo_key = self.memo_key(pos, 12);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q6024: i32 = pos;
        let sv6025 = self.ast_checkpoint();
        let t6026 = self.r_pre_clause(s, q6024);
        q6024 = t6026;
        if q6024 >= 0 {
            let t6027 = self.r_BU(s, q6024);
            q6024 = t6027;
        }
        if q6024 >= 0 {
            let t6028 = self.r_post_clause(s, q6024);
            q6024 = t6028;
        }
        if q6024 < 0 { self.ast_restore(sv6025); }
        let res = q6024;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_BY_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre && pos > self.last_bu {
            let (sid, end) = self.classify_selmao(s, pos);
            if sid != SELMAO_BY { return -1; }
            return self.finish_selmao_clause(s, pos, end, 11);
        }
        self.r_BY_clause_slow(s, pos)
    }
    #[inline(never)]
    fn r_BY_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 14);
        let memo_key = self.memo_key(pos, 14);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q6029: i32 = pos;
        let sv6030 = self.ast_checkpoint();
        let t6031 = self.r_pre_clause(s, q6029);
        q6029 = t6031;
        if q6029 >= 0 {
            let mut t6032: i32 = -1;
            let sv6034 = self.ast_checkpoint();
            let a6033 = self.r_bu_clause(s, q6029);
            if a6033 < 0 { self.ast_restore(sv6034); }
            t6032 = a6033;
            if t6032 < 0 {
                let sv6036 = self.ast_checkpoint();
                let a6035 = self.r_BY(s, q6029);
                if a6035 < 0 { self.ast_restore(sv6036); }
                t6032 = a6035;
            }
            if t6032 < 0 {
                let sv6038 = self.ast_checkpoint();
                let a6037 = self.r_ybu(s, q6029);
                if a6037 < 0 { self.ast_restore(sv6038); }
                t6032 = a6037;
            }
            q6029 = t6032;
        }
        if q6029 >= 0 {
            let t6039 = self.r_post_clause(s, q6029);
            q6029 = t6039;
        }
        if q6029 < 0 { self.ast_restore(sv6030); }
        let res = q6029;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_bu_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_bu { return -1; }
        self.r_bu_clause_slow(s, pos)
    }
    #[inline(never)]
    fn r_bu_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 142);
        let memo_key = self.memo_key(pos, 142);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let ast_mark = self.ast_checkpoint();
        if self.ast_mode { self.ast_push_enter(128, pos); }
        let mut q6040: i32 = pos;
        let sv6041 = self.ast_checkpoint();
        let mut q6043: i32 = q6040;
        let sv6044 = self.ast_checkpoint();
        let sv6047 = self.ast_checkpoint();
        let sm6048 = self.ast_mode;
        self.ast_mode = false;
        let l6046 = self.r_ZEI(s, q6043);
        self.ast_mode = sm6048;
        self.ast_restore(sv6047);
        let t6045 = if l6046 < 0 { q6043 } else { -1 };
        q6043 = t6045;
        if q6043 >= 0 {
            let sv6051 = self.ast_checkpoint();
            let sm6052 = self.ast_mode;
            self.ast_mode = false;
            let l6050 = self.r_BU(s, q6043);
            self.ast_mode = sm6052;
            self.ast_restore(sv6051);
            let t6049 = if l6050 < 0 { q6043 } else { -1 };
            q6043 = t6049;
        }
        if q6043 >= 0 {
            let t6053 = self.r_any_word(s, q6043);
            q6043 = t6053;
        }
        if q6043 < 0 { self.ast_restore(sv6044); }
        let t6042 = q6043;
        q6040 = t6042;
        if q6040 >= 0 {
            let mut r6055: i32 = q6040;
            let sv6058 = self.ast_checkpoint();
            let n6057 = self.r_zei_tail(s, r6055);
            if n6057 < 0 { self.ast_restore(sv6058); }
            let t6054 = if n6057 >= 0 { n6057 } else { r6055 };
            q6040 = t6054;
        }
        if q6040 >= 0 {
            let t6059 = self.r_bu_tail(s, q6040);
            q6040 = t6059;
        }
        if q6040 < 0 { self.ast_restore(sv6041); }
        let res = q6040;
        if self.ast_mode {
            if res >= 0 { self.ast_push_exit(128, res); } else { self.ast_restore(ast_mark); }
        }
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_CAhA_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre {
            let (sid, end) = self.classify_selmao(s, pos);
            if sid != SELMAO_CAhA { return -1; }
            return self.finish_selmao_clause(s, pos, end, 13);
        }
        self.r_CAhA_clause_slow(s, pos)
    }
    #[inline(never)]
    fn r_CAhA_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 16);
        let memo_key = self.memo_key(pos, 16);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q6060: i32 = pos;
        let sv6061 = self.ast_checkpoint();
        let t6062 = self.r_pre_clause(s, q6060);
        q6060 = t6062;
        if q6060 >= 0 {
            let t6063 = self.r_CAhA(s, q6060);
            q6060 = t6063;
        }
        if q6060 >= 0 {
            let t6064 = self.r_post_clause(s, q6060);
            q6060 = t6064;
        }
        if q6060 < 0 { self.ast_restore(sv6061); }
        let res = q6060;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_CAI_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre {
            let (sid, end) = self.classify_selmao(s, pos);
            if sid != SELMAO_CAI { return -1; }
            return self.finish_selmao_clause(s, pos, end, 12);
        }
        self.r_CAI_clause_slow(s, pos)
    }
    #[inline(never)]
    fn r_CAI_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 15);
        let memo_key = self.memo_key(pos, 15);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q6065: i32 = pos;
        let sv6066 = self.ast_checkpoint();
        let t6067 = self.r_pre_clause(s, q6065);
        q6065 = t6067;
        if q6065 >= 0 {
            let t6068 = self.r_CAI(s, q6065);
            q6065 = t6068;
        }
        if q6065 >= 0 {
            let t6069 = self.r_post_clause(s, q6065);
            q6065 = t6069;
        }
        if q6065 < 0 { self.ast_restore(sv6066); }
        let res = q6065;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_CEI_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre {
            let (sid, end) = self.classify_selmao(s, pos);
            if sid != SELMAO_CEI { return -1; }
            return self.finish_selmao_clause(s, pos, end, 14);
        }
        self.r_CEI_clause_slow(s, pos)
    }
    #[inline(never)]
    fn r_CEI_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 18);
        let memo_key = self.memo_key(pos, 18);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q6070: i32 = pos;
        let sv6071 = self.ast_checkpoint();
        let t6072 = self.r_pre_clause(s, q6070);
        q6070 = t6072;
        if q6070 >= 0 {
            let t6073 = self.r_CEI(s, q6070);
            q6070 = t6073;
        }
        if q6070 >= 0 {
            let t6074 = self.r_post_clause(s, q6070);
            q6070 = t6074;
        }
        if q6070 < 0 { self.ast_restore(sv6071); }
        let res = q6070;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_CEhE_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre {
            let (sid, end) = self.classify_selmao(s, pos);
            if sid != SELMAO_CEhE { return -1; }
            return self.finish_selmao_clause(s, pos, end, 15);
        }
        self.r_CEhE_clause_slow(s, pos)
    }
    #[inline(never)]
    fn r_CEhE_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 19);
        let memo_key = self.memo_key(pos, 19);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q6075: i32 = pos;
        let sv6076 = self.ast_checkpoint();
        let t6077 = self.r_pre_clause(s, q6075);
        q6075 = t6077;
        if q6075 >= 0 {
            let t6078 = self.r_CEhE(s, q6075);
            q6075 = t6078;
        }
        if q6075 >= 0 {
            let t6079 = self.r_post_clause(s, q6075);
            q6075 = t6079;
        }
        if q6075 < 0 { self.ast_restore(sv6076); }
        let res = q6075;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_CO_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre {
            let (sid, end) = self.classify_selmao(s, pos);
            if sid != SELMAO_CO { return -1; }
            return self.finish_selmao_clause(s, pos, end, 17);
        }
        self.r_CO_clause_slow(s, pos)
    }
    #[inline(never)]
    fn r_CO_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 25);
        let memo_key = self.memo_key(pos, 25);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q6080: i32 = pos;
        let sv6081 = self.ast_checkpoint();
        let t6082 = self.r_pre_clause(s, q6080);
        q6080 = t6082;
        if q6080 >= 0 {
            let t6083 = self.r_CO(s, q6080);
            q6080 = t6083;
        }
        if q6080 >= 0 {
            let t6084 = self.r_post_clause(s, q6080);
            q6080 = t6084;
        }
        if q6080 < 0 { self.ast_restore(sv6081); }
        let res = q6080;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_COI_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre {
            let (sid, end) = self.classify_selmao(s, pos);
            if sid != SELMAO_COI { return -1; }
            return self.finish_selmao_clause(s, pos, end, 18);
        }
        self.r_COI_clause_slow(s, pos)
    }
    #[inline(never)]
    fn r_COI_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 24);
        let memo_key = self.memo_key(pos, 24);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q6085: i32 = pos;
        let sv6086 = self.ast_checkpoint();
        let t6087 = self.r_pre_clause(s, q6085);
        q6085 = t6087;
        if q6085 >= 0 {
            let t6088 = self.r_COI(s, q6085);
            q6085 = t6088;
        }
        if q6085 >= 0 {
            let t6089 = self.r_post_clause(s, q6085);
            q6085 = t6089;
        }
        if q6085 < 0 { self.ast_restore(sv6086); }
        let res = q6085;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_CU_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre {
            let (sid, end) = self.classify_selmao(s, pos);
            if sid != SELMAO_CU { return -1; }
            return self.finish_selmao_clause(s, pos, end, 19);
        }
        self.r_CU_clause_slow(s, pos)
    }
    #[inline(never)]
    fn r_CU_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 26);
        let memo_key = self.memo_key(pos, 26);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q6090: i32 = pos;
        let sv6091 = self.ast_checkpoint();
        let t6092 = self.r_pre_clause(s, q6090);
        q6090 = t6092;
        if q6090 >= 0 {
            let t6093 = self.r_CU(s, q6090);
            q6090 = t6093;
        }
        if q6090 >= 0 {
            let t6094 = self.r_post_clause(s, q6090);
            q6090 = t6094;
        }
        if q6090 < 0 { self.ast_restore(sv6091); }
        let res = q6090;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_CUhE_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre {
            let (sid, end) = self.classify_selmao(s, pos);
            if sid != SELMAO_CUhE { return -1; }
            return self.finish_selmao_clause(s, pos, end, 20);
        }
        self.r_CUhE_clause_slow(s, pos)
    }
    #[inline(never)]
    fn r_CUhE_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 27);
        let memo_key = self.memo_key(pos, 27);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q6095: i32 = pos;
        let sv6096 = self.ast_checkpoint();
        let t6097 = self.r_pre_clause(s, q6095);
        q6095 = t6097;
        if q6095 >= 0 {
            let t6098 = self.r_CUhE(s, q6095);
            q6095 = t6098;
        }
        if q6095 >= 0 {
            let t6099 = self.r_post_clause(s, q6095);
            q6095 = t6099;
        }
        if q6095 < 0 { self.ast_restore(sv6096); }
        let res = q6095;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_DAhO_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre {
            let (sid, end) = self.classify_selmao(s, pos);
            if sid != SELMAO_DAhO { return -1; }
            return self.finish_selmao_clause(s, pos, end, 21);
        }
        self.r_DAhO_clause_slow(s, pos)
    }
    #[inline(never)]
    fn r_DAhO_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 32);
        let memo_key = self.memo_key(pos, 32);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q6100: i32 = pos;
        let sv6101 = self.ast_checkpoint();
        let t6102 = self.r_pre_clause(s, q6100);
        q6100 = t6102;
        if q6100 >= 0 {
            let t6103 = self.r_DAhO(s, q6100);
            q6100 = t6103;
        }
        if q6100 >= 0 {
            let t6104 = self.r_post_clause(s, q6100);
            q6100 = t6104;
        }
        if q6100 < 0 { self.ast_restore(sv6101); }
        let res = q6100;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_DOI_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre {
            let (sid, end) = self.classify_selmao(s, pos);
            if sid != SELMAO_DOI { return -1; }
            return self.finish_selmao_clause(s, pos, end, 22);
        }
        self.r_DOI_clause_slow(s, pos)
    }
    #[inline(never)]
    fn r_DOI_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 33);
        let memo_key = self.memo_key(pos, 33);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q6105: i32 = pos;
        let sv6106 = self.ast_checkpoint();
        let t6107 = self.r_pre_clause(s, q6105);
        q6105 = t6107;
        if q6105 >= 0 {
            let t6108 = self.r_DOI(s, q6105);
            q6105 = t6108;
        }
        if q6105 >= 0 {
            let t6109 = self.r_post_clause(s, q6105);
            q6105 = t6109;
        }
        if q6105 < 0 { self.ast_restore(sv6106); }
        let res = q6105;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_DOhU_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre {
            let (sid, end) = self.classify_selmao(s, pos);
            if sid != SELMAO_DOhU { return -1; }
            return self.finish_selmao_clause(s, pos, end, 23);
        }
        self.r_DOhU_clause_slow(s, pos)
    }
    #[inline(never)]
    fn r_DOhU_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 34);
        let memo_key = self.memo_key(pos, 34);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q6110: i32 = pos;
        let sv6111 = self.ast_checkpoint();
        let t6112 = self.r_pre_clause(s, q6110);
        q6110 = t6112;
        if q6110 >= 0 {
            let t6113 = self.r_DOhU(s, q6110);
            q6110 = t6113;
        }
        if q6110 >= 0 {
            let t6114 = self.r_post_clause(s, q6110);
            q6110 = t6114;
        }
        if q6110 < 0 { self.ast_restore(sv6111); }
        let res = q6110;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_FA_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre {
            let (sid, end) = self.classify_selmao(s, pos);
            if sid != SELMAO_FA { return -1; }
            return self.finish_selmao_clause(s, pos, end, 24);
        }
        self.r_FA_clause_slow(s, pos)
    }
    #[inline(never)]
    fn r_FA_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 35);
        let memo_key = self.memo_key(pos, 35);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q6115: i32 = pos;
        let sv6116 = self.ast_checkpoint();
        let t6117 = self.r_pre_clause(s, q6115);
        q6115 = t6117;
        if q6115 >= 0 {
            let t6118 = self.r_FA(s, q6115);
            q6115 = t6118;
        }
        if q6115 >= 0 {
            let t6119 = self.r_post_clause(s, q6115);
            q6115 = t6119;
        }
        if q6115 < 0 { self.ast_restore(sv6116); }
        let res = q6115;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_FAhA_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre {
            let (sid, end) = self.classify_selmao(s, pos);
            if sid != SELMAO_FAhA { return -1; }
            return self.finish_selmao_clause(s, pos, end, 25);
        }
        self.r_FAhA_clause_slow(s, pos)
    }
    #[inline(never)]
    fn r_FAhA_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 36);
        let memo_key = self.memo_key(pos, 36);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q6120: i32 = pos;
        let sv6121 = self.ast_checkpoint();
        let t6122 = self.r_pre_clause(s, q6120);
        q6120 = t6122;
        if q6120 >= 0 {
            let t6123 = self.r_FAhA(s, q6120);
            q6120 = t6123;
        }
        if q6120 >= 0 {
            let t6124 = self.r_post_clause(s, q6120);
            q6120 = t6124;
        }
        if q6120 < 0 { self.ast_restore(sv6121); }
        let res = q6120;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_FAhO_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre {
            let (sid, end) = self.classify_selmao(s, pos);
            if sid != SELMAO_FAhO { return -1; }
            return self.finish_selmao_clause(s, pos, end, 26);
        }
        self.r_FAhO_clause_slow(s, pos)
    }
    #[inline(never)]
    fn r_FAhO_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 37);
        let memo_key = self.memo_key(pos, 37);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q6125: i32 = pos;
        let sv6126 = self.ast_checkpoint();
        let t6127 = self.r_pre_clause(s, q6125);
        q6125 = t6127;
        if q6125 >= 0 {
            let t6128 = self.r_FAhO(s, q6125);
            q6125 = t6128;
        }
        if q6125 >= 0 {
            let t6129 = self.r_post_clause(s, q6125);
            q6125 = t6129;
        }
        if q6125 < 0 { self.ast_restore(sv6126); }
        let res = q6125;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_FEhE_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre {
            let (sid, end) = self.classify_selmao(s, pos);
            if sid != SELMAO_FEhE { return -1; }
            return self.finish_selmao_clause(s, pos, end, 27);
        }
        self.r_FEhE_clause_slow(s, pos)
    }
    #[inline(never)]
    fn r_FEhE_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 38);
        let memo_key = self.memo_key(pos, 38);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q6130: i32 = pos;
        let sv6131 = self.ast_checkpoint();
        let t6132 = self.r_pre_clause(s, q6130);
        q6130 = t6132;
        if q6130 >= 0 {
            let t6133 = self.r_FEhE(s, q6130);
            q6130 = t6133;
        }
        if q6130 >= 0 {
            let t6134 = self.r_post_clause(s, q6130);
            q6130 = t6134;
        }
        if q6130 < 0 { self.ast_restore(sv6131); }
        let res = q6130;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_FEhU_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre {
            let (sid, end) = self.classify_selmao(s, pos);
            if sid != SELMAO_FEhU { return -1; }
            return self.finish_selmao_clause(s, pos, end, 28);
        }
        self.r_FEhU_clause_slow(s, pos)
    }
    #[inline(never)]
    fn r_FEhU_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 39);
        let memo_key = self.memo_key(pos, 39);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q6135: i32 = pos;
        let sv6136 = self.ast_checkpoint();
        let t6137 = self.r_pre_clause(s, q6135);
        q6135 = t6137;
        if q6135 >= 0 {
            let t6138 = self.r_FEhU(s, q6135);
            q6135 = t6138;
        }
        if q6135 >= 0 {
            let t6139 = self.r_post_clause(s, q6135);
            q6135 = t6139;
        }
        if q6135 < 0 { self.ast_restore(sv6136); }
        let res = q6135;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_FIhO_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre {
            let (sid, end) = self.classify_selmao(s, pos);
            if sid != SELMAO_FIhO { return -1; }
            return self.finish_selmao_clause(s, pos, end, 29);
        }
        self.r_FIhO_clause_slow(s, pos)
    }
    #[inline(never)]
    fn r_FIhO_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 40);
        let memo_key = self.memo_key(pos, 40);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q6140: i32 = pos;
        let sv6141 = self.ast_checkpoint();
        let t6142 = self.r_pre_clause(s, q6140);
        q6140 = t6142;
        if q6140 >= 0 {
            let t6143 = self.r_FIhO(s, q6140);
            q6140 = t6143;
        }
        if q6140 >= 0 {
            let t6144 = self.r_post_clause(s, q6140);
            q6140 = t6144;
        }
        if q6140 < 0 { self.ast_restore(sv6141); }
        let res = q6140;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_FOI_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre {
            let (sid, end) = self.classify_selmao(s, pos);
            if sid != SELMAO_FOI { return -1; }
            return self.finish_selmao_clause(s, pos, end, 30);
        }
        self.r_FOI_clause_slow(s, pos)
    }
    #[inline(never)]
    fn r_FOI_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 41);
        let memo_key = self.memo_key(pos, 41);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q6145: i32 = pos;
        let sv6146 = self.ast_checkpoint();
        let t6147 = self.r_pre_clause(s, q6145);
        q6145 = t6147;
        if q6145 >= 0 {
            let t6148 = self.r_FOI(s, q6145);
            q6145 = t6148;
        }
        if q6145 >= 0 {
            let t6149 = self.r_post_clause(s, q6145);
            q6145 = t6149;
        }
        if q6145 < 0 { self.ast_restore(sv6146); }
        let res = q6145;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_FUhA_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre {
            let (sid, end) = self.classify_selmao(s, pos);
            if sid != SELMAO_FUhA { return -1; }
            return self.finish_selmao_clause(s, pos, end, 31);
        }
        self.r_FUhA_clause_slow(s, pos)
    }
    #[inline(never)]
    fn r_FUhA_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 42);
        let memo_key = self.memo_key(pos, 42);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q6150: i32 = pos;
        let sv6151 = self.ast_checkpoint();
        let t6152 = self.r_pre_clause(s, q6150);
        q6150 = t6152;
        if q6150 >= 0 {
            let t6153 = self.r_FUhA(s, q6150);
            q6150 = t6153;
        }
        if q6150 >= 0 {
            let t6154 = self.r_post_clause(s, q6150);
            q6150 = t6154;
        }
        if q6150 < 0 { self.ast_restore(sv6151); }
        let res = q6150;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_FUhE_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre {
            let (sid, _) = self.classify_selmao(s, pos);
            if sid != SELMAO_FUhE { return -1; }
        }
        self.r_FUhE_clause_slow(s, pos)
    }
    #[inline(never)]
    fn r_FUhE_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 43);
        let memo_key = self.memo_key(pos, 43);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q6155: i32 = pos;
        let sv6156 = self.ast_checkpoint();
        let t6157 = self.r_pre_clause(s, q6155);
        q6155 = t6157;
        if q6155 >= 0 {
            let t6158 = self.r_FUhE(s, q6155);
            q6155 = t6158;
        }
        if q6155 >= 0 {
            let mut r6160: i32 = q6155;
            let sv6163 = self.ast_checkpoint();
            let n6162 = self.r_spaces(s, r6160);
            if n6162 < 0 { self.ast_restore(sv6163); }
            let t6159 = if n6162 >= 0 { n6162 } else { r6160 };
            q6155 = t6159;
        }
        if q6155 < 0 { self.ast_restore(sv6156); }
        let res = q6155;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_FUhO_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre {
            let (sid, end) = self.classify_selmao(s, pos);
            if sid != SELMAO_FUhO { return -1; }
            return self.finish_selmao_clause(s, pos, end, 33);
        }
        self.r_FUhO_clause_slow(s, pos)
    }
    #[inline(never)]
    fn r_FUhO_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 44);
        let memo_key = self.memo_key(pos, 44);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q6164: i32 = pos;
        let sv6165 = self.ast_checkpoint();
        let t6166 = self.r_pre_clause(s, q6164);
        q6164 = t6166;
        if q6164 >= 0 {
            let t6167 = self.r_FUhO(s, q6164);
            q6164 = t6167;
        }
        if q6164 >= 0 {
            let t6168 = self.r_post_clause(s, q6164);
            q6164 = t6168;
        }
        if q6164 < 0 { self.ast_restore(sv6165); }
        let res = q6164;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_GA_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre {
            let (sid, end) = self.classify_selmao(s, pos);
            if sid != SELMAO_GA { return -1; }
            return self.finish_selmao_clause(s, pos, end, 34);
        }
        self.r_GA_clause_slow(s, pos)
    }
    #[inline(never)]
    fn r_GA_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 45);
        let memo_key = self.memo_key(pos, 45);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q6169: i32 = pos;
        let sv6170 = self.ast_checkpoint();
        let t6171 = self.r_pre_clause(s, q6169);
        q6169 = t6171;
        if q6169 >= 0 {
            let t6172 = self.r_GA(s, q6169);
            q6169 = t6172;
        }
        if q6169 >= 0 {
            let t6173 = self.r_post_clause(s, q6169);
            q6169 = t6173;
        }
        if q6169 < 0 { self.ast_restore(sv6170); }
        let res = q6169;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_GAhO_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre {
            let (sid, end) = self.classify_selmao(s, pos);
            if sid != SELMAO_GAhO { return -1; }
            return self.finish_selmao_clause(s, pos, end, 35);
        }
        self.r_GAhO_clause_slow(s, pos)
    }
    #[inline(never)]
    fn r_GAhO_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 46);
        let memo_key = self.memo_key(pos, 46);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q6174: i32 = pos;
        let sv6175 = self.ast_checkpoint();
        let t6176 = self.r_pre_clause(s, q6174);
        q6174 = t6176;
        if q6174 >= 0 {
            let t6177 = self.r_GAhO(s, q6174);
            q6174 = t6177;
        }
        if q6174 >= 0 {
            let t6178 = self.r_post_clause(s, q6174);
            q6174 = t6178;
        }
        if q6174 < 0 { self.ast_restore(sv6175); }
        let res = q6174;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_GEhU_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre {
            let (sid, end) = self.classify_selmao(s, pos);
            if sid != SELMAO_GEhU { return -1; }
            return self.finish_selmao_clause(s, pos, end, 36);
        }
        self.r_GEhU_clause_slow(s, pos)
    }
    #[inline(never)]
    fn r_GEhU_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 47);
        let memo_key = self.memo_key(pos, 47);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q6179: i32 = pos;
        let sv6180 = self.ast_checkpoint();
        let t6181 = self.r_pre_clause(s, q6179);
        q6179 = t6181;
        if q6179 >= 0 {
            let t6182 = self.r_GEhU(s, q6179);
            q6179 = t6182;
        }
        if q6179 >= 0 {
            let t6183 = self.r_post_clause(s, q6179);
            q6179 = t6183;
        }
        if q6179 < 0 { self.ast_restore(sv6180); }
        let res = q6179;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_GI_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre {
            let (sid, end) = self.classify_selmao(s, pos);
            if sid != SELMAO_GI { return -1; }
            return self.finish_selmao_clause(s, pos, end, 37);
        }
        self.r_GI_clause_slow(s, pos)
    }
    #[inline(never)]
    fn r_GI_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 48);
        let memo_key = self.memo_key(pos, 48);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q6184: i32 = pos;
        let sv6185 = self.ast_checkpoint();
        let t6186 = self.r_pre_clause(s, q6184);
        q6184 = t6186;
        if q6184 >= 0 {
            let t6187 = self.r_GI(s, q6184);
            q6184 = t6187;
        }
        if q6184 >= 0 {
            let t6188 = self.r_post_clause(s, q6184);
            q6184 = t6188;
        }
        if q6184 < 0 { self.ast_restore(sv6185); }
        let res = q6184;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_GIhA_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre {
            let (sid, end) = self.classify_selmao(s, pos);
            if sid != SELMAO_GIhA { return -1; }
            return self.finish_selmao_clause(s, pos, end, 38);
        }
        self.r_GIhA_clause_slow(s, pos)
    }
    #[inline(never)]
    fn r_GIhA_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 49);
        let memo_key = self.memo_key(pos, 49);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q6189: i32 = pos;
        let sv6190 = self.ast_checkpoint();
        let t6191 = self.r_pre_clause(s, q6189);
        q6189 = t6191;
        if q6189 >= 0 {
            let t6192 = self.r_GIhA(s, q6189);
            q6189 = t6192;
        }
        if q6189 >= 0 {
            let t6193 = self.r_post_clause(s, q6189);
            q6189 = t6193;
        }
        if q6189 < 0 { self.ast_restore(sv6190); }
        let res = q6189;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_GOI_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre {
            let (sid, end) = self.classify_selmao(s, pos);
            if sid != SELMAO_GOI { return -1; }
            return self.finish_selmao_clause(s, pos, end, 39);
        }
        self.r_GOI_clause_slow(s, pos)
    }
    #[inline(never)]
    fn r_GOI_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 50);
        let memo_key = self.memo_key(pos, 50);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q6194: i32 = pos;
        let sv6195 = self.ast_checkpoint();
        let t6196 = self.r_pre_clause(s, q6194);
        q6194 = t6196;
        if q6194 >= 0 {
            let t6197 = self.r_GOI(s, q6194);
            q6194 = t6197;
        }
        if q6194 >= 0 {
            let t6198 = self.r_post_clause(s, q6194);
            q6194 = t6198;
        }
        if q6194 < 0 { self.ast_restore(sv6195); }
        let res = q6194;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_GOhA_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre {
            let (sid, end) = self.classify_selmao(s, pos);
            if sid != SELMAO_GOhA { return -1; }
            return self.finish_selmao_clause(s, pos, end, 40);
        }
        self.r_GOhA_clause_slow(s, pos)
    }
    #[inline(never)]
    fn r_GOhA_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 52);
        let memo_key = self.memo_key(pos, 52);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q6199: i32 = pos;
        let sv6200 = self.ast_checkpoint();
        let t6201 = self.r_pre_clause(s, q6199);
        q6199 = t6201;
        if q6199 >= 0 {
            let t6202 = self.r_GOhA(s, q6199);
            q6199 = t6202;
        }
        if q6199 >= 0 {
            let t6203 = self.r_post_clause(s, q6199);
            q6199 = t6203;
        }
        if q6199 < 0 { self.ast_restore(sv6200); }
        let res = q6199;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_GUhA_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre {
            let (sid, end) = self.classify_selmao(s, pos);
            if sid != SELMAO_GUhA { return -1; }
            return self.finish_selmao_clause(s, pos, end, 41);
        }
        self.r_GUhA_clause_slow(s, pos)
    }
    #[inline(never)]
    fn r_GUhA_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 53);
        let memo_key = self.memo_key(pos, 53);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q6204: i32 = pos;
        let sv6205 = self.ast_checkpoint();
        let t6206 = self.r_pre_clause(s, q6204);
        q6204 = t6206;
        if q6204 >= 0 {
            let t6207 = self.r_GUhA(s, q6204);
            q6204 = t6207;
        }
        if q6204 >= 0 {
            let t6208 = self.r_post_clause(s, q6204);
            q6204 = t6208;
        }
        if q6204 < 0 { self.ast_restore(sv6205); }
        let res = q6204;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_I_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre {
            let (sid, end) = self.classify_selmao(s, pos);
            if sid != SELMAO_I { return -1; }
            return self.finish_selmao_clause(s, pos, end, 42);
        }
        self.r_I_clause_slow(s, pos)
    }
    #[inline(never)]
    fn r_I_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 54);
        let memo_key = self.memo_key(pos, 54);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q6209: i32 = pos;
        let sv6210 = self.ast_checkpoint();
        let t6211 = self.r_pre_clause(s, q6209);
        q6209 = t6211;
        if q6209 >= 0 {
            let t6212 = self.r_I(s, q6209);
            q6209 = t6212;
        }
        if q6209 >= 0 {
            let t6213 = self.r_post_clause(s, q6209);
            q6209 = t6213;
        }
        if q6209 < 0 { self.ast_restore(sv6210); }
        let res = q6209;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_JA_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre {
            let (sid, end) = self.classify_selmao(s, pos);
            if sid != SELMAO_JA { return -1; }
            return self.finish_selmao_clause(s, pos, end, 43);
        }
        self.r_JA_clause_slow(s, pos)
    }
    #[inline(never)]
    fn r_JA_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 56);
        let memo_key = self.memo_key(pos, 56);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q6214: i32 = pos;
        let sv6215 = self.ast_checkpoint();
        let t6216 = self.r_pre_clause(s, q6214);
        q6214 = t6216;
        if q6214 >= 0 {
            let t6217 = self.r_JA(s, q6214);
            q6214 = t6217;
        }
        if q6214 >= 0 {
            let t6218 = self.r_post_clause(s, q6214);
            q6214 = t6218;
        }
        if q6214 < 0 { self.ast_restore(sv6215); }
        let res = q6214;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_JAI_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre {
            let (sid, end) = self.classify_selmao(s, pos);
            if sid != SELMAO_JAI { return -1; }
            return self.finish_selmao_clause(s, pos, end, 44);
        }
        self.r_JAI_clause_slow(s, pos)
    }
    #[inline(never)]
    fn r_JAI_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 55);
        let memo_key = self.memo_key(pos, 55);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q6219: i32 = pos;
        let sv6220 = self.ast_checkpoint();
        let t6221 = self.r_pre_clause(s, q6219);
        q6219 = t6221;
        if q6219 >= 0 {
            let t6222 = self.r_JAI(s, q6219);
            q6219 = t6222;
        }
        if q6219 >= 0 {
            let t6223 = self.r_post_clause(s, q6219);
            q6219 = t6223;
        }
        if q6219 < 0 { self.ast_restore(sv6220); }
        let res = q6219;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_JOhI_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre {
            let (sid, end) = self.classify_selmao(s, pos);
            if sid != SELMAO_JOhI { return -1; }
            return self.finish_selmao_clause(s, pos, end, 46);
        }
        self.r_JOhI_clause_slow(s, pos)
    }
    #[inline(never)]
    fn r_JOhI_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 58);
        let memo_key = self.memo_key(pos, 58);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q6224: i32 = pos;
        let sv6225 = self.ast_checkpoint();
        let t6226 = self.r_pre_clause(s, q6224);
        q6224 = t6226;
        if q6224 >= 0 {
            let t6227 = self.r_JOhI(s, q6224);
            q6224 = t6227;
        }
        if q6224 >= 0 {
            let t6228 = self.r_post_clause(s, q6224);
            q6224 = t6228;
        }
        if q6224 < 0 { self.ast_restore(sv6225); }
        let res = q6224;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_JOI_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre {
            let (sid, end) = self.classify_selmao(s, pos);
            if sid != SELMAO_JOI { return -1; }
            return self.finish_selmao_clause(s, pos, end, 45);
        }
        self.r_JOI_clause_slow(s, pos)
    }
    #[inline(never)]
    fn r_JOI_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 57);
        let memo_key = self.memo_key(pos, 57);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q6229: i32 = pos;
        let sv6230 = self.ast_checkpoint();
        let t6231 = self.r_pre_clause(s, q6229);
        q6229 = t6231;
        if q6229 >= 0 {
            let t6232 = self.r_JOI(s, q6229);
            q6229 = t6232;
        }
        if q6229 >= 0 {
            let t6233 = self.r_post_clause(s, q6229);
            q6229 = t6233;
        }
        if q6229 < 0 { self.ast_restore(sv6230); }
        let res = q6229;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_KE_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre {
            let (sid, end) = self.classify_selmao(s, pos);
            if sid != SELMAO_KE { return -1; }
            return self.finish_selmao_clause(s, pos, end, 47);
        }
        self.r_KE_clause_slow(s, pos)
    }
    #[inline(never)]
    fn r_KE_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 60);
        let memo_key = self.memo_key(pos, 60);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q6234: i32 = pos;
        let sv6235 = self.ast_checkpoint();
        let t6236 = self.r_pre_clause(s, q6234);
        q6234 = t6236;
        if q6234 >= 0 {
            let t6237 = self.r_KE(s, q6234);
            q6234 = t6237;
        }
        if q6234 >= 0 {
            let t6238 = self.r_post_clause(s, q6234);
            q6234 = t6238;
        }
        if q6234 < 0 { self.ast_restore(sv6235); }
        let res = q6234;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_KEhE_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre {
            let (sid, end) = self.classify_selmao(s, pos);
            if sid != SELMAO_KEhE { return -1; }
            return self.finish_selmao_clause(s, pos, end, 49);
        }
        self.r_KEhE_clause_slow(s, pos)
    }
    #[inline(never)]
    fn r_KEhE_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 61);
        let memo_key = self.memo_key(pos, 61);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q6239: i32 = pos;
        let sv6240 = self.ast_checkpoint();
        let t6241 = self.r_pre_clause(s, q6239);
        q6239 = t6241;
        if q6239 >= 0 {
            let t6242 = self.r_KEhE(s, q6239);
            q6239 = t6242;
        }
        if q6239 >= 0 {
            let t6243 = self.r_post_clause(s, q6239);
            q6239 = t6243;
        }
        if q6239 < 0 { self.ast_restore(sv6240); }
        let res = q6239;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_KEI_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre {
            let (sid, end) = self.classify_selmao(s, pos);
            if sid != SELMAO_KEI { return -1; }
            return self.finish_selmao_clause(s, pos, end, 48);
        }
        self.r_KEI_clause_slow(s, pos)
    }
    #[inline(never)]
    fn r_KEI_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 59);
        let memo_key = self.memo_key(pos, 59);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q6244: i32 = pos;
        let sv6245 = self.ast_checkpoint();
        let t6246 = self.r_pre_clause(s, q6244);
        q6244 = t6246;
        if q6244 >= 0 {
            let t6247 = self.r_KEI(s, q6244);
            q6244 = t6247;
        }
        if q6244 >= 0 {
            let t6248 = self.r_post_clause(s, q6244);
            q6244 = t6248;
        }
        if q6244 < 0 { self.ast_restore(sv6245); }
        let res = q6244;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_KI_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre {
            let (sid, end) = self.classify_selmao(s, pos);
            if sid != SELMAO_KI { return -1; }
            return self.finish_selmao_clause(s, pos, end, 50);
        }
        self.r_KI_clause_slow(s, pos)
    }
    #[inline(never)]
    fn r_KI_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 62);
        let memo_key = self.memo_key(pos, 62);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q6249: i32 = pos;
        let sv6250 = self.ast_checkpoint();
        let t6251 = self.r_pre_clause(s, q6249);
        q6249 = t6251;
        if q6249 >= 0 {
            let t6252 = self.r_KI(s, q6249);
            q6249 = t6252;
        }
        if q6249 >= 0 {
            let t6253 = self.r_post_clause(s, q6249);
            q6249 = t6253;
        }
        if q6249 < 0 { self.ast_restore(sv6250); }
        let res = q6249;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_KOhA_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre {
            let (sid, end) = self.classify_selmao(s, pos);
            if sid != SELMAO_KOhA { return -1; }
            return self.finish_selmao_clause(s, pos, end, 51);
        }
        self.r_KOhA_clause_slow(s, pos)
    }
    #[inline(never)]
    fn r_KOhA_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 63);
        let memo_key = self.memo_key(pos, 63);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q6254: i32 = pos;
        let sv6255 = self.ast_checkpoint();
        let t6256 = self.r_pre_clause(s, q6254);
        q6254 = t6256;
        if q6254 >= 0 {
            let t6257 = self.r_KOhA(s, q6254);
            q6254 = t6257;
        }
        if q6254 >= 0 {
            let t6258 = self.r_post_clause(s, q6254);
            q6254 = t6258;
        }
        if q6254 < 0 { self.ast_restore(sv6255); }
        let res = q6254;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_KU_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre {
            let (sid, end) = self.classify_selmao(s, pos);
            if sid != SELMAO_KU { return -1; }
            return self.finish_selmao_clause(s, pos, end, 52);
        }
        self.r_KU_clause_slow(s, pos)
    }
    #[inline(never)]
    fn r_KU_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 64);
        let memo_key = self.memo_key(pos, 64);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q6259: i32 = pos;
        let sv6260 = self.ast_checkpoint();
        let t6261 = self.r_pre_clause(s, q6259);
        q6259 = t6261;
        if q6259 >= 0 {
            let t6262 = self.r_KU(s, q6259);
            q6259 = t6262;
        }
        if q6259 >= 0 {
            let t6263 = self.r_post_clause(s, q6259);
            q6259 = t6263;
        }
        if q6259 < 0 { self.ast_restore(sv6260); }
        let res = q6259;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_KUhE_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre {
            let (sid, end) = self.classify_selmao(s, pos);
            if sid != SELMAO_KUhE { return -1; }
            return self.finish_selmao_clause(s, pos, end, 53);
        }
        self.r_KUhE_clause_slow(s, pos)
    }
    #[inline(never)]
    fn r_KUhE_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 65);
        let memo_key = self.memo_key(pos, 65);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q6264: i32 = pos;
        let sv6265 = self.ast_checkpoint();
        let t6266 = self.r_pre_clause(s, q6264);
        q6264 = t6266;
        if q6264 >= 0 {
            let t6267 = self.r_KUhE(s, q6264);
            q6264 = t6267;
        }
        if q6264 >= 0 {
            let t6268 = self.r_post_clause(s, q6264);
            q6264 = t6268;
        }
        if q6264 < 0 { self.ast_restore(sv6265); }
        let res = q6264;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_KUhO_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre {
            let (sid, end) = self.classify_selmao(s, pos);
            if sid != SELMAO_KUhO { return -1; }
            return self.finish_selmao_clause(s, pos, end, 54);
        }
        self.r_KUhO_clause_slow(s, pos)
    }
    #[inline(never)]
    fn r_KUhO_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 66);
        let memo_key = self.memo_key(pos, 66);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q6269: i32 = pos;
        let sv6270 = self.ast_checkpoint();
        let t6271 = self.r_pre_clause(s, q6269);
        q6269 = t6271;
        if q6269 >= 0 {
            let t6272 = self.r_KUhO(s, q6269);
            q6269 = t6272;
        }
        if q6269 >= 0 {
            let t6273 = self.r_post_clause(s, q6269);
            q6269 = t6273;
        }
        if q6269 < 0 { self.ast_restore(sv6270); }
        let res = q6269;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_LA_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre {
            let (sid, end) = self.classify_selmao(s, pos);
            if sid != SELMAO_LA { return -1; }
            return self.finish_selmao_clause(s, pos, end, 55);
        }
        self.r_LA_clause_slow(s, pos)
    }
    #[inline(never)]
    fn r_LA_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 68);
        let memo_key = self.memo_key(pos, 68);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q6274: i32 = pos;
        let sv6275 = self.ast_checkpoint();
        let t6276 = self.r_pre_clause(s, q6274);
        q6274 = t6276;
        if q6274 >= 0 {
            let t6277 = self.r_LA(s, q6274);
            q6274 = t6277;
        }
        if q6274 >= 0 {
            let t6278 = self.r_post_clause(s, q6274);
            q6274 = t6278;
        }
        if q6274 < 0 { self.ast_restore(sv6275); }
        let res = q6274;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_LAhE_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre {
            let (sid, end) = self.classify_selmao(s, pos);
            if sid != SELMAO_LAhE { return -1; }
            return self.finish_selmao_clause(s, pos, end, 57);
        }
        self.r_LAhE_clause_slow(s, pos)
    }
    #[inline(never)]
    fn r_LAhE_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 69);
        let memo_key = self.memo_key(pos, 69);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q6279: i32 = pos;
        let sv6280 = self.ast_checkpoint();
        let t6281 = self.r_pre_clause(s, q6279);
        q6279 = t6281;
        if q6279 >= 0 {
            let t6282 = self.r_LAhE(s, q6279);
            q6279 = t6282;
        }
        if q6279 >= 0 {
            let t6283 = self.r_post_clause(s, q6279);
            q6279 = t6283;
        }
        if q6279 < 0 { self.ast_restore(sv6280); }
        let res = q6279;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_LAU_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre {
            let (sid, end) = self.classify_selmao(s, pos);
            if sid != SELMAO_LAU { return -1; }
            return self.finish_selmao_clause(s, pos, end, 56);
        }
        self.r_LAU_clause_slow(s, pos)
    }
    #[inline(never)]
    fn r_LAU_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 67);
        let memo_key = self.memo_key(pos, 67);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q6284: i32 = pos;
        let sv6285 = self.ast_checkpoint();
        let t6286 = self.r_pre_clause(s, q6284);
        q6284 = t6286;
        if q6284 >= 0 {
            let t6287 = self.r_LAU(s, q6284);
            q6284 = t6287;
        }
        if q6284 >= 0 {
            let t6288 = self.r_post_clause(s, q6284);
            q6284 = t6288;
        }
        if q6284 < 0 { self.ast_restore(sv6285); }
        let res = q6284;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_LE_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre {
            let (sid, end) = self.classify_selmao(s, pos);
            if sid != SELMAO_LE { return -1; }
            return self.finish_selmao_clause(s, pos, end, 58);
        }
        self.r_LE_clause_slow(s, pos)
    }
    #[inline(never)]
    fn r_LE_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 70);
        let memo_key = self.memo_key(pos, 70);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q6289: i32 = pos;
        let sv6290 = self.ast_checkpoint();
        let t6291 = self.r_pre_clause(s, q6289);
        q6289 = t6291;
        if q6289 >= 0 {
            let t6292 = self.r_LE(s, q6289);
            q6289 = t6292;
        }
        if q6289 >= 0 {
            let t6293 = self.r_post_clause(s, q6289);
            q6289 = t6293;
        }
        if q6289 < 0 { self.ast_restore(sv6290); }
        let res = q6289;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_LEhU_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre {
            let (sid, end) = self.classify_selmao(s, pos);
            if sid != SELMAO_LEhU { return -1; }
            return self.finish_selmao_clause(s, pos, end, 59);
        }
        self.r_LEhU_clause_slow(s, pos)
    }
    #[inline(never)]
    fn r_LEhU_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 71);
        let memo_key = self.memo_key(pos, 71);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q6294: i32 = pos;
        let sv6295 = self.ast_checkpoint();
        let t6296 = self.r_pre_clause(s, q6294);
        q6294 = t6296;
        if q6294 >= 0 {
            let t6297 = self.r_LEhU(s, q6294);
            q6294 = t6297;
        }
        if q6294 >= 0 {
            let t6298 = self.r_post_clause(s, q6294);
            q6294 = t6298;
        }
        if q6294 < 0 { self.ast_restore(sv6295); }
        let res = q6294;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_LI_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre {
            let (sid, end) = self.classify_selmao(s, pos);
            if sid != SELMAO_LI { return -1; }
            return self.finish_selmao_clause(s, pos, end, 60);
        }
        self.r_LI_clause_slow(s, pos)
    }
    #[inline(never)]
    fn r_LI_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 72);
        let memo_key = self.memo_key(pos, 72);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q6299: i32 = pos;
        let sv6300 = self.ast_checkpoint();
        let t6301 = self.r_pre_clause(s, q6299);
        q6299 = t6301;
        if q6299 >= 0 {
            let t6302 = self.r_LI(s, q6299);
            q6299 = t6302;
        }
        if q6299 >= 0 {
            let t6303 = self.r_post_clause(s, q6299);
            q6299 = t6303;
        }
        if q6299 < 0 { self.ast_restore(sv6300); }
        let res = q6299;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_LIhU_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre {
            let (sid, end) = self.classify_selmao(s, pos);
            if sid != SELMAO_LIhU { return -1; }
            return self.finish_selmao_clause(s, pos, end, 61);
        }
        self.r_LIhU_clause_slow(s, pos)
    }
    #[inline(never)]
    fn r_LIhU_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 73);
        let memo_key = self.memo_key(pos, 73);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q6304: i32 = pos;
        let sv6305 = self.ast_checkpoint();
        let t6306 = self.r_pre_clause(s, q6304);
        q6304 = t6306;
        if q6304 >= 0 {
            let t6307 = self.r_LIhU(s, q6304);
            q6304 = t6307;
        }
        if q6304 >= 0 {
            let t6308 = self.r_post_clause(s, q6304);
            q6304 = t6308;
        }
        if q6304 < 0 { self.ast_restore(sv6305); }
        let res = q6304;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_LOhO_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre {
            let (sid, end) = self.classify_selmao(s, pos);
            if sid != SELMAO_LOhO { return -1; }
            return self.finish_selmao_clause(s, pos, end, 62);
        }
        self.r_LOhO_clause_slow(s, pos)
    }
    #[inline(never)]
    fn r_LOhO_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 74);
        let memo_key = self.memo_key(pos, 74);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q6309: i32 = pos;
        let sv6310 = self.ast_checkpoint();
        let t6311 = self.r_pre_clause(s, q6309);
        q6309 = t6311;
        if q6309 >= 0 {
            let t6312 = self.r_LOhO(s, q6309);
            q6309 = t6312;
        }
        if q6309 >= 0 {
            let t6313 = self.r_post_clause(s, q6309);
            q6309 = t6313;
        }
        if q6309 < 0 { self.ast_restore(sv6310); }
        let res = q6309;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_LOhU_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre {
            let (sid, _) = self.classify_selmao(s, pos);
            if sid != SELMAO_LOhU { return -1; }
        }
        self.r_LOhU_clause_slow(s, pos)
    }
    #[inline(never)]
    fn r_LOhU_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 75);
        let memo_key = self.memo_key(pos, 75);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let ast_mark = self.ast_checkpoint();
        if self.ast_mode { self.ast_push_enter(64, pos); }
        let mut q6314: i32 = pos;
        let sv6315 = self.ast_checkpoint();
        let t6316 = self.r_pre_clause(s, q6314);
        q6314 = t6316;
        if q6314 >= 0 {
            let t6317 = self.r_LOhU(s, q6314);
            q6314 = t6317;
        }
        if q6314 >= 0 {
            let mut r6319: i32 = q6314;
            let sv6322 = self.ast_checkpoint();
            let n6321 = self.r_spaces(s, r6319);
            if n6321 < 0 { self.ast_restore(sv6322); }
            let t6318 = if n6321 >= 0 { n6321 } else { r6319 };
            q6314 = t6318;
        }
        if q6314 >= 0 {
            let mut r6324: i32 = q6314;
            let sa6328 = self.ast_checkpoint();
            let mut k6325: i32 = 0;
            loop {
                let sv6327 = self.ast_checkpoint();
                let mut q6329: i32 = r6324;
                let sv6330 = self.ast_checkpoint();
                let sv6333 = self.ast_checkpoint();
                let sm6334 = self.ast_mode;
                self.ast_mode = false;
                let l6332 = self.r_LEhU(s, q6329);
                self.ast_mode = sm6334;
                self.ast_restore(sv6333);
                let t6331 = if l6332 < 0 { q6329 } else { -1 };
                q6329 = t6331;
                if q6329 >= 0 {
                    let t6335 = self.r_any_word(s, q6329);
                    q6329 = t6335;
                }
                if q6329 < 0 { self.ast_restore(sv6330); }
                let n6326 = q6329;
                if n6326 < 0 || n6326 == r6324 { self.ast_restore(sv6327); break; }
                r6324 = n6326; k6325 += 1;
            }
            let t6323 = r6324;
            q6314 = t6323;
        }
        if q6314 >= 0 {
            let t6336 = self.r_LEhU_clause(s, q6314);
            q6314 = t6336;
        }
        if q6314 >= 0 {
            let t6337 = self.r_post_clause(s, q6314);
            q6314 = t6337;
        }
        if q6314 < 0 { self.ast_restore(sv6315); }
        let res = q6314;
        if self.ast_mode {
            if res >= 0 { self.ast_push_exit(64, res); } else { self.ast_restore(ast_mark); }
        }
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_LU_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre {
            let (sid, end) = self.classify_selmao(s, pos);
            if sid != SELMAO_LU { return -1; }
            return self.finish_selmao_clause(s, pos, end, 65);
        }
        self.r_LU_clause_slow(s, pos)
    }
    #[inline(never)]
    fn r_LU_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 76);
        let memo_key = self.memo_key(pos, 76);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q6338: i32 = pos;
        let sv6339 = self.ast_checkpoint();
        let t6340 = self.r_pre_clause(s, q6338);
        q6338 = t6340;
        if q6338 >= 0 {
            let t6341 = self.r_LU(s, q6338);
            q6338 = t6341;
        }
        if q6338 >= 0 {
            let t6342 = self.r_post_clause(s, q6338);
            q6338 = t6342;
        }
        if q6338 < 0 { self.ast_restore(sv6339); }
        let res = q6338;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_LUhU_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre {
            let (sid, end) = self.classify_selmao(s, pos);
            if sid != SELMAO_LUhU { return -1; }
            return self.finish_selmao_clause(s, pos, end, 66);
        }
        self.r_LUhU_clause_slow(s, pos)
    }
    #[inline(never)]
    fn r_LUhU_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 77);
        let memo_key = self.memo_key(pos, 77);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q6343: i32 = pos;
        let sv6344 = self.ast_checkpoint();
        let t6345 = self.r_pre_clause(s, q6343);
        q6343 = t6345;
        if q6343 >= 0 {
            let t6346 = self.r_LUhU(s, q6343);
            q6343 = t6346;
        }
        if q6343 >= 0 {
            let t6347 = self.r_post_clause(s, q6343);
            q6343 = t6347;
        }
        if q6343 < 0 { self.ast_restore(sv6344); }
        let res = q6343;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_MAI_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre {
            let (sid, end) = self.classify_selmao(s, pos);
            if sid != SELMAO_MAI { return -1; }
            return self.finish_selmao_clause(s, pos, end, 67);
        }
        self.r_MAI_clause_slow(s, pos)
    }
    #[inline(never)]
    fn r_MAI_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 78);
        let memo_key = self.memo_key(pos, 78);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q6348: i32 = pos;
        let sv6349 = self.ast_checkpoint();
        let t6350 = self.r_pre_clause(s, q6348);
        q6348 = t6350;
        if q6348 >= 0 {
            let t6351 = self.r_MAI(s, q6348);
            q6348 = t6351;
        }
        if q6348 >= 0 {
            let t6352 = self.r_post_clause(s, q6348);
            q6348 = t6352;
        }
        if q6348 < 0 { self.ast_restore(sv6349); }
        let res = q6348;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_MAhO_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre {
            let (sid, end) = self.classify_selmao(s, pos);
            if sid != SELMAO_MAhO { return -1; }
            return self.finish_selmao_clause(s, pos, end, 68);
        }
        self.r_MAhO_clause_slow(s, pos)
    }
    #[inline(never)]
    fn r_MAhO_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 79);
        let memo_key = self.memo_key(pos, 79);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q6353: i32 = pos;
        let sv6354 = self.ast_checkpoint();
        let t6355 = self.r_pre_clause(s, q6353);
        q6353 = t6355;
        if q6353 >= 0 {
            let t6356 = self.r_MAhO(s, q6353);
            q6353 = t6356;
        }
        if q6353 >= 0 {
            let t6357 = self.r_post_clause(s, q6353);
            q6353 = t6357;
        }
        if q6353 < 0 { self.ast_restore(sv6354); }
        let res = q6353;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_ME_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre {
            let (sid, end) = self.classify_selmao(s, pos);
            if sid != SELMAO_ME { return -1; }
            return self.finish_selmao_clause(s, pos, end, 69);
        }
        self.r_ME_clause_slow(s, pos)
    }
    #[inline(never)]
    fn r_ME_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 80);
        let memo_key = self.memo_key(pos, 80);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q6358: i32 = pos;
        let sv6359 = self.ast_checkpoint();
        let t6360 = self.r_pre_clause(s, q6358);
        q6358 = t6360;
        if q6358 >= 0 {
            let t6361 = self.r_ME(s, q6358);
            q6358 = t6361;
        }
        if q6358 >= 0 {
            let t6362 = self.r_post_clause(s, q6358);
            q6358 = t6362;
        }
        if q6358 < 0 { self.ast_restore(sv6359); }
        let res = q6358;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_MEhU_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre {
            let (sid, end) = self.classify_selmao(s, pos);
            if sid != SELMAO_MEhU { return -1; }
            return self.finish_selmao_clause(s, pos, end, 70);
        }
        self.r_MEhU_clause_slow(s, pos)
    }
    #[inline(never)]
    fn r_MEhU_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 81);
        let memo_key = self.memo_key(pos, 81);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q6363: i32 = pos;
        let sv6364 = self.ast_checkpoint();
        let t6365 = self.r_pre_clause(s, q6363);
        q6363 = t6365;
        if q6363 >= 0 {
            let t6366 = self.r_MEhU(s, q6363);
            q6363 = t6366;
        }
        if q6363 >= 0 {
            let t6367 = self.r_post_clause(s, q6363);
            q6363 = t6367;
        }
        if q6363 < 0 { self.ast_restore(sv6364); }
        let res = q6363;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_MOhE_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre {
            let (sid, end) = self.classify_selmao(s, pos);
            if sid != SELMAO_MOhE { return -1; }
            return self.finish_selmao_clause(s, pos, end, 72);
        }
        self.r_MOhE_clause_slow(s, pos)
    }
    #[inline(never)]
    fn r_MOhE_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 83);
        let memo_key = self.memo_key(pos, 83);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q6368: i32 = pos;
        let sv6369 = self.ast_checkpoint();
        let t6370 = self.r_pre_clause(s, q6368);
        q6368 = t6370;
        if q6368 >= 0 {
            let t6371 = self.r_MOhE(s, q6368);
            q6368 = t6371;
        }
        if q6368 >= 0 {
            let t6372 = self.r_post_clause(s, q6368);
            q6368 = t6372;
        }
        if q6368 < 0 { self.ast_restore(sv6369); }
        let res = q6368;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_MOhI_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre {
            let (sid, end) = self.classify_selmao(s, pos);
            if sid != SELMAO_MOhI { return -1; }
            return self.finish_selmao_clause(s, pos, end, 73);
        }
        self.r_MOhI_clause_slow(s, pos)
    }
    #[inline(never)]
    fn r_MOhI_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 84);
        let memo_key = self.memo_key(pos, 84);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q6373: i32 = pos;
        let sv6374 = self.ast_checkpoint();
        let t6375 = self.r_pre_clause(s, q6373);
        q6373 = t6375;
        if q6373 >= 0 {
            let t6376 = self.r_MOhI(s, q6373);
            q6373 = t6376;
        }
        if q6373 >= 0 {
            let t6377 = self.r_post_clause(s, q6373);
            q6373 = t6377;
        }
        if q6373 < 0 { self.ast_restore(sv6374); }
        let res = q6373;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_MOI_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre {
            let (sid, end) = self.classify_selmao(s, pos);
            if sid != SELMAO_MOI { return -1; }
            return self.finish_selmao_clause(s, pos, end, 71);
        }
        self.r_MOI_clause_slow(s, pos)
    }
    #[inline(never)]
    fn r_MOI_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 82);
        let memo_key = self.memo_key(pos, 82);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q6378: i32 = pos;
        let sv6379 = self.ast_checkpoint();
        let t6380 = self.r_pre_clause(s, q6378);
        q6378 = t6380;
        if q6378 >= 0 {
            let t6381 = self.r_MOI(s, q6378);
            q6378 = t6381;
        }
        if q6378 >= 0 {
            let t6382 = self.r_post_clause(s, q6378);
            q6378 = t6382;
        }
        if q6378 < 0 { self.ast_restore(sv6379); }
        let res = q6378;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_NA_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre {
            let (sid, end) = self.classify_selmao(s, pos);
            if sid != SELMAO_NA { return -1; }
            return self.finish_selmao_clause(s, pos, end, 74);
        }
        self.r_NA_clause_slow(s, pos)
    }
    #[inline(never)]
    fn r_NA_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 86);
        let memo_key = self.memo_key(pos, 86);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q6383: i32 = pos;
        let sv6384 = self.ast_checkpoint();
        let t6385 = self.r_pre_clause(s, q6383);
        q6383 = t6385;
        if q6383 >= 0 {
            let t6386 = self.r_NA(s, q6383);
            q6383 = t6386;
        }
        if q6383 >= 0 {
            let t6387 = self.r_post_clause(s, q6383);
            q6383 = t6387;
        }
        if q6383 < 0 { self.ast_restore(sv6384); }
        let res = q6383;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_NAI_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre {
            let (sid, end) = self.classify_selmao(s, pos);
            if sid != SELMAO_NAI { return -1; }
            return self.finish_selmao_clause(s, pos, end, 75);
        }
        self.r_NAI_clause_slow(s, pos)
    }
    #[inline(never)]
    fn r_NAI_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 85);
        let memo_key = self.memo_key(pos, 85);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q6388: i32 = pos;
        let sv6389 = self.ast_checkpoint();
        let t6390 = self.r_pre_clause(s, q6388);
        q6388 = t6390;
        if q6388 >= 0 {
            let t6391 = self.r_NAI(s, q6388);
            q6388 = t6391;
        }
        if q6388 >= 0 {
            let t6392 = self.r_post_clause(s, q6388);
            q6388 = t6392;
        }
        if q6388 < 0 { self.ast_restore(sv6389); }
        let res = q6388;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_NAhE_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre {
            let (sid, end) = self.classify_selmao(s, pos);
            if sid != SELMAO_NAhE { return -1; }
            return self.finish_selmao_clause(s, pos, end, 76);
        }
        self.r_NAhE_clause_slow(s, pos)
    }
    #[inline(never)]
    fn r_NAhE_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 87);
        let memo_key = self.memo_key(pos, 87);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q6393: i32 = pos;
        let sv6394 = self.ast_checkpoint();
        let t6395 = self.r_pre_clause(s, q6393);
        q6393 = t6395;
        if q6393 >= 0 {
            let t6396 = self.r_NAhE(s, q6393);
            q6393 = t6396;
        }
        if q6393 >= 0 {
            let t6397 = self.r_post_clause(s, q6393);
            q6393 = t6397;
        }
        if q6393 < 0 { self.ast_restore(sv6394); }
        let res = q6393;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_NAhU_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre {
            let (sid, end) = self.classify_selmao(s, pos);
            if sid != SELMAO_NAhU { return -1; }
            return self.finish_selmao_clause(s, pos, end, 77);
        }
        self.r_NAhU_clause_slow(s, pos)
    }
    #[inline(never)]
    fn r_NAhU_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 88);
        let memo_key = self.memo_key(pos, 88);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q6398: i32 = pos;
        let sv6399 = self.ast_checkpoint();
        let t6400 = self.r_pre_clause(s, q6398);
        q6398 = t6400;
        if q6398 >= 0 {
            let t6401 = self.r_NAhU(s, q6398);
            q6398 = t6401;
        }
        if q6398 >= 0 {
            let t6402 = self.r_post_clause(s, q6398);
            q6398 = t6402;
        }
        if q6398 < 0 { self.ast_restore(sv6399); }
        let res = q6398;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_NIhE_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre {
            let (sid, end) = self.classify_selmao(s, pos);
            if sid != SELMAO_NIhE { return -1; }
            return self.finish_selmao_clause(s, pos, end, 78);
        }
        self.r_NIhE_clause_slow(s, pos)
    }
    #[inline(never)]
    fn r_NIhE_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 89);
        let memo_key = self.memo_key(pos, 89);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q6403: i32 = pos;
        let sv6404 = self.ast_checkpoint();
        let t6405 = self.r_pre_clause(s, q6403);
        q6403 = t6405;
        if q6403 >= 0 {
            let t6406 = self.r_NIhE(s, q6403);
            q6403 = t6406;
        }
        if q6403 >= 0 {
            let t6407 = self.r_post_clause(s, q6403);
            q6403 = t6407;
        }
        if q6403 < 0 { self.ast_restore(sv6404); }
        let res = q6403;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_NIhO_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre {
            let (sid, end) = self.classify_selmao(s, pos);
            if sid != SELMAO_NIhO { return -1; }
            return self.finish_selmao_clause(s, pos, end, 79);
        }
        self.r_NIhO_clause_slow(s, pos)
    }
    #[inline(never)]
    fn r_NIhO_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 90);
        let memo_key = self.memo_key(pos, 90);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q6408: i32 = pos;
        let sv6409 = self.ast_checkpoint();
        let t6410 = self.r_pre_clause(s, q6408);
        q6408 = t6410;
        if q6408 >= 0 {
            let t6411 = self.r_NIhO(s, q6408);
            q6408 = t6411;
        }
        if q6408 >= 0 {
            let t6412 = self.r_post_clause(s, q6408);
            q6408 = t6412;
        }
        if q6408 < 0 { self.ast_restore(sv6409); }
        let res = q6408;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_NOI_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre {
            let (sid, end) = self.classify_selmao(s, pos);
            if sid != SELMAO_NOI { return -1; }
            return self.finish_selmao_clause(s, pos, end, 80);
        }
        self.r_NOI_clause_slow(s, pos)
    }
    #[inline(never)]
    fn r_NOI_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 91);
        let memo_key = self.memo_key(pos, 91);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q6413: i32 = pos;
        let sv6414 = self.ast_checkpoint();
        let t6415 = self.r_pre_clause(s, q6413);
        q6413 = t6415;
        if q6413 >= 0 {
            let t6416 = self.r_NOI(s, q6413);
            q6413 = t6416;
        }
        if q6413 >= 0 {
            let t6417 = self.r_post_clause(s, q6413);
            q6413 = t6417;
        }
        if q6413 < 0 { self.ast_restore(sv6414); }
        let res = q6413;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_NU_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre {
            let (sid, end) = self.classify_selmao(s, pos);
            if sid != SELMAO_NU { return -1; }
            return self.finish_selmao_clause(s, pos, end, 81);
        }
        self.r_NU_clause_slow(s, pos)
    }
    #[inline(never)]
    fn r_NU_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 92);
        let memo_key = self.memo_key(pos, 92);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q6418: i32 = pos;
        let sv6419 = self.ast_checkpoint();
        let t6420 = self.r_pre_clause(s, q6418);
        q6418 = t6420;
        if q6418 >= 0 {
            let t6421 = self.r_NU(s, q6418);
            q6418 = t6421;
        }
        if q6418 >= 0 {
            let t6422 = self.r_post_clause(s, q6418);
            q6418 = t6422;
        }
        if q6418 < 0 { self.ast_restore(sv6419); }
        let res = q6418;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_NUhA_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre {
            let (sid, end) = self.classify_selmao(s, pos);
            if sid != SELMAO_NUhA { return -1; }
            return self.finish_selmao_clause(s, pos, end, 82);
        }
        self.r_NUhA_clause_slow(s, pos)
    }
    #[inline(never)]
    fn r_NUhA_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 93);
        let memo_key = self.memo_key(pos, 93);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q6423: i32 = pos;
        let sv6424 = self.ast_checkpoint();
        let t6425 = self.r_pre_clause(s, q6423);
        q6423 = t6425;
        if q6423 >= 0 {
            let t6426 = self.r_NUhA(s, q6423);
            q6423 = t6426;
        }
        if q6423 >= 0 {
            let t6427 = self.r_post_clause(s, q6423);
            q6423 = t6427;
        }
        if q6423 < 0 { self.ast_restore(sv6424); }
        let res = q6423;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_NUhI_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre {
            let (sid, end) = self.classify_selmao(s, pos);
            if sid != SELMAO_NUhI { return -1; }
            return self.finish_selmao_clause(s, pos, end, 83);
        }
        self.r_NUhI_clause_slow(s, pos)
    }
    #[inline(never)]
    fn r_NUhI_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 94);
        let memo_key = self.memo_key(pos, 94);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q6428: i32 = pos;
        let sv6429 = self.ast_checkpoint();
        let t6430 = self.r_pre_clause(s, q6428);
        q6428 = t6430;
        if q6428 >= 0 {
            let t6431 = self.r_NUhI(s, q6428);
            q6428 = t6431;
        }
        if q6428 >= 0 {
            let t6432 = self.r_post_clause(s, q6428);
            q6428 = t6432;
        }
        if q6428 < 0 { self.ast_restore(sv6429); }
        let res = q6428;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_NUhU_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre {
            let (sid, end) = self.classify_selmao(s, pos);
            if sid != SELMAO_NUhU { return -1; }
            return self.finish_selmao_clause(s, pos, end, 84);
        }
        self.r_NUhU_clause_slow(s, pos)
    }
    #[inline(never)]
    fn r_NUhU_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 95);
        let memo_key = self.memo_key(pos, 95);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q6433: i32 = pos;
        let sv6434 = self.ast_checkpoint();
        let t6435 = self.r_pre_clause(s, q6433);
        q6433 = t6435;
        if q6433 >= 0 {
            let t6436 = self.r_NUhU(s, q6433);
            q6433 = t6436;
        }
        if q6433 >= 0 {
            let t6437 = self.r_post_clause(s, q6433);
            q6433 = t6437;
        }
        if q6433 < 0 { self.ast_restore(sv6434); }
        let res = q6433;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_PA_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre {
            let (sid, end) = self.classify_selmao(s, pos);
            if sid != SELMAO_PA { return -1; }
            return self.finish_selmao_clause(s, pos, end, 85);
        }
        self.r_PA_clause_slow(s, pos)
    }
    #[inline(never)]
    fn r_PA_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 96);
        let memo_key = self.memo_key(pos, 96);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q6438: i32 = pos;
        let sv6439 = self.ast_checkpoint();
        let t6440 = self.r_pre_clause(s, q6438);
        q6438 = t6440;
        if q6438 >= 0 {
            let t6441 = self.r_PA(s, q6438);
            q6438 = t6441;
        }
        if q6438 >= 0 {
            let t6442 = self.r_post_clause(s, q6438);
            q6438 = t6442;
        }
        if q6438 < 0 { self.ast_restore(sv6439); }
        let res = q6438;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_PEhE_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre {
            let (sid, end) = self.classify_selmao(s, pos);
            if sid != SELMAO_PEhE { return -1; }
            return self.finish_selmao_clause(s, pos, end, 86);
        }
        self.r_PEhE_clause_slow(s, pos)
    }
    #[inline(never)]
    fn r_PEhE_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 97);
        let memo_key = self.memo_key(pos, 97);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q6443: i32 = pos;
        let sv6444 = self.ast_checkpoint();
        let t6445 = self.r_pre_clause(s, q6443);
        q6443 = t6445;
        if q6443 >= 0 {
            let t6446 = self.r_PEhE(s, q6443);
            q6443 = t6446;
        }
        if q6443 >= 0 {
            let t6447 = self.r_post_clause(s, q6443);
            q6443 = t6447;
        }
        if q6443 < 0 { self.ast_restore(sv6444); }
        let res = q6443;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_PEhO_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre {
            let (sid, end) = self.classify_selmao(s, pos);
            if sid != SELMAO_PEhO { return -1; }
            return self.finish_selmao_clause(s, pos, end, 87);
        }
        self.r_PEhO_clause_slow(s, pos)
    }
    #[inline(never)]
    fn r_PEhO_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 98);
        let memo_key = self.memo_key(pos, 98);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q6448: i32 = pos;
        let sv6449 = self.ast_checkpoint();
        let t6450 = self.r_pre_clause(s, q6448);
        q6448 = t6450;
        if q6448 >= 0 {
            let t6451 = self.r_PEhO(s, q6448);
            q6448 = t6451;
        }
        if q6448 >= 0 {
            let t6452 = self.r_post_clause(s, q6448);
            q6448 = t6452;
        }
        if q6448 < 0 { self.ast_restore(sv6449); }
        let res = q6448;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_PU_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre {
            let (sid, end) = self.classify_selmao(s, pos);
            if sid != SELMAO_PU { return -1; }
            return self.finish_selmao_clause(s, pos, end, 88);
        }
        self.r_PU_clause_slow(s, pos)
    }
    #[inline(never)]
    fn r_PU_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 99);
        let memo_key = self.memo_key(pos, 99);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q6453: i32 = pos;
        let sv6454 = self.ast_checkpoint();
        let t6455 = self.r_pre_clause(s, q6453);
        q6453 = t6455;
        if q6453 >= 0 {
            let t6456 = self.r_PU(s, q6453);
            q6453 = t6456;
        }
        if q6453 >= 0 {
            let t6457 = self.r_post_clause(s, q6453);
            q6453 = t6457;
        }
        if q6453 < 0 { self.ast_restore(sv6454); }
        let res = q6453;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_RAhO_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre {
            let (sid, end) = self.classify_selmao(s, pos);
            if sid != SELMAO_RAhO { return -1; }
            return self.finish_selmao_clause(s, pos, end, 89);
        }
        self.r_RAhO_clause_slow(s, pos)
    }
    #[inline(never)]
    fn r_RAhO_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 100);
        let memo_key = self.memo_key(pos, 100);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q6458: i32 = pos;
        let sv6459 = self.ast_checkpoint();
        let t6460 = self.r_pre_clause(s, q6458);
        q6458 = t6460;
        if q6458 >= 0 {
            let t6461 = self.r_RAhO(s, q6458);
            q6458 = t6461;
        }
        if q6458 >= 0 {
            let t6462 = self.r_post_clause(s, q6458);
            q6458 = t6462;
        }
        if q6458 < 0 { self.ast_restore(sv6459); }
        let res = q6458;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_ROI_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre {
            let (sid, end) = self.classify_selmao(s, pos);
            if sid != SELMAO_ROI { return -1; }
            return self.finish_selmao_clause(s, pos, end, 90);
        }
        self.r_ROI_clause_slow(s, pos)
    }
    #[inline(never)]
    fn r_ROI_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 101);
        let memo_key = self.memo_key(pos, 101);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q6463: i32 = pos;
        let sv6464 = self.ast_checkpoint();
        let t6465 = self.r_pre_clause(s, q6463);
        q6463 = t6465;
        if q6463 >= 0 {
            let t6466 = self.r_ROI(s, q6463);
            q6463 = t6466;
        }
        if q6463 >= 0 {
            let t6467 = self.r_post_clause(s, q6463);
            q6463 = t6467;
        }
        if q6463 < 0 { self.ast_restore(sv6464); }
        let res = q6463;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_SE_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre {
            let (sid, end) = self.classify_selmao(s, pos);
            if sid != SELMAO_SE { return -1; }
            return self.finish_selmao_clause(s, pos, end, 92);
        }
        self.r_SE_clause_slow(s, pos)
    }
    #[inline(never)]
    fn r_SE_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 103);
        let memo_key = self.memo_key(pos, 103);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q6468: i32 = pos;
        let sv6469 = self.ast_checkpoint();
        let t6470 = self.r_pre_clause(s, q6468);
        q6468 = t6470;
        if q6468 >= 0 {
            let t6471 = self.r_SE(s, q6468);
            q6468 = t6471;
        }
        if q6468 >= 0 {
            let t6472 = self.r_post_clause(s, q6468);
            q6468 = t6472;
        }
        if q6468 < 0 { self.ast_restore(sv6469); }
        let res = q6468;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_SEI_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre {
            let (sid, end) = self.classify_selmao(s, pos);
            if sid != SELMAO_SEI { return -1; }
            return self.finish_selmao_clause(s, pos, end, 93);
        }
        self.r_SEI_clause_slow(s, pos)
    }
    #[inline(never)]
    fn r_SEI_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 102);
        let memo_key = self.memo_key(pos, 102);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q6473: i32 = pos;
        let sv6474 = self.ast_checkpoint();
        let t6475 = self.r_pre_clause(s, q6473);
        q6473 = t6475;
        if q6473 >= 0 {
            let t6476 = self.r_SEI(s, q6473);
            q6473 = t6476;
        }
        if q6473 >= 0 {
            let t6477 = self.r_post_clause(s, q6473);
            q6473 = t6477;
        }
        if q6473 < 0 { self.ast_restore(sv6474); }
        let res = q6473;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_SEhU_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre {
            let (sid, end) = self.classify_selmao(s, pos);
            if sid != SELMAO_SEhU { return -1; }
            return self.finish_selmao_clause(s, pos, end, 94);
        }
        self.r_SEhU_clause_slow(s, pos)
    }
    #[inline(never)]
    fn r_SEhU_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 104);
        let memo_key = self.memo_key(pos, 104);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q6478: i32 = pos;
        let sv6479 = self.ast_checkpoint();
        let t6480 = self.r_pre_clause(s, q6478);
        q6478 = t6480;
        if q6478 >= 0 {
            let t6481 = self.r_SEhU(s, q6478);
            q6478 = t6481;
        }
        if q6478 >= 0 {
            let t6482 = self.r_post_clause(s, q6478);
            q6478 = t6482;
        }
        if q6478 < 0 { self.ast_restore(sv6479); }
        let res = q6478;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_SOI_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre {
            let (sid, end) = self.classify_selmao(s, pos);
            if sid != SELMAO_SOI { return -1; }
            return self.finish_selmao_clause(s, pos, end, 96);
        }
        self.r_SOI_clause_slow(s, pos)
    }
    #[inline(never)]
    fn r_SOI_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 105);
        let memo_key = self.memo_key(pos, 105);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q6483: i32 = pos;
        let sv6484 = self.ast_checkpoint();
        let t6485 = self.r_pre_clause(s, q6483);
        q6483 = t6485;
        if q6483 >= 0 {
            let t6486 = self.r_SOI(s, q6483);
            q6483 = t6486;
        }
        if q6483 >= 0 {
            let t6487 = self.r_post_clause(s, q6483);
            q6483 = t6487;
        }
        if q6483 < 0 { self.ast_restore(sv6484); }
        let res = q6483;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_SU_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre {
            let (sid, end) = self.classify_selmao(s, pos);
            if sid != SELMAO_SU { return -1; }
            return self.finish_selmao_clause(s, pos, end, 97);
        }
        self.r_SU_clause_slow(s, pos)
    }
    #[inline(never)]
    fn r_SU_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 106);
        let memo_key = self.memo_key(pos, 106);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q6488: i32 = pos;
        let sv6489 = self.ast_checkpoint();
        let t6490 = self.r_pre_clause(s, q6488);
        q6488 = t6490;
        if q6488 >= 0 {
            let t6491 = self.r_SU(s, q6488);
            q6488 = t6491;
        }
        if q6488 >= 0 {
            let t6492 = self.r_post_clause(s, q6488);
            q6488 = t6492;
        }
        if q6488 < 0 { self.ast_restore(sv6489); }
        let res = q6488;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_TAhE_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre {
            let (sid, end) = self.classify_selmao(s, pos);
            if sid != SELMAO_TAhE { return -1; }
            return self.finish_selmao_clause(s, pos, end, 98);
        }
        self.r_TAhE_clause_slow(s, pos)
    }
    #[inline(never)]
    fn r_TAhE_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 107);
        let memo_key = self.memo_key(pos, 107);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q6493: i32 = pos;
        let sv6494 = self.ast_checkpoint();
        let t6495 = self.r_pre_clause(s, q6493);
        q6493 = t6495;
        if q6493 >= 0 {
            let t6496 = self.r_TAhE(s, q6493);
            q6493 = t6496;
        }
        if q6493 >= 0 {
            let t6497 = self.r_post_clause(s, q6493);
            q6493 = t6497;
        }
        if q6493 < 0 { self.ast_restore(sv6494); }
        let res = q6493;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_TEI_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre {
            let (sid, end) = self.classify_selmao(s, pos);
            if sid != SELMAO_TEI { return -1; }
            return self.finish_selmao_clause(s, pos, end, 99);
        }
        self.r_TEI_clause_slow(s, pos)
    }
    #[inline(never)]
    fn r_TEI_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 108);
        let memo_key = self.memo_key(pos, 108);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q6498: i32 = pos;
        let sv6499 = self.ast_checkpoint();
        let t6500 = self.r_pre_clause(s, q6498);
        q6498 = t6500;
        if q6498 >= 0 {
            let t6501 = self.r_TEI(s, q6498);
            q6498 = t6501;
        }
        if q6498 >= 0 {
            let t6502 = self.r_post_clause(s, q6498);
            q6498 = t6502;
        }
        if q6498 < 0 { self.ast_restore(sv6499); }
        let res = q6498;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_TEhU_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre {
            let (sid, end) = self.classify_selmao(s, pos);
            if sid != SELMAO_TEhU { return -1; }
            return self.finish_selmao_clause(s, pos, end, 100);
        }
        self.r_TEhU_clause_slow(s, pos)
    }
    #[inline(never)]
    fn r_TEhU_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 109);
        let memo_key = self.memo_key(pos, 109);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q6503: i32 = pos;
        let sv6504 = self.ast_checkpoint();
        let t6505 = self.r_pre_clause(s, q6503);
        q6503 = t6505;
        if q6503 >= 0 {
            let t6506 = self.r_TEhU(s, q6503);
            q6503 = t6506;
        }
        if q6503 >= 0 {
            let t6507 = self.r_post_clause(s, q6503);
            q6503 = t6507;
        }
        if q6503 < 0 { self.ast_restore(sv6504); }
        let res = q6503;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_TO_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre {
            let (sid, end) = self.classify_selmao(s, pos);
            if sid != SELMAO_TO { return -1; }
            return self.finish_selmao_clause(s, pos, end, 101);
        }
        self.r_TO_clause_slow(s, pos)
    }
    #[inline(never)]
    fn r_TO_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 111);
        let memo_key = self.memo_key(pos, 111);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q6508: i32 = pos;
        let sv6509 = self.ast_checkpoint();
        let t6510 = self.r_pre_clause(s, q6508);
        q6508 = t6510;
        if q6508 >= 0 {
            let t6511 = self.r_TO(s, q6508);
            q6508 = t6511;
        }
        if q6508 >= 0 {
            let t6512 = self.r_post_clause(s, q6508);
            q6508 = t6512;
        }
        if q6508 < 0 { self.ast_restore(sv6509); }
        let res = q6508;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_TOI_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre {
            let (sid, end) = self.classify_selmao(s, pos);
            if sid != SELMAO_TOI { return -1; }
            return self.finish_selmao_clause(s, pos, end, 102);
        }
        self.r_TOI_clause_slow(s, pos)
    }
    #[inline(never)]
    fn r_TOI_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 110);
        let memo_key = self.memo_key(pos, 110);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q6513: i32 = pos;
        let sv6514 = self.ast_checkpoint();
        let t6515 = self.r_pre_clause(s, q6513);
        q6513 = t6515;
        if q6513 >= 0 {
            let t6516 = self.r_TOI(s, q6513);
            q6513 = t6516;
        }
        if q6513 >= 0 {
            let t6517 = self.r_post_clause(s, q6513);
            q6513 = t6517;
        }
        if q6513 < 0 { self.ast_restore(sv6514); }
        let res = q6513;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_TUhE_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre {
            let (sid, end) = self.classify_selmao(s, pos);
            if sid != SELMAO_TUhE { return -1; }
            return self.finish_selmao_clause(s, pos, end, 103);
        }
        self.r_TUhE_clause_slow(s, pos)
    }
    #[inline(never)]
    fn r_TUhE_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 112);
        let memo_key = self.memo_key(pos, 112);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q6518: i32 = pos;
        let sv6519 = self.ast_checkpoint();
        let t6520 = self.r_pre_clause(s, q6518);
        q6518 = t6520;
        if q6518 >= 0 {
            let t6521 = self.r_TUhE(s, q6518);
            q6518 = t6521;
        }
        if q6518 >= 0 {
            let t6522 = self.r_post_clause(s, q6518);
            q6518 = t6522;
        }
        if q6518 < 0 { self.ast_restore(sv6519); }
        let res = q6518;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_TUhU_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre {
            let (sid, end) = self.classify_selmao(s, pos);
            if sid != SELMAO_TUhU { return -1; }
            return self.finish_selmao_clause(s, pos, end, 104);
        }
        self.r_TUhU_clause_slow(s, pos)
    }
    #[inline(never)]
    fn r_TUhU_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 113);
        let memo_key = self.memo_key(pos, 113);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q6523: i32 = pos;
        let sv6524 = self.ast_checkpoint();
        let t6525 = self.r_pre_clause(s, q6523);
        q6523 = t6525;
        if q6523 >= 0 {
            let t6526 = self.r_TUhU(s, q6523);
            q6523 = t6526;
        }
        if q6523 >= 0 {
            let t6527 = self.r_post_clause(s, q6523);
            q6523 = t6527;
        }
        if q6523 < 0 { self.ast_restore(sv6524); }
        let res = q6523;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_UI_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre {
            let (sid, end) = self.classify_selmao(s, pos);
            if sid != SELMAO_UI { return -1; }
            return self.finish_selmao_clause(s, pos, end, 105);
        }
        self.r_UI_clause_slow(s, pos)
    }
    #[inline(never)]
    fn r_UI_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 114);
        let memo_key = self.memo_key(pos, 114);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q6528: i32 = pos;
        let sv6529 = self.ast_checkpoint();
        let t6530 = self.r_pre_clause(s, q6528);
        q6528 = t6530;
        if q6528 >= 0 {
            let t6531 = self.r_UI(s, q6528);
            q6528 = t6531;
        }
        if q6528 >= 0 {
            let t6532 = self.r_post_clause(s, q6528);
            q6528 = t6532;
        }
        if q6528 < 0 { self.ast_restore(sv6529); }
        let res = q6528;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_VA_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre {
            let (sid, end) = self.classify_selmao(s, pos);
            if sid != SELMAO_VA { return -1; }
            return self.finish_selmao_clause(s, pos, end, 106);
        }
        self.r_VA_clause_slow(s, pos)
    }
    #[inline(never)]
    fn r_VA_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 116);
        let memo_key = self.memo_key(pos, 116);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q6533: i32 = pos;
        let sv6534 = self.ast_checkpoint();
        let t6535 = self.r_pre_clause(s, q6533);
        q6533 = t6535;
        if q6533 >= 0 {
            let t6536 = self.r_VA(s, q6533);
            q6533 = t6536;
        }
        if q6533 >= 0 {
            let t6537 = self.r_post_clause(s, q6533);
            q6533 = t6537;
        }
        if q6533 < 0 { self.ast_restore(sv6534); }
        let res = q6533;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_VAU_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre {
            let (sid, end) = self.classify_selmao(s, pos);
            if sid != SELMAO_VAU { return -1; }
            return self.finish_selmao_clause(s, pos, end, 107);
        }
        self.r_VAU_clause_slow(s, pos)
    }
    #[inline(never)]
    fn r_VAU_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 115);
        let memo_key = self.memo_key(pos, 115);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q6538: i32 = pos;
        let sv6539 = self.ast_checkpoint();
        let t6540 = self.r_pre_clause(s, q6538);
        q6538 = t6540;
        if q6538 >= 0 {
            let t6541 = self.r_VAU(s, q6538);
            q6538 = t6541;
        }
        if q6538 >= 0 {
            let t6542 = self.r_post_clause(s, q6538);
            q6538 = t6542;
        }
        if q6538 < 0 { self.ast_restore(sv6539); }
        let res = q6538;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_VEhA_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre {
            let (sid, end) = self.classify_selmao(s, pos);
            if sid != SELMAO_VEhA { return -1; }
            return self.finish_selmao_clause(s, pos, end, 109);
        }
        self.r_VEhA_clause_slow(s, pos)
    }
    #[inline(never)]
    fn r_VEhA_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 118);
        let memo_key = self.memo_key(pos, 118);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q6543: i32 = pos;
        let sv6544 = self.ast_checkpoint();
        let t6545 = self.r_pre_clause(s, q6543);
        q6543 = t6545;
        if q6543 >= 0 {
            let t6546 = self.r_VEhA(s, q6543);
            q6543 = t6546;
        }
        if q6543 >= 0 {
            let t6547 = self.r_post_clause(s, q6543);
            q6543 = t6547;
        }
        if q6543 < 0 { self.ast_restore(sv6544); }
        let res = q6543;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_VEI_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre {
            let (sid, end) = self.classify_selmao(s, pos);
            if sid != SELMAO_VEI { return -1; }
            return self.finish_selmao_clause(s, pos, end, 108);
        }
        self.r_VEI_clause_slow(s, pos)
    }
    #[inline(never)]
    fn r_VEI_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 117);
        let memo_key = self.memo_key(pos, 117);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q6548: i32 = pos;
        let sv6549 = self.ast_checkpoint();
        let t6550 = self.r_pre_clause(s, q6548);
        q6548 = t6550;
        if q6548 >= 0 {
            let t6551 = self.r_VEI(s, q6548);
            q6548 = t6551;
        }
        if q6548 >= 0 {
            let t6552 = self.r_post_clause(s, q6548);
            q6548 = t6552;
        }
        if q6548 < 0 { self.ast_restore(sv6549); }
        let res = q6548;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_VEhO_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre {
            let (sid, end) = self.classify_selmao(s, pos);
            if sid != SELMAO_VEhO { return -1; }
            return self.finish_selmao_clause(s, pos, end, 110);
        }
        self.r_VEhO_clause_slow(s, pos)
    }
    #[inline(never)]
    fn r_VEhO_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 119);
        let memo_key = self.memo_key(pos, 119);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q6553: i32 = pos;
        let sv6554 = self.ast_checkpoint();
        let t6555 = self.r_pre_clause(s, q6553);
        q6553 = t6555;
        if q6553 >= 0 {
            let t6556 = self.r_VEhO(s, q6553);
            q6553 = t6556;
        }
        if q6553 >= 0 {
            let t6557 = self.r_post_clause(s, q6553);
            q6553 = t6557;
        }
        if q6553 < 0 { self.ast_restore(sv6554); }
        let res = q6553;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_VIhA_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre {
            let (sid, end) = self.classify_selmao(s, pos);
            if sid != SELMAO_VIhA { return -1; }
            return self.finish_selmao_clause(s, pos, end, 111);
        }
        self.r_VIhA_clause_slow(s, pos)
    }
    #[inline(never)]
    fn r_VIhA_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 120);
        let memo_key = self.memo_key(pos, 120);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q6558: i32 = pos;
        let sv6559 = self.ast_checkpoint();
        let t6560 = self.r_pre_clause(s, q6558);
        q6558 = t6560;
        if q6558 >= 0 {
            let t6561 = self.r_VIhA(s, q6558);
            q6558 = t6561;
        }
        if q6558 >= 0 {
            let t6562 = self.r_post_clause(s, q6558);
            q6558 = t6562;
        }
        if q6558 < 0 { self.ast_restore(sv6559); }
        let res = q6558;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_VUhO_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre {
            let (sid, end) = self.classify_selmao(s, pos);
            if sid != SELMAO_VUhO { return -1; }
            return self.finish_selmao_clause(s, pos, end, 112);
        }
        self.r_VUhO_clause_slow(s, pos)
    }
    #[inline(never)]
    fn r_VUhO_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 121);
        let memo_key = self.memo_key(pos, 121);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q6563: i32 = pos;
        let sv6564 = self.ast_checkpoint();
        let t6565 = self.r_pre_clause(s, q6563);
        q6563 = t6565;
        if q6563 >= 0 {
            let t6566 = self.r_VUhO(s, q6563);
            q6563 = t6566;
        }
        if q6563 >= 0 {
            let t6567 = self.r_post_clause(s, q6563);
            q6563 = t6567;
        }
        if q6563 < 0 { self.ast_restore(sv6564); }
        let res = q6563;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_VUhU_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre {
            let (sid, end) = self.classify_selmao(s, pos);
            if sid != SELMAO_VUhU { return -1; }
            return self.finish_selmao_clause(s, pos, end, 113);
        }
        self.r_VUhU_clause_slow(s, pos)
    }
    #[inline(never)]
    fn r_VUhU_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 122);
        let memo_key = self.memo_key(pos, 122);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q6568: i32 = pos;
        let sv6569 = self.ast_checkpoint();
        let t6570 = self.r_pre_clause(s, q6568);
        q6568 = t6570;
        if q6568 >= 0 {
            let t6571 = self.r_VUhU(s, q6568);
            q6568 = t6571;
        }
        if q6568 >= 0 {
            let t6572 = self.r_post_clause(s, q6568);
            q6568 = t6572;
        }
        if q6568 < 0 { self.ast_restore(sv6569); }
        let res = q6568;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_XI_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre {
            let (sid, end) = self.classify_selmao(s, pos);
            if sid != SELMAO_XI { return -1; }
            return self.finish_selmao_clause(s, pos, end, 114);
        }
        self.r_XI_clause_slow(s, pos)
    }
    #[inline(never)]
    fn r_XI_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 123);
        let memo_key = self.memo_key(pos, 123);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q6573: i32 = pos;
        let sv6574 = self.ast_checkpoint();
        let t6575 = self.r_pre_clause(s, q6573);
        q6573 = t6575;
        if q6573 >= 0 {
            let t6576 = self.r_XI(s, q6573);
            q6573 = t6576;
        }
        if q6573 >= 0 {
            let t6577 = self.r_post_clause(s, q6573);
            q6573 = t6577;
        }
        if q6573 < 0 { self.ast_restore(sv6574); }
        let res = q6573;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_Y_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        let p = pos as usize;
        if p >= s.len() || (s[p] | 32) != b'y' { return -1; }
        self.r_Y_clause_slow(s, pos)
    }
    #[inline(never)]
    fn r_Y_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 124);
        let memo_key = self.memo_key(pos, 124);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let ast_mark = self.ast_checkpoint();
        if self.ast_mode { self.ast_push_enter(115, pos); }
        let mut q6578: i32 = pos;
        let sv6579 = self.ast_checkpoint();
        let mut r6581: i32 = q6578;
        let sa6585 = self.ast_checkpoint();
        let mut k6582: i32 = 0;
        loop {
            let sv6584 = self.ast_checkpoint();
            let n6583 = self.r_y(s, r6581);
            if n6583 < 0 || n6583 == r6581 { self.ast_restore(sv6584); break; }
            r6581 = n6583; k6582 += 1;
        }
        if k6582 < 1 { self.ast_restore(sa6585); }
        let t6580 = if k6582 >= 1 { r6581 } else { -1 };
        q6578 = t6580;
        if q6578 >= 0 {
            let sv6588 = self.ast_checkpoint();
            let sm6589 = self.ast_mode;
            self.ast_mode = false;
            let l6587 = self.r_h(s, q6578);
            self.ast_mode = sm6589;
            self.ast_restore(sv6588);
            let t6586 = if l6587 < 0 { q6578 } else { -1 };
            q6578 = t6586;
        }
        if q6578 >= 0 {
            let sv6592 = self.ast_checkpoint();
            let sm6593 = self.ast_mode;
            self.ast_mode = false;
            let l6591 = self.r_BU(s, q6578);
            self.ast_mode = sm6593;
            self.ast_restore(sv6592);
            let t6590 = if l6591 < 0 { q6578 } else { -1 };
            q6578 = t6590;
        }
        if q6578 >= 0 {
            let sv6596 = self.ast_checkpoint();
            let sm6597 = self.ast_mode;
            self.ast_mode = false;
            let l6595 = self.r_pause(s, q6578);
            self.ast_mode = sm6597;
            self.ast_restore(sv6596);
            let t6594 = if l6595 >= 0 { q6578 } else { -1 };
            q6578 = t6594;
        }
        if q6578 >= 0 {
            let mut r6599: i32 = q6578;
            let sv6602 = self.ast_checkpoint();
            let n6601 = self.r_initial_spaces(s, r6599);
            if n6601 < 0 { self.ast_restore(sv6602); }
            let t6598 = if n6601 >= 0 { n6601 } else { r6599 };
            q6578 = t6598;
        }
        if q6578 < 0 { self.ast_restore(sv6579); }
        let res = q6578;
        if self.ast_mode {
            if res >= 0 { self.ast_push_exit(115, res); } else { self.ast_restore(ast_mark); }
        }
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_ZAhO_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre {
            let (sid, end) = self.classify_selmao(s, pos);
            if sid != SELMAO_ZAhO { return -1; }
            return self.finish_selmao_clause(s, pos, end, 116);
        }
        self.r_ZAhO_clause_slow(s, pos)
    }
    #[inline(never)]
    fn r_ZAhO_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 125);
        let memo_key = self.memo_key(pos, 125);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q6603: i32 = pos;
        let sv6604 = self.ast_checkpoint();
        let t6605 = self.r_pre_clause(s, q6603);
        q6603 = t6605;
        if q6603 >= 0 {
            let t6606 = self.r_ZAhO(s, q6603);
            q6603 = t6606;
        }
        if q6603 >= 0 {
            let t6607 = self.r_post_clause(s, q6603);
            q6603 = t6607;
        }
        if q6603 < 0 { self.ast_restore(sv6604); }
        let res = q6603;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_ZEI_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_zei { return -1; }
        if pos > self.last_pre {
            let (sid, end) = self.classify_selmao(s, pos);
            if sid != SELMAO_ZEI { return -1; }
            return self.finish_selmao_clause(s, pos, end, 117);
        }
        self.r_ZEI_clause_slow(s, pos)
    }
    #[inline(never)]
    fn r_ZEI_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 126);
        let memo_key = self.memo_key(pos, 126);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q6608: i32 = pos;
        let sv6609 = self.ast_checkpoint();
        let t6610 = self.r_pre_clause(s, q6608);
        q6608 = t6610;
        if q6608 >= 0 {
            let t6611 = self.r_ZEI(s, q6608);
            q6608 = t6611;
        }
        if q6608 >= 0 {
            let t6612 = self.r_post_clause(s, q6608);
            q6608 = t6612;
        }
        if q6608 < 0 { self.ast_restore(sv6609); }
        let res = q6608;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_ZEhA_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre {
            let (sid, end) = self.classify_selmao(s, pos);
            if sid != SELMAO_ZEhA { return -1; }
            return self.finish_selmao_clause(s, pos, end, 118);
        }
        self.r_ZEhA_clause_slow(s, pos)
    }
    #[inline(never)]
    fn r_ZEhA_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 127);
        let memo_key = self.memo_key(pos, 127);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q6613: i32 = pos;
        let sv6614 = self.ast_checkpoint();
        let t6615 = self.r_pre_clause(s, q6613);
        q6613 = t6615;
        if q6613 >= 0 {
            let t6616 = self.r_ZEhA(s, q6613);
            q6613 = t6616;
        }
        if q6613 >= 0 {
            let t6617 = self.r_post_clause(s, q6613);
            q6613 = t6617;
        }
        if q6613 < 0 { self.ast_restore(sv6614); }
        let res = q6613;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_ZI_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre {
            let (sid, end) = self.classify_selmao(s, pos);
            if sid != SELMAO_ZI { return -1; }
            return self.finish_selmao_clause(s, pos, end, 119);
        }
        self.r_ZI_clause_slow(s, pos)
    }
    #[inline(never)]
    fn r_ZI_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 128);
        let memo_key = self.memo_key(pos, 128);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q6618: i32 = pos;
        let sv6619 = self.ast_checkpoint();
        let t6620 = self.r_pre_clause(s, q6618);
        q6618 = t6620;
        if q6618 >= 0 {
            let t6621 = self.r_ZI(s, q6618);
            q6618 = t6621;
        }
        if q6618 >= 0 {
            let t6622 = self.r_post_clause(s, q6618);
            q6618 = t6622;
        }
        if q6618 < 0 { self.ast_restore(sv6619); }
        let res = q6618;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_ZIhE_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre {
            let (sid, end) = self.classify_selmao(s, pos);
            if sid != SELMAO_ZIhE { return -1; }
            return self.finish_selmao_clause(s, pos, end, 120);
        }
        self.r_ZIhE_clause_slow(s, pos)
    }
    #[inline(never)]
    fn r_ZIhE_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 129);
        let memo_key = self.memo_key(pos, 129);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q6623: i32 = pos;
        let sv6624 = self.ast_checkpoint();
        let t6625 = self.r_pre_clause(s, q6623);
        q6623 = t6625;
        if q6623 >= 0 {
            let t6626 = self.r_ZIhE(s, q6623);
            q6623 = t6626;
        }
        if q6623 >= 0 {
            let t6627 = self.r_post_clause(s, q6623);
            q6623 = t6627;
        }
        if q6623 < 0 { self.ast_restore(sv6624); }
        let res = q6623;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_ZO_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre {
            let (sid, _) = self.classify_selmao(s, pos);
            if sid != SELMAO_ZO { return -1; }
        }
        self.r_ZO_clause_slow(s, pos)
    }
    #[inline(never)]
    fn r_ZO_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 131);
        let memo_key = self.memo_key(pos, 131);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let ast_mark = self.ast_checkpoint();
        if self.ast_mode { self.ast_push_enter(124, pos); }
        let mut q6628: i32 = pos;
        let sv6629 = self.ast_checkpoint();
        let t6630 = self.r_pre_clause(s, q6628);
        q6628 = t6630;
        if q6628 >= 0 {
            let t6631 = self.r_ZO(s, q6628);
            q6628 = t6631;
        }
        if q6628 >= 0 {
            let mut r6633: i32 = q6628;
            let sv6636 = self.ast_checkpoint();
            let n6635 = self.r_initial_spaces(s, r6633);
            if n6635 < 0 { self.ast_restore(sv6636); }
            let t6632 = if n6635 >= 0 { n6635 } else { r6633 };
            q6628 = t6632;
        }
        if q6628 >= 0 {
            let t6637 = self.r_any_word(s, q6628);
            q6628 = t6637;
        }
        if q6628 >= 0 {
            let t6638 = self.r_post_clause(s, q6628);
            q6628 = t6638;
        }
        if q6628 < 0 { self.ast_restore(sv6629); }
        let res = q6628;
        if self.ast_mode {
            if res >= 0 { self.ast_push_exit(124, res); } else { self.ast_restore(ast_mark); }
        }
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_ZOI_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre {
            let (sid, _) = self.classify_selmao(s, pos);
            if sid != SELMAO_ZOI { return -1; }
        }
        self.r_ZOI_clause_slow(s, pos)
    }
    #[inline(never)]
    fn r_ZOI_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 130);
        let memo_key = self.memo_key(pos, 130);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let ast_mark = self.ast_checkpoint();
        if self.ast_mode { self.ast_push_enter(123, pos); }
        let mut q6639: i32 = pos;
        let sv6640 = self.ast_checkpoint();
        let t6641 = self.r_pre_clause(s, q6639);
        q6639 = t6641;
        if q6639 >= 0 {
            let t6642 = self.r_ZOI(s, q6639);
            q6639 = t6642;
        }
        if q6639 >= 0 {
            let mut r6644: i32 = q6639;
            let sv6647 = self.ast_checkpoint();
            let n6646 = self.r_spaces(s, r6644);
            if n6646 < 0 { self.ast_restore(sv6647); }
            let t6643 = if n6646 >= 0 { n6646 } else { r6644 };
            q6639 = t6643;
        }
        let mut zoi_delim: &[u8] = &[];
        if q6639 >= 0 {
            let (t6648, delim) = self.r_zoi_open(s, q6639);
            zoi_delim = delim;
            q6639 = t6648;
        }
        if q6639 >= 0 {
            let mut r6650: i32 = q6639;
            let sa6654 = self.ast_checkpoint();
            let mut k6651: i32 = 0;
            loop {
                let sv6653 = self.ast_checkpoint();
                let n6652 = self.r_zoi_word(s, r6650, zoi_delim);
                if n6652 < 0 || n6652 == r6650 { self.ast_restore(sv6653); break; }
                r6650 = n6652; k6651 += 1;
            }
            let t6649 = r6650;
            q6639 = t6649;
        }
        if q6639 >= 0 {
            let t6655 = self.r_zoi_close(s, q6639, zoi_delim);
            q6639 = t6655;
        }
        if q6639 >= 0 {
            let t6656 = self.r_post_clause(s, q6639);
            q6639 = t6656;
        }
        if q6639 < 0 { self.ast_restore(sv6640); }
        let res = q6639;
        if self.ast_mode {
            if res >= 0 { self.ast_push_exit(123, res); } else { self.ast_restore(ast_mark); }
        }
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_ZOhU_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre {
            let (sid, end) = self.classify_selmao(s, pos);
            if sid != SELMAO_ZOhU { return -1; }
            return self.finish_selmao_clause(s, pos, end, 125);
        }
        self.r_ZOhU_clause_slow(s, pos)
    }
    #[inline(never)]
    fn r_ZOhU_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 132);
        let memo_key = self.memo_key(pos, 132);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q6657: i32 = pos;
        let sv6658 = self.ast_checkpoint();
        let t6659 = self.r_pre_clause(s, q6657);
        q6657 = t6659;
        if q6657 >= 0 {
            let t6660 = self.r_ZOhU(s, q6657);
            q6657 = t6660;
        }
        if q6657 >= 0 {
            let t6661 = self.r_post_clause(s, q6657);
            q6657 = t6661;
        }
        if q6657 < 0 { self.ast_restore(sv6658); }
        let res = q6657;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    fn r_BEhO_elidable(&mut self, s: &[u8], pos: i32) -> i32 {
        let mut r6662: i32 = pos;
        let sv6665 = self.ast_checkpoint();
        let n6664 = self.r_BEhO_clause(s, r6662);
        if n6664 < 0 { self.ast_restore(sv6665); }
        let res = if n6664 >= 0 { n6664 } else { r6662 };
        res
    }
    #[inline(always)]
    fn r_BOI_elidable(&mut self, s: &[u8], pos: i32) -> i32 {
        let mut r6666: i32 = pos;
        let sv6669 = self.ast_checkpoint();
        let n6668 = self.r_BOI_clause(s, r6666);
        if n6668 < 0 { self.ast_restore(sv6669); }
        let res = if n6668 >= 0 { n6668 } else { r6666 };
        res
    }
    #[inline(always)]
    fn r_CU_elidable(&mut self, s: &[u8], pos: i32) -> i32 {
        let mut r6670: i32 = pos;
        let sv6673 = self.ast_checkpoint();
        let n6672 = self.r_CU_clause(s, r6670);
        if n6672 < 0 { self.ast_restore(sv6673); }
        let res = if n6672 >= 0 { n6672 } else { r6670 };
        res
    }
    #[inline(always)]
    fn r_DOhU_elidable(&mut self, s: &[u8], pos: i32) -> i32 {
        let mut r6674: i32 = pos;
        let sv6677 = self.ast_checkpoint();
        let n6676 = self.r_DOhU_clause(s, r6674);
        if n6676 < 0 { self.ast_restore(sv6677); }
        let res = if n6676 >= 0 { n6676 } else { r6674 };
        res
    }
    #[inline(always)]
    fn r_FEhU_elidable(&mut self, s: &[u8], pos: i32) -> i32 {
        let mut r6678: i32 = pos;
        let sv6681 = self.ast_checkpoint();
        let n6680 = self.r_FEhU_clause(s, r6678);
        if n6680 < 0 { self.ast_restore(sv6681); }
        let res = if n6680 >= 0 { n6680 } else { r6678 };
        res
    }
    #[inline(always)]
    fn r_GEhU_elidable(&mut self, s: &[u8], pos: i32) -> i32 {
        let mut r6682: i32 = pos;
        let sv6685 = self.ast_checkpoint();
        let n6684 = self.r_GEhU_clause(s, r6682);
        if n6684 < 0 { self.ast_restore(sv6685); }
        let res = if n6684 >= 0 { n6684 } else { r6682 };
        res
    }
    #[inline(always)]
    fn r_KEI_elidable(&mut self, s: &[u8], pos: i32) -> i32 {
        let mut r6686: i32 = pos;
        let sv6689 = self.ast_checkpoint();
        let n6688 = self.r_KEI_clause(s, r6686);
        if n6688 < 0 { self.ast_restore(sv6689); }
        let res = if n6688 >= 0 { n6688 } else { r6686 };
        res
    }
    #[inline(always)]
    fn r_KEhE_elidable(&mut self, s: &[u8], pos: i32) -> i32 {
        let mut r6690: i32 = pos;
        let sv6693 = self.ast_checkpoint();
        let n6692 = self.r_KEhE_clause(s, r6690);
        if n6692 < 0 { self.ast_restore(sv6693); }
        let res = if n6692 >= 0 { n6692 } else { r6690 };
        res
    }
    #[inline(always)]
    fn r_KU_elidable(&mut self, s: &[u8], pos: i32) -> i32 {
        let mut r6694: i32 = pos;
        let sv6697 = self.ast_checkpoint();
        let n6696 = self.r_KU_clause(s, r6694);
        if n6696 < 0 { self.ast_restore(sv6697); }
        let res = if n6696 >= 0 { n6696 } else { r6694 };
        res
    }
    #[inline(always)]
    fn r_KUhE_elidable(&mut self, s: &[u8], pos: i32) -> i32 {
        let mut r6698: i32 = pos;
        let sv6701 = self.ast_checkpoint();
        let n6700 = self.r_KUhE_clause(s, r6698);
        if n6700 < 0 { self.ast_restore(sv6701); }
        let res = if n6700 >= 0 { n6700 } else { r6698 };
        res
    }
    #[inline(always)]
    fn r_KUhO_elidable(&mut self, s: &[u8], pos: i32) -> i32 {
        let mut r6702: i32 = pos;
        let sv6705 = self.ast_checkpoint();
        let n6704 = self.r_KUhO_clause(s, r6702);
        if n6704 < 0 { self.ast_restore(sv6705); }
        let res = if n6704 >= 0 { n6704 } else { r6702 };
        res
    }
    #[inline(always)]
    fn r_LIhU_elidable(&mut self, s: &[u8], pos: i32) -> i32 {
        let mut r6706: i32 = pos;
        let sv6709 = self.ast_checkpoint();
        let n6708 = self.r_LIhU_clause(s, r6706);
        if n6708 < 0 { self.ast_restore(sv6709); }
        let res = if n6708 >= 0 { n6708 } else { r6706 };
        res
    }
    #[inline(always)]
    fn r_LOhO_elidable(&mut self, s: &[u8], pos: i32) -> i32 {
        let mut r6710: i32 = pos;
        let sv6713 = self.ast_checkpoint();
        let n6712 = self.r_LOhO_clause(s, r6710);
        if n6712 < 0 { self.ast_restore(sv6713); }
        let res = if n6712 >= 0 { n6712 } else { r6710 };
        res
    }
    #[inline(always)]
    fn r_LUhU_elidable(&mut self, s: &[u8], pos: i32) -> i32 {
        let mut r6714: i32 = pos;
        let sv6717 = self.ast_checkpoint();
        let n6716 = self.r_LUhU_clause(s, r6714);
        if n6716 < 0 { self.ast_restore(sv6717); }
        let res = if n6716 >= 0 { n6716 } else { r6714 };
        res
    }
    #[inline(always)]
    fn r_MEhU_elidable(&mut self, s: &[u8], pos: i32) -> i32 {
        let mut r6718: i32 = pos;
        let sv6721 = self.ast_checkpoint();
        let n6720 = self.r_MEhU_clause(s, r6718);
        if n6720 < 0 { self.ast_restore(sv6721); }
        let res = if n6720 >= 0 { n6720 } else { r6718 };
        res
    }
    #[inline(always)]
    fn r_NUhU_elidable(&mut self, s: &[u8], pos: i32) -> i32 {
        let mut r6722: i32 = pos;
        let sv6725 = self.ast_checkpoint();
        let n6724 = self.r_NUhU_clause(s, r6722);
        if n6724 < 0 { self.ast_restore(sv6725); }
        let res = if n6724 >= 0 { n6724 } else { r6722 };
        res
    }
    #[inline(always)]
    fn r_SEhU_elidable(&mut self, s: &[u8], pos: i32) -> i32 {
        let mut r6726: i32 = pos;
        let sv6729 = self.ast_checkpoint();
        let n6728 = self.r_SEhU_clause(s, r6726);
        if n6728 < 0 { self.ast_restore(sv6729); }
        let res = if n6728 >= 0 { n6728 } else { r6726 };
        res
    }
    #[inline(always)]
    fn r_TEhU_elidable(&mut self, s: &[u8], pos: i32) -> i32 {
        let mut r6730: i32 = pos;
        let sv6733 = self.ast_checkpoint();
        let n6732 = self.r_TEhU_clause(s, r6730);
        if n6732 < 0 { self.ast_restore(sv6733); }
        let res = if n6732 >= 0 { n6732 } else { r6730 };
        res
    }
    #[inline(always)]
    fn r_TOI_elidable(&mut self, s: &[u8], pos: i32) -> i32 {
        let mut r6734: i32 = pos;
        let sv6737 = self.ast_checkpoint();
        let n6736 = self.r_TOI_clause(s, r6734);
        if n6736 < 0 { self.ast_restore(sv6737); }
        let res = if n6736 >= 0 { n6736 } else { r6734 };
        res
    }
    #[inline(always)]
    fn r_TUhU_elidable(&mut self, s: &[u8], pos: i32) -> i32 {
        let mut r6738: i32 = pos;
        let sv6741 = self.ast_checkpoint();
        let n6740 = self.r_TUhU_clause(s, r6738);
        if n6740 < 0 { self.ast_restore(sv6741); }
        let res = if n6740 >= 0 { n6740 } else { r6738 };
        res
    }
    #[inline(always)]
    fn r_VAU_elidable(&mut self, s: &[u8], pos: i32) -> i32 {
        let mut r6742: i32 = pos;
        let sv6745 = self.ast_checkpoint();
        let n6744 = self.r_VAU_clause(s, r6742);
        if n6744 < 0 { self.ast_restore(sv6745); }
        let res = if n6744 >= 0 { n6744 } else { r6742 };
        res
    }
    #[inline(always)]
    fn r_VEhO_elidable(&mut self, s: &[u8], pos: i32) -> i32 {
        let mut r6746: i32 = pos;
        let sv6749 = self.ast_checkpoint();
        let n6748 = self.r_VEhO_clause(s, r6746);
        if n6748 < 0 { self.ast_restore(sv6749); }
        let res = if n6748 >= 0 { n6748 } else { r6746 };
        res
    }
    fn r_zoi_open<'a>(&mut self, s: &'a [u8], pos: i32) -> (i32, &'a [u8]) {
        let record = self.ast_mode;
        self.ast_mode = false;
        let res = self.r_zoi_open_recognize(s, pos);
        self.ast_mode = record;
        if record && res.0 >= 0 { self.ast_push_leaf(185, pos, res.0); }
        res
    }
    fn r_zoi_open_recognize<'a>(&mut self, s: &'a [u8], pos: i32) -> (i32, &'a [u8]) {
        let mut q6750: i32 = pos;
        let sv6751 = self.ast_checkpoint();
        let t6752 = self.r_lojban_word(s, q6750);
        q6750 = t6752;
        if q6750 >= 0 {
            let t6753 = self.r_pause(s, q6750);
            q6750 = t6753;
        }
        if q6750 >= 0 {
            let mut r6755: i32 = q6750;
            let sv6758 = self.ast_checkpoint();
            let n6757 = self.r_spaces(s, r6755);
            if n6757 < 0 { self.ast_restore(sv6758); }
            let t6754 = if n6757 >= 0 { n6757 } else { r6755 };
            q6750 = t6754;
        }
        if q6750 < 0 { self.ast_restore(sv6751); }
        let res = q6750;
        let delim = if res >= 0 { &s[pos as usize..t6752 as usize] } else { &[] };
        (res, delim)
    }
    fn r_zoi_word(&mut self, s: &[u8], pos: i32, delim: &[u8]) -> i32 {
        let record = self.ast_mode;
        self.ast_mode = false;
        let res = self.r_zoi_word_recognize(s, pos, delim);
        self.ast_mode = record;
        if record && res >= 0 { self.ast_push_leaf(186, pos, res); }
        res
    }
    fn r_zoi_word_recognize(&mut self, s: &[u8], pos: i32, delim: &[u8]) -> i32 {
        let mut q6759: i32 = pos;
        let sv6760 = self.ast_checkpoint();
        let sv6763 = self.ast_checkpoint();
        let sm6764 = self.ast_mode;
        self.ast_mode = false;
        let l6762 = self.r_zoi_close(s, q6759, delim);
        self.ast_mode = sm6764;
        self.ast_restore(sv6763);
        let t6761 = if l6762 < 0 { q6759 } else { -1 };
        q6759 = t6761;
        if q6759 >= 0 {
            let mut r6766: i32 = q6759;
            let sa6770 = self.ast_checkpoint();
            let mut k6767: i32 = 0;
            loop {
                let sv6769 = self.ast_checkpoint();
                let mut q6771: i32 = r6766;
                let sv6772 = self.ast_checkpoint();
                let sv6775 = self.ast_checkpoint();
                let sm6776 = self.ast_mode;
                self.ast_mode = false;
                let l6774 = self.r_space_char(s, q6771);
                self.ast_mode = sm6776;
                self.ast_restore(sv6775);
                let t6773 = if l6774 < 0 { q6771 } else { -1 };
                q6771 = t6773;
                if q6771 >= 0 {
                    let t6777: i32 = if (q6771 as usize) < s.len() { q6771 + 1 } else { -1 };
                    q6771 = t6777;
                }
                if q6771 < 0 { self.ast_restore(sv6772); }
                let n6768 = q6771;
                if n6768 < 0 || n6768 == r6766 { self.ast_restore(sv6769); break; }
                r6766 = n6768; k6767 += 1;
            }
            if k6767 < 1 { self.ast_restore(sa6770); }
            let t6765 = if k6767 >= 1 { r6766 } else { -1 };
            q6759 = t6765;
        }
        if q6759 >= 0 {
            let t6778 = self.r_pause(s, q6759);
            q6759 = t6778;
        }
        if q6759 >= 0 {
            let mut r6780: i32 = q6759;
            let sv6783 = self.ast_checkpoint();
            let n6782 = self.r_spaces(s, r6780);
            if n6782 < 0 { self.ast_restore(sv6783); }
            let t6779 = if n6782 >= 0 { n6782 } else { r6780 };
            q6759 = t6779;
        }
        if q6759 < 0 { self.ast_restore(sv6760); }
        let res = q6759;
        if res > self.max_pos { self.max_pos = res; }
        res
    }
    fn r_zoi_close(&mut self, s: &[u8], pos: i32, delim: &[u8]) -> i32 {
        let record = self.ast_mode;
        self.ast_mode = false;
        let res = self.r_zoi_close_recognize(s, pos, delim);
        self.ast_mode = record;
        if record && res >= 0 { self.ast_push_leaf(184, pos, res); }
        res
    }
    fn r_zoi_close_recognize(&mut self, s: &[u8], pos: i32, delim: &[u8]) -> i32 {
        let mut q6784: i32 = pos;
        let sv6785 = self.ast_checkpoint();
        let t6786 = self.r_lojban_word(s, q6784);
        q6784 = t6786;
        if q6784 >= 0 {
            let t6787 = self.r_pause(s, q6784);
            q6784 = t6787;
        }
        if q6784 >= 0 {
            let mut r6789: i32 = q6784;
            let sv6792 = self.ast_checkpoint();
            let n6791 = self.r_spaces(s, r6789);
            if n6791 < 0 { self.ast_restore(sv6792); }
            let t6788 = if n6791 >= 0 { n6791 } else { r6789 };
            q6784 = t6788;
        }
        if q6784 < 0 { self.ast_restore(sv6785); }
        let res = q6784;
        if res >= 0 && !delim.is_empty()
            && Self::zoi_delimiters_equal(delim, &s[pos as usize..t6786 as usize]) {
            return res;
        }
        -1
    }
    #[inline(always)]
    fn r_A(&mut self, s: &[u8], pos: i32) -> i32 {
        let (sid, end) = self.classify_selmao(s, pos);
        if sid != SELMAO_A { return -1; }
        if self.ast_mode { self.ast_push_leaf(0, pos, end); }
        end
    }
    #[inline(always)]
    fn r_BAI(&mut self, s: &[u8], pos: i32) -> i32 {
        let (sid, end) = self.classify_selmao(s, pos);
        if sid != SELMAO_BAI { return -1; }
        if self.ast_mode { self.ast_push_leaf(1, pos, end); }
        end
    }
    #[inline(always)]
    fn r_BAhE(&mut self, s: &[u8], pos: i32) -> i32 {
        let (sid, end) = self.classify_selmao(s, pos);
        if sid != SELMAO_BAhE { return -1; }
        if self.ast_mode { self.ast_push_leaf(2, pos, end); }
        end
    }
    #[inline(always)]
    fn r_BE(&mut self, s: &[u8], pos: i32) -> i32 {
        let (sid, end) = self.classify_selmao(s, pos);
        if sid != SELMAO_BE { return -1; }
        if self.ast_mode { self.ast_push_leaf(3, pos, end); }
        end
    }
    #[inline(always)]
    fn r_BEI(&mut self, s: &[u8], pos: i32) -> i32 {
        let (sid, end) = self.classify_selmao(s, pos);
        if sid != SELMAO_BEI { return -1; }
        if self.ast_mode { self.ast_push_leaf(4, pos, end); }
        end
    }
    #[inline(always)]
    fn r_BEhO(&mut self, s: &[u8], pos: i32) -> i32 {
        let (sid, end) = self.classify_selmao(s, pos);
        if sid != SELMAO_BEhO { return -1; }
        if self.ast_mode { self.ast_push_leaf(5, pos, end); }
        end
    }
    #[inline(always)]
    fn r_BIhE(&mut self, s: &[u8], pos: i32) -> i32 {
        let (sid, end) = self.classify_selmao(s, pos);
        if sid != SELMAO_BIhE { return -1; }
        if self.ast_mode { self.ast_push_leaf(6, pos, end); }
        end
    }
    #[inline(always)]
    fn r_BIhI(&mut self, s: &[u8], pos: i32) -> i32 {
        let (sid, end) = self.classify_selmao(s, pos);
        if sid != SELMAO_BIhI { return -1; }
        if self.ast_mode { self.ast_push_leaf(7, pos, end); }
        end
    }
    #[inline(always)]
    fn r_BO(&mut self, s: &[u8], pos: i32) -> i32 {
        let (sid, end) = self.classify_selmao(s, pos);
        if sid != SELMAO_BO { return -1; }
        if self.ast_mode { self.ast_push_leaf(8, pos, end); }
        end
    }
    #[inline(always)]
    fn r_BOI(&mut self, s: &[u8], pos: i32) -> i32 {
        let (sid, end) = self.classify_selmao(s, pos);
        if sid != SELMAO_BOI { return -1; }
        if self.ast_mode { self.ast_push_leaf(9, pos, end); }
        end
    }
    #[inline(always)]
    fn r_BU(&mut self, s: &[u8], pos: i32) -> i32 {
        let (sid, end) = self.classify_selmao(s, pos);
        if sid != SELMAO_BU { return -1; }
        if self.ast_mode { self.ast_push_leaf(10, pos, end); }
        end
    }
    #[inline(always)]
    fn r_BY(&mut self, s: &[u8], pos: i32) -> i32 {
        let (sid, end) = self.classify_selmao(s, pos);
        if sid != SELMAO_BY { return -1; }
        if self.ast_mode { self.ast_push_leaf(11, pos, end); }
        end
    }
    #[inline(always)]
    fn r_CAhA(&mut self, s: &[u8], pos: i32) -> i32 {
        let (sid, end) = self.classify_selmao(s, pos);
        if sid != SELMAO_CAhA { return -1; }
        if self.ast_mode { self.ast_push_leaf(13, pos, end); }
        end
    }
    #[inline(always)]
    fn r_CAI(&mut self, s: &[u8], pos: i32) -> i32 {
        let (sid, end) = self.classify_selmao(s, pos);
        if sid != SELMAO_CAI { return -1; }
        if self.ast_mode { self.ast_push_leaf(12, pos, end); }
        end
    }
    #[inline(always)]
    fn r_CEI(&mut self, s: &[u8], pos: i32) -> i32 {
        let (sid, end) = self.classify_selmao(s, pos);
        if sid != SELMAO_CEI { return -1; }
        if self.ast_mode { self.ast_push_leaf(14, pos, end); }
        end
    }
    #[inline(always)]
    fn r_CEhE(&mut self, s: &[u8], pos: i32) -> i32 {
        let (sid, end) = self.classify_selmao(s, pos);
        if sid != SELMAO_CEhE { return -1; }
        if self.ast_mode { self.ast_push_leaf(15, pos, end); }
        end
    }
    #[inline(always)]
    fn r_CO(&mut self, s: &[u8], pos: i32) -> i32 {
        let (sid, end) = self.classify_selmao(s, pos);
        if sid != SELMAO_CO { return -1; }
        if self.ast_mode { self.ast_push_leaf(17, pos, end); }
        end
    }
    #[inline(always)]
    fn r_COI(&mut self, s: &[u8], pos: i32) -> i32 {
        let (sid, end) = self.classify_selmao(s, pos);
        if sid != SELMAO_COI { return -1; }
        if self.ast_mode { self.ast_push_leaf(18, pos, end); }
        end
    }
    #[inline(always)]
    fn r_CU(&mut self, s: &[u8], pos: i32) -> i32 {
        let (sid, end) = self.classify_selmao(s, pos);
        if sid != SELMAO_CU { return -1; }
        if self.ast_mode { self.ast_push_leaf(19, pos, end); }
        end
    }
    #[inline(always)]
    fn r_CUhE(&mut self, s: &[u8], pos: i32) -> i32 {
        let (sid, end) = self.classify_selmao(s, pos);
        if sid != SELMAO_CUhE { return -1; }
        if self.ast_mode { self.ast_push_leaf(20, pos, end); }
        end
    }
    #[inline(always)]
    fn r_DAhO(&mut self, s: &[u8], pos: i32) -> i32 {
        let (sid, end) = self.classify_selmao(s, pos);
        if sid != SELMAO_DAhO { return -1; }
        if self.ast_mode { self.ast_push_leaf(21, pos, end); }
        end
    }
    #[inline(always)]
    fn r_DOI(&mut self, s: &[u8], pos: i32) -> i32 {
        let (sid, end) = self.classify_selmao(s, pos);
        if sid != SELMAO_DOI { return -1; }
        if self.ast_mode { self.ast_push_leaf(22, pos, end); }
        end
    }
    #[inline(always)]
    fn r_DOhU(&mut self, s: &[u8], pos: i32) -> i32 {
        let (sid, end) = self.classify_selmao(s, pos);
        if sid != SELMAO_DOhU { return -1; }
        if self.ast_mode { self.ast_push_leaf(23, pos, end); }
        end
    }
    #[inline(always)]
    fn r_FA(&mut self, s: &[u8], pos: i32) -> i32 {
        let (sid, end) = self.classify_selmao(s, pos);
        if sid != SELMAO_FA { return -1; }
        if self.ast_mode { self.ast_push_leaf(24, pos, end); }
        end
    }
    #[inline(always)]
    fn r_FAhA(&mut self, s: &[u8], pos: i32) -> i32 {
        let (sid, end) = self.classify_selmao(s, pos);
        if sid != SELMAO_FAhA { return -1; }
        if self.ast_mode { self.ast_push_leaf(25, pos, end); }
        end
    }
    #[inline(always)]
    fn r_FAhO(&mut self, s: &[u8], pos: i32) -> i32 {
        let (sid, end) = self.classify_selmao(s, pos);
        if sid != SELMAO_FAhO { return -1; }
        if self.ast_mode { self.ast_push_leaf(26, pos, end); }
        end
    }
    #[inline(always)]
    fn r_FEhE(&mut self, s: &[u8], pos: i32) -> i32 {
        let (sid, end) = self.classify_selmao(s, pos);
        if sid != SELMAO_FEhE { return -1; }
        if self.ast_mode { self.ast_push_leaf(27, pos, end); }
        end
    }
    #[inline(always)]
    fn r_FEhU(&mut self, s: &[u8], pos: i32) -> i32 {
        let (sid, end) = self.classify_selmao(s, pos);
        if sid != SELMAO_FEhU { return -1; }
        if self.ast_mode { self.ast_push_leaf(28, pos, end); }
        end
    }
    #[inline(always)]
    fn r_FIhO(&mut self, s: &[u8], pos: i32) -> i32 {
        let (sid, end) = self.classify_selmao(s, pos);
        if sid != SELMAO_FIhO { return -1; }
        if self.ast_mode { self.ast_push_leaf(29, pos, end); }
        end
    }
    #[inline(always)]
    fn r_FOI(&mut self, s: &[u8], pos: i32) -> i32 {
        let (sid, end) = self.classify_selmao(s, pos);
        if sid != SELMAO_FOI { return -1; }
        if self.ast_mode { self.ast_push_leaf(30, pos, end); }
        end
    }
    #[inline(always)]
    fn r_FUhA(&mut self, s: &[u8], pos: i32) -> i32 {
        let (sid, end) = self.classify_selmao(s, pos);
        if sid != SELMAO_FUhA { return -1; }
        if self.ast_mode { self.ast_push_leaf(31, pos, end); }
        end
    }
    #[inline(always)]
    fn r_FUhE(&mut self, s: &[u8], pos: i32) -> i32 {
        let (sid, end) = self.classify_selmao(s, pos);
        if sid != SELMAO_FUhE { return -1; }
        if self.ast_mode { self.ast_push_leaf(32, pos, end); }
        end
    }
    #[inline(always)]
    fn r_FUhO(&mut self, s: &[u8], pos: i32) -> i32 {
        let (sid, end) = self.classify_selmao(s, pos);
        if sid != SELMAO_FUhO { return -1; }
        if self.ast_mode { self.ast_push_leaf(33, pos, end); }
        end
    }
    #[inline(always)]
    fn r_GA(&mut self, s: &[u8], pos: i32) -> i32 {
        let (sid, end) = self.classify_selmao(s, pos);
        if sid != SELMAO_GA { return -1; }
        if self.ast_mode { self.ast_push_leaf(34, pos, end); }
        end
    }
    #[inline(always)]
    fn r_GAhO(&mut self, s: &[u8], pos: i32) -> i32 {
        let (sid, end) = self.classify_selmao(s, pos);
        if sid != SELMAO_GAhO { return -1; }
        if self.ast_mode { self.ast_push_leaf(35, pos, end); }
        end
    }
    #[inline(always)]
    fn r_GEhU(&mut self, s: &[u8], pos: i32) -> i32 {
        let (sid, end) = self.classify_selmao(s, pos);
        if sid != SELMAO_GEhU { return -1; }
        if self.ast_mode { self.ast_push_leaf(36, pos, end); }
        end
    }
    #[inline(always)]
    fn r_GI(&mut self, s: &[u8], pos: i32) -> i32 {
        let (sid, end) = self.classify_selmao(s, pos);
        if sid != SELMAO_GI { return -1; }
        if self.ast_mode { self.ast_push_leaf(37, pos, end); }
        end
    }
    #[inline(always)]
    fn r_GIhA(&mut self, s: &[u8], pos: i32) -> i32 {
        let (sid, end) = self.classify_selmao(s, pos);
        if sid != SELMAO_GIhA { return -1; }
        if self.ast_mode { self.ast_push_leaf(38, pos, end); }
        end
    }
    #[inline(always)]
    fn r_GOI(&mut self, s: &[u8], pos: i32) -> i32 {
        let (sid, end) = self.classify_selmao(s, pos);
        if sid != SELMAO_GOI { return -1; }
        if self.ast_mode { self.ast_push_leaf(39, pos, end); }
        end
    }
    #[inline(always)]
    fn r_GOhA(&mut self, s: &[u8], pos: i32) -> i32 {
        let (sid, end) = self.classify_selmao(s, pos);
        if sid != SELMAO_GOhA { return -1; }
        if self.ast_mode { self.ast_push_leaf(40, pos, end); }
        end
    }
    #[inline(always)]
    fn r_GUhA(&mut self, s: &[u8], pos: i32) -> i32 {
        let (sid, end) = self.classify_selmao(s, pos);
        if sid != SELMAO_GUhA { return -1; }
        if self.ast_mode { self.ast_push_leaf(41, pos, end); }
        end
    }
    #[inline(always)]
    fn r_I(&mut self, s: &[u8], pos: i32) -> i32 {
        let (sid, end) = self.classify_selmao(s, pos);
        if sid != SELMAO_I { return -1; }
        if self.ast_mode { self.ast_push_leaf(42, pos, end); }
        end
    }
    #[inline(always)]
    fn r_JA(&mut self, s: &[u8], pos: i32) -> i32 {
        let (sid, end) = self.classify_selmao(s, pos);
        if sid != SELMAO_JA { return -1; }
        if self.ast_mode { self.ast_push_leaf(43, pos, end); }
        end
    }
    #[inline(always)]
    fn r_JAI(&mut self, s: &[u8], pos: i32) -> i32 {
        let (sid, end) = self.classify_selmao(s, pos);
        if sid != SELMAO_JAI { return -1; }
        if self.ast_mode { self.ast_push_leaf(44, pos, end); }
        end
    }
    #[inline(always)]
    fn r_JOhI(&mut self, s: &[u8], pos: i32) -> i32 {
        let (sid, end) = self.classify_selmao(s, pos);
        if sid != SELMAO_JOhI { return -1; }
        if self.ast_mode { self.ast_push_leaf(46, pos, end); }
        end
    }
    #[inline(always)]
    fn r_JOI(&mut self, s: &[u8], pos: i32) -> i32 {
        let (sid, end) = self.classify_selmao(s, pos);
        if sid != SELMAO_JOI { return -1; }
        if self.ast_mode { self.ast_push_leaf(45, pos, end); }
        end
    }
    #[inline(always)]
    fn r_KE(&mut self, s: &[u8], pos: i32) -> i32 {
        let (sid, end) = self.classify_selmao(s, pos);
        if sid != SELMAO_KE { return -1; }
        if self.ast_mode { self.ast_push_leaf(47, pos, end); }
        end
    }
    #[inline(always)]
    fn r_KEhE(&mut self, s: &[u8], pos: i32) -> i32 {
        let (sid, end) = self.classify_selmao(s, pos);
        if sid != SELMAO_KEhE { return -1; }
        if self.ast_mode { self.ast_push_leaf(49, pos, end); }
        end
    }
    #[inline(always)]
    fn r_KEI(&mut self, s: &[u8], pos: i32) -> i32 {
        let (sid, end) = self.classify_selmao(s, pos);
        if sid != SELMAO_KEI { return -1; }
        if self.ast_mode { self.ast_push_leaf(48, pos, end); }
        end
    }
    #[inline(always)]
    fn r_KI(&mut self, s: &[u8], pos: i32) -> i32 {
        let (sid, end) = self.classify_selmao(s, pos);
        if sid != SELMAO_KI { return -1; }
        if self.ast_mode { self.ast_push_leaf(50, pos, end); }
        end
    }
    #[inline(always)]
    fn r_KOhA(&mut self, s: &[u8], pos: i32) -> i32 {
        let (sid, end) = self.classify_selmao(s, pos);
        if sid != SELMAO_KOhA { return -1; }
        if self.ast_mode { self.ast_push_leaf(51, pos, end); }
        end
    }
    #[inline(always)]
    fn r_KU(&mut self, s: &[u8], pos: i32) -> i32 {
        let (sid, end) = self.classify_selmao(s, pos);
        if sid != SELMAO_KU { return -1; }
        if self.ast_mode { self.ast_push_leaf(52, pos, end); }
        end
    }
    #[inline(always)]
    fn r_KUhE(&mut self, s: &[u8], pos: i32) -> i32 {
        let (sid, end) = self.classify_selmao(s, pos);
        if sid != SELMAO_KUhE { return -1; }
        if self.ast_mode { self.ast_push_leaf(53, pos, end); }
        end
    }
    #[inline(always)]
    fn r_KUhO(&mut self, s: &[u8], pos: i32) -> i32 {
        let (sid, end) = self.classify_selmao(s, pos);
        if sid != SELMAO_KUhO { return -1; }
        if self.ast_mode { self.ast_push_leaf(54, pos, end); }
        end
    }
    #[inline(always)]
    fn r_LA(&mut self, s: &[u8], pos: i32) -> i32 {
        let (sid, end) = self.classify_selmao(s, pos);
        if sid != SELMAO_LA { return -1; }
        if self.ast_mode { self.ast_push_leaf(55, pos, end); }
        end
    }
    #[inline(always)]
    fn r_LAhE(&mut self, s: &[u8], pos: i32) -> i32 {
        let (sid, end) = self.classify_selmao(s, pos);
        if sid != SELMAO_LAhE { return -1; }
        if self.ast_mode { self.ast_push_leaf(57, pos, end); }
        end
    }
    #[inline(always)]
    fn r_LAU(&mut self, s: &[u8], pos: i32) -> i32 {
        let (sid, end) = self.classify_selmao(s, pos);
        if sid != SELMAO_LAU { return -1; }
        if self.ast_mode { self.ast_push_leaf(56, pos, end); }
        end
    }
    #[inline(always)]
    fn r_LE(&mut self, s: &[u8], pos: i32) -> i32 {
        let (sid, end) = self.classify_selmao(s, pos);
        if sid != SELMAO_LE { return -1; }
        if self.ast_mode { self.ast_push_leaf(58, pos, end); }
        end
    }
    #[inline(always)]
    fn r_LEhU(&mut self, s: &[u8], pos: i32) -> i32 {
        let (sid, end) = self.classify_selmao(s, pos);
        if sid != SELMAO_LEhU { return -1; }
        if self.ast_mode { self.ast_push_leaf(59, pos, end); }
        end
    }
    #[inline(always)]
    fn r_LI(&mut self, s: &[u8], pos: i32) -> i32 {
        let (sid, end) = self.classify_selmao(s, pos);
        if sid != SELMAO_LI { return -1; }
        if self.ast_mode { self.ast_push_leaf(60, pos, end); }
        end
    }
    #[inline(always)]
    fn r_LIhU(&mut self, s: &[u8], pos: i32) -> i32 {
        let (sid, end) = self.classify_selmao(s, pos);
        if sid != SELMAO_LIhU { return -1; }
        if self.ast_mode { self.ast_push_leaf(61, pos, end); }
        end
    }
    #[inline(always)]
    fn r_LOhO(&mut self, s: &[u8], pos: i32) -> i32 {
        let (sid, end) = self.classify_selmao(s, pos);
        if sid != SELMAO_LOhO { return -1; }
        if self.ast_mode { self.ast_push_leaf(62, pos, end); }
        end
    }
    #[inline(always)]
    fn r_LOhU(&mut self, s: &[u8], pos: i32) -> i32 {
        let (sid, end) = self.classify_selmao(s, pos);
        if sid != SELMAO_LOhU { return -1; }
        if self.ast_mode { self.ast_push_leaf(63, pos, end); }
        end
    }
    #[inline(always)]
    fn r_LU(&mut self, s: &[u8], pos: i32) -> i32 {
        let (sid, end) = self.classify_selmao(s, pos);
        if sid != SELMAO_LU { return -1; }
        if self.ast_mode { self.ast_push_leaf(65, pos, end); }
        end
    }
    #[inline(always)]
    fn r_LUhU(&mut self, s: &[u8], pos: i32) -> i32 {
        let (sid, end) = self.classify_selmao(s, pos);
        if sid != SELMAO_LUhU { return -1; }
        if self.ast_mode { self.ast_push_leaf(66, pos, end); }
        end
    }
    #[inline(always)]
    fn r_MAI(&mut self, s: &[u8], pos: i32) -> i32 {
        let (sid, end) = self.classify_selmao(s, pos);
        if sid != SELMAO_MAI { return -1; }
        if self.ast_mode { self.ast_push_leaf(67, pos, end); }
        end
    }
    #[inline(always)]
    fn r_MAhO(&mut self, s: &[u8], pos: i32) -> i32 {
        let (sid, end) = self.classify_selmao(s, pos);
        if sid != SELMAO_MAhO { return -1; }
        if self.ast_mode { self.ast_push_leaf(68, pos, end); }
        end
    }
    #[inline(always)]
    fn r_ME(&mut self, s: &[u8], pos: i32) -> i32 {
        let (sid, end) = self.classify_selmao(s, pos);
        if sid != SELMAO_ME { return -1; }
        if self.ast_mode { self.ast_push_leaf(69, pos, end); }
        end
    }
    #[inline(always)]
    fn r_MEhU(&mut self, s: &[u8], pos: i32) -> i32 {
        let (sid, end) = self.classify_selmao(s, pos);
        if sid != SELMAO_MEhU { return -1; }
        if self.ast_mode { self.ast_push_leaf(70, pos, end); }
        end
    }
    #[inline(always)]
    fn r_MOhE(&mut self, s: &[u8], pos: i32) -> i32 {
        let (sid, end) = self.classify_selmao(s, pos);
        if sid != SELMAO_MOhE { return -1; }
        if self.ast_mode { self.ast_push_leaf(72, pos, end); }
        end
    }
    #[inline(always)]
    fn r_MOhI(&mut self, s: &[u8], pos: i32) -> i32 {
        let (sid, end) = self.classify_selmao(s, pos);
        if sid != SELMAO_MOhI { return -1; }
        if self.ast_mode { self.ast_push_leaf(73, pos, end); }
        end
    }
    #[inline(always)]
    fn r_MOI(&mut self, s: &[u8], pos: i32) -> i32 {
        let (sid, end) = self.classify_selmao(s, pos);
        if sid != SELMAO_MOI { return -1; }
        if self.ast_mode { self.ast_push_leaf(71, pos, end); }
        end
    }
    #[inline(always)]
    fn r_NA(&mut self, s: &[u8], pos: i32) -> i32 {
        let (sid, end) = self.classify_selmao(s, pos);
        if sid != SELMAO_NA { return -1; }
        if self.ast_mode { self.ast_push_leaf(74, pos, end); }
        end
    }
    #[inline(always)]
    fn r_NAI(&mut self, s: &[u8], pos: i32) -> i32 {
        let (sid, end) = self.classify_selmao(s, pos);
        if sid != SELMAO_NAI { return -1; }
        if self.ast_mode { self.ast_push_leaf(75, pos, end); }
        end
    }
    #[inline(always)]
    fn r_NAhE(&mut self, s: &[u8], pos: i32) -> i32 {
        let (sid, end) = self.classify_selmao(s, pos);
        if sid != SELMAO_NAhE { return -1; }
        if self.ast_mode { self.ast_push_leaf(76, pos, end); }
        end
    }
    #[inline(always)]
    fn r_NAhU(&mut self, s: &[u8], pos: i32) -> i32 {
        let (sid, end) = self.classify_selmao(s, pos);
        if sid != SELMAO_NAhU { return -1; }
        if self.ast_mode { self.ast_push_leaf(77, pos, end); }
        end
    }
    #[inline(always)]
    fn r_NIhE(&mut self, s: &[u8], pos: i32) -> i32 {
        let (sid, end) = self.classify_selmao(s, pos);
        if sid != SELMAO_NIhE { return -1; }
        if self.ast_mode { self.ast_push_leaf(78, pos, end); }
        end
    }
    #[inline(always)]
    fn r_NIhO(&mut self, s: &[u8], pos: i32) -> i32 {
        let (sid, end) = self.classify_selmao(s, pos);
        if sid != SELMAO_NIhO { return -1; }
        if self.ast_mode { self.ast_push_leaf(79, pos, end); }
        end
    }
    #[inline(always)]
    fn r_NOI(&mut self, s: &[u8], pos: i32) -> i32 {
        let (sid, end) = self.classify_selmao(s, pos);
        if sid != SELMAO_NOI { return -1; }
        if self.ast_mode { self.ast_push_leaf(80, pos, end); }
        end
    }
    #[inline(always)]
    fn r_NU(&mut self, s: &[u8], pos: i32) -> i32 {
        let (sid, end) = self.classify_selmao(s, pos);
        if sid != SELMAO_NU { return -1; }
        if self.ast_mode { self.ast_push_leaf(81, pos, end); }
        end
    }
    #[inline(always)]
    fn r_NUhA(&mut self, s: &[u8], pos: i32) -> i32 {
        let (sid, end) = self.classify_selmao(s, pos);
        if sid != SELMAO_NUhA { return -1; }
        if self.ast_mode { self.ast_push_leaf(82, pos, end); }
        end
    }
    #[inline(always)]
    fn r_NUhI(&mut self, s: &[u8], pos: i32) -> i32 {
        let (sid, end) = self.classify_selmao(s, pos);
        if sid != SELMAO_NUhI { return -1; }
        if self.ast_mode { self.ast_push_leaf(83, pos, end); }
        end
    }
    #[inline(always)]
    fn r_NUhU(&mut self, s: &[u8], pos: i32) -> i32 {
        let (sid, end) = self.classify_selmao(s, pos);
        if sid != SELMAO_NUhU { return -1; }
        if self.ast_mode { self.ast_push_leaf(84, pos, end); }
        end
    }
    #[inline(always)]
    fn r_PA(&mut self, s: &[u8], pos: i32) -> i32 {
        let (sid, end) = self.classify_selmao(s, pos);
        if sid != SELMAO_PA { return -1; }
        if self.ast_mode { self.ast_push_leaf(85, pos, end); }
        end
    }
    #[inline(always)]
    fn r_PEhE(&mut self, s: &[u8], pos: i32) -> i32 {
        let (sid, end) = self.classify_selmao(s, pos);
        if sid != SELMAO_PEhE { return -1; }
        if self.ast_mode { self.ast_push_leaf(86, pos, end); }
        end
    }
    #[inline(always)]
    fn r_PEhO(&mut self, s: &[u8], pos: i32) -> i32 {
        let (sid, end) = self.classify_selmao(s, pos);
        if sid != SELMAO_PEhO { return -1; }
        if self.ast_mode { self.ast_push_leaf(87, pos, end); }
        end
    }
    #[inline(always)]
    fn r_PU(&mut self, s: &[u8], pos: i32) -> i32 {
        let (sid, end) = self.classify_selmao(s, pos);
        if sid != SELMAO_PU { return -1; }
        if self.ast_mode { self.ast_push_leaf(88, pos, end); }
        end
    }
    #[inline(always)]
    fn r_RAhO(&mut self, s: &[u8], pos: i32) -> i32 {
        let (sid, end) = self.classify_selmao(s, pos);
        if sid != SELMAO_RAhO { return -1; }
        if self.ast_mode { self.ast_push_leaf(89, pos, end); }
        end
    }
    #[inline(always)]
    fn r_ROI(&mut self, s: &[u8], pos: i32) -> i32 {
        let (sid, end) = self.classify_selmao(s, pos);
        if sid != SELMAO_ROI { return -1; }
        if self.ast_mode { self.ast_push_leaf(90, pos, end); }
        end
    }
    #[inline(always)]
    fn r_SA(&mut self, s: &[u8], pos: i32) -> i32 {
        let (sid, end) = self.classify_selmao(s, pos);
        if sid != SELMAO_SA { return -1; }
        if self.ast_mode { self.ast_push_leaf(91, pos, end); }
        end
    }
    #[inline(always)]
    fn r_SE(&mut self, s: &[u8], pos: i32) -> i32 {
        let (sid, end) = self.classify_selmao(s, pos);
        if sid != SELMAO_SE { return -1; }
        if self.ast_mode { self.ast_push_leaf(92, pos, end); }
        end
    }
    #[inline(always)]
    fn r_SEI(&mut self, s: &[u8], pos: i32) -> i32 {
        let (sid, end) = self.classify_selmao(s, pos);
        if sid != SELMAO_SEI { return -1; }
        if self.ast_mode { self.ast_push_leaf(93, pos, end); }
        end
    }
    #[inline(always)]
    fn r_SEhU(&mut self, s: &[u8], pos: i32) -> i32 {
        let (sid, end) = self.classify_selmao(s, pos);
        if sid != SELMAO_SEhU { return -1; }
        if self.ast_mode { self.ast_push_leaf(94, pos, end); }
        end
    }
    #[inline(always)]
    fn r_SI(&mut self, s: &[u8], pos: i32) -> i32 {
        let (sid, end) = self.classify_selmao(s, pos);
        if sid != SELMAO_SI { return -1; }
        if self.ast_mode { self.ast_push_leaf(95, pos, end); }
        end
    }
    #[inline(always)]
    fn r_SOI(&mut self, s: &[u8], pos: i32) -> i32 {
        let (sid, end) = self.classify_selmao(s, pos);
        if sid != SELMAO_SOI { return -1; }
        if self.ast_mode { self.ast_push_leaf(96, pos, end); }
        end
    }
    #[inline(always)]
    fn r_SU(&mut self, s: &[u8], pos: i32) -> i32 {
        let (sid, end) = self.classify_selmao(s, pos);
        if sid != SELMAO_SU { return -1; }
        if self.ast_mode { self.ast_push_leaf(97, pos, end); }
        end
    }
    #[inline(always)]
    fn r_TAhE(&mut self, s: &[u8], pos: i32) -> i32 {
        let (sid, end) = self.classify_selmao(s, pos);
        if sid != SELMAO_TAhE { return -1; }
        if self.ast_mode { self.ast_push_leaf(98, pos, end); }
        end
    }
    #[inline(always)]
    fn r_TEI(&mut self, s: &[u8], pos: i32) -> i32 {
        let (sid, end) = self.classify_selmao(s, pos);
        if sid != SELMAO_TEI { return -1; }
        if self.ast_mode { self.ast_push_leaf(99, pos, end); }
        end
    }
    #[inline(always)]
    fn r_TEhU(&mut self, s: &[u8], pos: i32) -> i32 {
        let (sid, end) = self.classify_selmao(s, pos);
        if sid != SELMAO_TEhU { return -1; }
        if self.ast_mode { self.ast_push_leaf(100, pos, end); }
        end
    }
    #[inline(always)]
    fn r_TO(&mut self, s: &[u8], pos: i32) -> i32 {
        let (sid, end) = self.classify_selmao(s, pos);
        if sid != SELMAO_TO { return -1; }
        if self.ast_mode { self.ast_push_leaf(101, pos, end); }
        end
    }
    #[inline(always)]
    fn r_TOI(&mut self, s: &[u8], pos: i32) -> i32 {
        let (sid, end) = self.classify_selmao(s, pos);
        if sid != SELMAO_TOI { return -1; }
        if self.ast_mode { self.ast_push_leaf(102, pos, end); }
        end
    }
    #[inline(always)]
    fn r_TUhE(&mut self, s: &[u8], pos: i32) -> i32 {
        let (sid, end) = self.classify_selmao(s, pos);
        if sid != SELMAO_TUhE { return -1; }
        if self.ast_mode { self.ast_push_leaf(103, pos, end); }
        end
    }
    #[inline(always)]
    fn r_TUhU(&mut self, s: &[u8], pos: i32) -> i32 {
        let (sid, end) = self.classify_selmao(s, pos);
        if sid != SELMAO_TUhU { return -1; }
        if self.ast_mode { self.ast_push_leaf(104, pos, end); }
        end
    }
    #[inline(always)]
    fn r_UI(&mut self, s: &[u8], pos: i32) -> i32 {
        let (sid, end) = self.classify_selmao(s, pos);
        if sid != SELMAO_UI { return -1; }
        if self.ast_mode { self.ast_push_leaf(105, pos, end); }
        end
    }
    #[inline(always)]
    fn r_VA(&mut self, s: &[u8], pos: i32) -> i32 {
        let (sid, end) = self.classify_selmao(s, pos);
        if sid != SELMAO_VA { return -1; }
        if self.ast_mode { self.ast_push_leaf(106, pos, end); }
        end
    }
    #[inline(always)]
    fn r_VAU(&mut self, s: &[u8], pos: i32) -> i32 {
        let (sid, end) = self.classify_selmao(s, pos);
        if sid != SELMAO_VAU { return -1; }
        if self.ast_mode { self.ast_push_leaf(107, pos, end); }
        end
    }
    #[inline(always)]
    fn r_VEhA(&mut self, s: &[u8], pos: i32) -> i32 {
        let (sid, end) = self.classify_selmao(s, pos);
        if sid != SELMAO_VEhA { return -1; }
        if self.ast_mode { self.ast_push_leaf(109, pos, end); }
        end
    }
    #[inline(always)]
    fn r_VEI(&mut self, s: &[u8], pos: i32) -> i32 {
        let (sid, end) = self.classify_selmao(s, pos);
        if sid != SELMAO_VEI { return -1; }
        if self.ast_mode { self.ast_push_leaf(108, pos, end); }
        end
    }
    #[inline(always)]
    fn r_VEhO(&mut self, s: &[u8], pos: i32) -> i32 {
        let (sid, end) = self.classify_selmao(s, pos);
        if sid != SELMAO_VEhO { return -1; }
        if self.ast_mode { self.ast_push_leaf(110, pos, end); }
        end
    }
    #[inline(always)]
    fn r_VIhA(&mut self, s: &[u8], pos: i32) -> i32 {
        let (sid, end) = self.classify_selmao(s, pos);
        if sid != SELMAO_VIhA { return -1; }
        if self.ast_mode { self.ast_push_leaf(111, pos, end); }
        end
    }
    #[inline(always)]
    fn r_VUhO(&mut self, s: &[u8], pos: i32) -> i32 {
        let (sid, end) = self.classify_selmao(s, pos);
        if sid != SELMAO_VUhO { return -1; }
        if self.ast_mode { self.ast_push_leaf(112, pos, end); }
        end
    }
    #[inline(always)]
    fn r_VUhU(&mut self, s: &[u8], pos: i32) -> i32 {
        let (sid, end) = self.classify_selmao(s, pos);
        if sid != SELMAO_VUhU { return -1; }
        if self.ast_mode { self.ast_push_leaf(113, pos, end); }
        end
    }
    #[inline(always)]
    fn r_XI(&mut self, s: &[u8], pos: i32) -> i32 {
        let (sid, end) = self.classify_selmao(s, pos);
        if sid != SELMAO_XI { return -1; }
        if self.ast_mode { self.ast_push_leaf(114, pos, end); }
        end
    }
    #[inline(always)]
    fn r_ZAhO(&mut self, s: &[u8], pos: i32) -> i32 {
        let (sid, end) = self.classify_selmao(s, pos);
        if sid != SELMAO_ZAhO { return -1; }
        if self.ast_mode { self.ast_push_leaf(116, pos, end); }
        end
    }
    #[inline(always)]
    fn r_ZEI(&mut self, s: &[u8], pos: i32) -> i32 {
        let (sid, end) = self.classify_selmao(s, pos);
        if sid != SELMAO_ZEI { return -1; }
        if self.ast_mode { self.ast_push_leaf(117, pos, end); }
        end
    }
    #[inline(always)]
    fn r_ZEhA(&mut self, s: &[u8], pos: i32) -> i32 {
        let (sid, end) = self.classify_selmao(s, pos);
        if sid != SELMAO_ZEhA { return -1; }
        if self.ast_mode { self.ast_push_leaf(118, pos, end); }
        end
    }
    #[inline(always)]
    fn r_ZI(&mut self, s: &[u8], pos: i32) -> i32 {
        let (sid, end) = self.classify_selmao(s, pos);
        if sid != SELMAO_ZI { return -1; }
        if self.ast_mode { self.ast_push_leaf(119, pos, end); }
        end
    }
    #[inline(always)]
    fn r_ZIhE(&mut self, s: &[u8], pos: i32) -> i32 {
        let (sid, end) = self.classify_selmao(s, pos);
        if sid != SELMAO_ZIhE { return -1; }
        if self.ast_mode { self.ast_push_leaf(120, pos, end); }
        end
    }
    #[inline(always)]
    fn r_ZO(&mut self, s: &[u8], pos: i32) -> i32 {
        let (sid, end) = self.classify_selmao(s, pos);
        if sid != SELMAO_ZO { return -1; }
        if self.ast_mode { self.ast_push_leaf(121, pos, end); }
        end
    }
    #[inline(always)]
    fn r_ZOI(&mut self, s: &[u8], pos: i32) -> i32 {
        let (sid, end) = self.classify_selmao(s, pos);
        if sid != SELMAO_ZOI { return -1; }
        if self.ast_mode { self.ast_push_leaf(122, pos, end); }
        end
    }
    #[inline(always)]
    fn r_ZOhU(&mut self, s: &[u8], pos: i32) -> i32 {
        let (sid, end) = self.classify_selmao(s, pos);
        if sid != SELMAO_ZOhU { return -1; }
        if self.ast_mode { self.ast_push_leaf(125, pos, end); }
        end
    }
    fn r_cmavo(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 146);
        let memo_key = self.memo_key(pos, 146);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let res = self.r_CMAVO(s, pos);
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    fn r_ybu(&mut self, s: &[u8], pos: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 298);
        let memo_key = self.memo_key(pos, 298);
        if let Some(v) = self.memo_get(memo_idx, memo_key) { return v; }
        let mut q7712: i32 = pos;
        let sv7713 = self.ast_checkpoint();
        let t7714 = self.r_Y_clause(s, q7712);
        q7712 = t7714;
        if q7712 >= 0 {
            let t7715 = self.r_BU_clause(s, q7712);
            q7712 = t7715;
        }
        if q7712 < 0 { self.ast_restore(sv7713); }
        let res = q7712;
        if res > self.max_pos { self.max_pos = res; }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
}

impl Default for LojbanParser {
    fn default() -> Self { Self::new() }
}

// Single-instance synchronous ABI: the host must not call concurrently or
// mutate the input buffer during a parse. All lengths/positions are bytes.
#[cfg(target_arch = "wasm32")]
mod wasm_exports {
    use super::{LojbanParser, ParseLimit, StartRule};

    const INPUT_CAP: usize = 256 * 1024;
    static mut INPUT_BUF: [u8; INPUT_CAP] = [0u8; INPUT_CAP];
    static mut PARSER: LojbanParser = LojbanParser::new();
    // 0 = no error; 1 = input length; 2 = recursion limit; 3 = invalid rule.
    static mut ABI_ERROR: i32 = 0;

    #[panic_handler]
    fn panic(_info: &core::panic::PanicInfo) -> ! {
        core::arch::wasm32::unreachable()
    }

    #[no_mangle]
    pub extern "C" fn input_ptr() -> *mut u8 { core::ptr::addr_of_mut!(INPUT_BUF).cast::<u8>() }
    #[no_mangle]
    pub extern "C" fn input_cap() -> i32 { INPUT_CAP as i32 }
    #[no_mangle]
    pub extern "C" fn memo_bytes() -> i32 { unsafe { PARSER.memo_bytes() as i32 } }
    #[no_mangle]
    pub extern "C" fn max_pos() -> i32 { unsafe { PARSER.max_pos() } }
    #[no_mangle]
    pub extern "C" fn ast_ptr() -> *const u32 { unsafe { core::ptr::addr_of!(PARSER.ast_buf).cast::<u32>() } }
    #[no_mangle]
    pub extern "C" fn ast_len() -> i32 { unsafe { PARSER.ast_slice().len() as i32 } }
    #[no_mangle]
    pub extern "C" fn ast_truncated() -> i32 { unsafe { PARSER.ast_truncated() as i32 } }
    #[no_mangle]
    pub extern "C" fn parse_error() -> i32 { unsafe { ABI_ERROR } }

    fn run(len: i32, start_id: i32, ast: bool) -> i32 {
        unsafe {
            ABI_ERROR = 0;
            // Clear previous observable state even for malformed ABI calls.
            PARSER.ast_len = 0;
            PARSER.ast_truncated = false;
            PARSER.max_pos = 0;
            PARSER.limit_error = None;
            if len < 0 || len as usize > INPUT_CAP { ABI_ERROR = 1; return -1; }
            let rule = match StartRule::from_id(start_id) {
                Some(r) => r,
                None => { ABI_ERROR = 3; return -1; }
            };
            let input = core::slice::from_raw_parts(core::ptr::addr_of!(INPUT_BUF).cast::<u8>(), len as usize);
            let result = if ast { PARSER.parse_bytes_ast(input, rule) } else { PARSER.parse_bytes(input, rule) };
            ABI_ERROR = match PARSER.limit_error() {
                None => 0,
                Some(ParseLimit::InputTooLong) => 1,
                Some(ParseLimit::RecursionLimit) => 2,
            };
            result
        }
    }
    #[no_mangle]
    pub extern "C" fn parse(len: i32, start_id: i32) -> i32 { run(len, start_id, false) }
    #[no_mangle]
    pub extern "C" fn parse_ast(len: i32, start_id: i32) -> i32 { run(len, start_id, true) }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;

    fn full(parser: &mut LojbanParser, input: &[u8], rule: StartRule) -> bool {
        let end = parser.parse_bytes(input, rule);
        end >= 0 && end as usize == input.len()
    }

    fn check_ast(events: &[u32], input_len: usize) {
        assert_eq!(events.len() % 2, 0);
        let mut stack = Vec::new();
        for event in events.chunks_exact(2) {
            let id = event[0] >> 1;
            let pos = event[1] as usize;
            assert!(pos <= input_len);
            if event[0] & 1 == 0 {
                if let Some(&(_, parent_start)) = stack.last() {
                    assert!(pos >= parent_start);
                }
                stack.push((id, pos));
            } else {
                let (open_id, start) = stack.pop().expect("unmatched exit");
                assert_eq!(id, open_id);
                assert!(pos >= start);
            }
        }
        assert!(stack.is_empty(), "unmatched enter");
    }

    #[test]
    fn basic_text_and_ast_agree() {
        let mut p = LojbanParser::new();
        for input in ["", "mi klama", "mi tavla do", "le mlatu cu citka", "mi y klama", "coi do"] {
            assert_eq!(p.parse(input, StartRule::LojbanText), input.len() as i32, "{input}");
            assert_eq!(p.parse_bytes_ast(input.as_bytes(), StartRule::LojbanText), input.len() as i32, "{input}");
            assert!(!p.ast_truncated());
            check_ast(p.ast_slice(), input.len());
        }
    }

    #[test]
    fn repeated_parse_and_invalid_input_clear_ast() {
        let mut p = LojbanParser::new();
        let good = b"mi klama";
        assert_eq!(p.parse_bytes_ast(good, StartRule::LojbanText), good.len() as i32);
        let expected = p.ast_slice().to_vec();
        assert!(!expected.is_empty());
        assert_eq!(p.parse_bytes_ast(b"zoi gy hello xy", StartRule::LojbanText), -1);
        assert!(p.ast_slice().is_empty());
        assert!(!p.ast_truncated());
        assert_eq!(p.parse_bytes(good, StartRule::LojbanText), good.len() as i32);
        assert!(p.ast_slice().is_empty());
        assert_eq!(p.parse_bytes_ast(good, StartRule::LojbanText), good.len() as i32);
        assert_eq!(p.ast_slice(), expected.as_slice());
    }

    #[test]
    fn quote_delimiter_is_not_truncated() {
        let mut p = LojbanParser::new();
        let a = format!("{}b", "ba".repeat(128));
        let b = format!("{}d", "ba".repeat(128));
        assert!(p.accepts(&format!("zoi {a} hi {a}")));
        assert!(!p.accepts(&format!("zoi {a} hi {b}")));
        assert!(p.accepts(&format!("zoi {a} hi {b} {a}")));
        assert!(!LojbanParser::zoi_delimiters_equal(a.as_bytes(), b.as_bytes()));
    }

    #[test]
    fn quote_delimiter_normalization_and_spacing() {
        let mut p = LojbanParser::new();
        for input in ["zoi gy hello GY", "zoi gy y hello gy", "zoi gy hello gy y",
                      "zoi gy 日本語 gy", "zoi gy hello gy .i zoi xy world xy"] {
            assert!(p.accepts(input), "{input}");
            assert_eq!(p.parse_bytes_ast(input.as_bytes(), StartRule::LojbanText), input.len() as i32);
            check_ast(p.ast_slice(), input.len());
        }
        assert!(!p.accepts("zoi gy hello xy"));
        assert!(LojbanParser::zoi_delimiters_equal(b"B,aH,a", b"ba'a"));
    }

    #[test]
    fn zoi_word_does_not_reuse_result_for_another_delimiter() {
        let mut p = LojbanParser::new();
        let input = b"gy ";
        p.parse_bytes(input, StartRule::Cmavo);
        assert_eq!(p.r_zoi_word(input, 0, b"gy"), -1);
        assert_eq!(p.r_zoi_word(input, 0, b"xy"), input.len() as i32);
        assert_eq!(p.r_zoi_word(input, 0, b"gy"), -1);
    }

    #[test]
    fn erase_scan_does_not_reject_unspaced_cluster() {
        let mut p = LojbanParser::new();
        for input in ["mi siklama", "mi si klama", "mi suklama", "mi su klama"] {
            assert!(p.accepts(input), "{input}");
        }
    }

    #[test]
    fn ast_records_y_clause_even_after_lookahead() {
        let mut p = LojbanParser::new();
        let input = b"mi y klama";
        assert_eq!(p.parse_bytes_ast(input, StartRule::LojbanText), input.len() as i32);
        assert!(p.ast_slice().chunks_exact(2).any(|e| e[0] == (115 << 1) && e[1] == 3));
        check_ast(p.ast_slice(), input.len());
    }

    #[test]
    fn ast_overflow_rolls_back_with_failed_branch() {
        let mut p = LojbanParser::new();
        p.ast_len = AST_CAP - 2;
        let mark = p.ast_checkpoint();
        p.ast_push_leaf(1, 0, 1);
        assert!(p.ast_truncated());
        p.ast_restore(mark);
        assert!(!p.ast_truncated());
        p.ast_push_enter(1, 0);
        assert_eq!(p.ast_len, AST_CAP);
    }

    #[test]
    fn ast_overflow_never_exposes_unbalanced_tree() {
        let mut p = LojbanParser::new();
        let input = format!("mi klama{}", " .i mi klama".repeat(600));
        assert_eq!(p.parse_bytes_ast(input.as_bytes(), StartRule::LojbanText), input.len() as i32);
        assert!(p.ast_truncated());
        assert!(p.ast_slice().is_empty());
        assert!(p.accepts("mi klama"));
        assert!(!p.ast_truncated());
    }

    #[test]
    fn resource_limit_is_distinct_and_parser_is_reusable() {
        let mut p = LojbanParser::new();
        p.set_recursion_limit(1);
        assert_eq!(p.parse("mi klama", StartRule::LojbanText), -1);
        assert_eq!(p.limit_error(), Some(ParseLimit::RecursionLimit));
        assert!(p.ast_slice().is_empty());
        p.set_recursion_limit(DEFAULT_RECURSION_LIMIT);
        assert!(p.accepts("mi klama"));
        assert_eq!(p.limit_error(), None);
    }

    #[test]
    fn start_rule_names_and_memo_capacity() {
        let mut p = LojbanParser::new();
        for (name, rule) in [("brivla", StartRule::Brivla), ("BRIVLA", StartRule::Brivla),
                             ("cmevla", StartRule::Cmevla), ("CMAVO", StartRule::Cmavo)] {
            assert_eq!(StartRule::from_name(name), Some(rule));
            assert_eq!(StartRule::from_id(rule as i32), Some(rule));
        }
        assert!(StartRule::from_name("typo").is_none());
        assert_eq!(p.memo_bytes(), 32 * 1024);
        assert!(full(&mut p, b"klama", StartRule::Gismu));
        assert!(full(&mut p, b"klama", StartRule::Brivla));
        assert!(full(&mut p, b"mi", StartRule::Cmavo));
    }

    #[test]
    fn flat_paragraphs_do_not_consume_recursion_budget() {
        let mut p = Box::new(LojbanParser::new());
        let input = format!("mi klama{}", " ni'o mi klama".repeat(399));
        assert!(p.accepts(&input));
        assert_eq!(p.limit_error(), None);
        let short = "mi klama ni'o do cadzu ni'o mi tavla";
        assert_eq!(p.parse_bytes_ast(short.as_bytes(), StartRule::LojbanText), short.len() as i32);
        assert!(!p.ast_truncated());
        check_ast(p.ast_slice(), short.len());
        let enters = p.ast_slice().chunks_exact(2).filter(|e| e[0] == 154 << 1).count();
        let exits = p.ast_slice().chunks_exact(2).filter(|e| e[0] == (154 << 1 | 1)).count();
        assert_eq!((enters, exits), (3, 3));
    }

    // The event stream must contain one adjacent enter/exit pair per atomic
    // lexical node, even when the recognizer uses a previously memoized result.
    fn assert_atomic_nodes(events: &[u32]) {
        const ATOMIC: [u32; 8] = [16, 126, 132, 137, 147, 184, 185, 186];
        for (i, event) in events.chunks_exact(2).enumerate() {
            if event[0] & 1 == 0 && ATOMIC.contains(&(event[0] >> 1)) {
                assert_eq!(events.get(i * 2 + 2), Some(&(event[0] | 1)),
                           "atomic node {} has a child", event[0] >> 1);
            }
        }
    }

    fn has_leaf(events: &[u32], id: u32, start: usize, end: usize) -> bool {
        events.chunks_exact(2).enumerate().any(|(i, _)| {
            events.get(i * 2..i * 2 + 4) == Some(&[id << 1, start as u32,
                (id << 1) | 1, end as u32][..])
        })
    }

    #[test]
    fn atomic_lexical_start_rules_cover_the_entire_word() {
        let mut p = Box::new(LojbanParser::new());
        for (word, rule, id) in [
            ("blanygerku", StartRule::Lujvo, 147),
            ("rinsybakni", StartRule::Lujvo, 147),
            ("nuntavla", StartRule::Lujvo, 147),
            ("xagzmadu", StartRule::Lujvo, 147),
            ("klama", StartRule::Gismu, 137),
            ("cidjrspageti", StartRule::Fuhivla, 132),
            ("djan", StartRule::Cmevla, 16),
        ] {
            assert_eq!(p.parse(word, rule), word.len() as i32, "{word}");
            assert_eq!(p.parse_bytes_ast(word.as_bytes(), rule), word.len() as i32, "{word}");
            assert_eq!(p.ast_slice(), &[id << 1, 0, (id << 1) | 1, word.len() as u32]);
            assert!(!p.ast_truncated());
        }
    }

    #[test]
    fn lujvo_leaves_inside_sentences_keep_all_rafsi() {
        let mut p = Box::new(LojbanParser::new());
        for word in ["blanygerku", "rinsybakni", "nuntavla", "xagzmadu"] {
            let input = format!("mi {word}");
            assert!(p.accepts(&input));
            assert_eq!(p.parse_bytes_ast(input.as_bytes(), StartRule::LojbanText), input.len() as i32);
            check_ast(p.ast_slice(), input.len());
            assert_atomic_nodes(p.ast_slice());
            assert!(has_leaf(p.ast_slice(), 147, 3, input.len()), "{input}");
        }
    }

    #[test]
    fn zo_quotes_hesitation_instead_of_skipping_it() {
        let mut p = Box::new(LojbanParser::new());
        for (input, start, end) in [("zo y cu cmavo", 3, 5), ("zo yy cu cmavo", 3, 6),
                                    ("zo .Y. cu cmavo", 4, 7), ("zo y", 3, 4),
                                    ("zo klama cu valsi", 3, 9)] {
            assert!(p.accepts(input), "{input}");
            assert_eq!(p.parse_bytes_ast(input.as_bytes(), StartRule::LojbanText), input.len() as i32);
            assert_atomic_nodes(p.ast_slice());
            assert!(has_leaf(p.ast_slice(), 126, start, end), "{input}: {:?}", p.ast_slice());
        }
        assert!(!p.accepts("zo"));
        // Erasure uses a second ZO production; the entire quotation is one unit.
        assert!(p.accepts("zo y si mi klama"));
        assert!(p.accepts("zo yy su mi klama"));
    }

    #[test]
    fn atomic_zoi_preserves_delimiter_and_utf8_body_spans() {
        let mut p = Box::new(LojbanParser::new());
        let input = "zoi blanygerku 日本語 blanygerku";
        let body = input.find("日本語").unwrap();
        let close = input.rfind("blanygerku").unwrap();
        assert!(p.accepts(input));
        assert_eq!(p.parse_bytes_ast(input.as_bytes(), StartRule::LojbanText), input.len() as i32);
        check_ast(p.ast_slice(), input.len());
        assert_atomic_nodes(p.ast_slice());
        assert!(has_leaf(p.ast_slice(), 185, 4, body));
        assert!(has_leaf(p.ast_slice(), 186, body, close));
        assert!(has_leaf(p.ast_slice(), 184, close, input.len()));
        assert!(!p.accepts("zoi blanygerku 日本語 rinsybakni"));
    }

    #[test]
    fn atomic_leaf_is_emitted_on_cache_hit_and_overflow_is_transactional() {
        let mut p = Box::new(LojbanParser::new());
        let input = b"blanygerku";
        assert_eq!(p.parse_bytes(input, StartRule::Lujvo), input.len() as i32);
        p.ast_mode = true;
        assert_eq!(p.r_lujvo(input, 0), input.len() as i32);
        assert_eq!(p.ast_slice(), &[147 << 1, 0, 147 << 1 | 1, input.len() as u32]);
        p.ast_len = AST_CAP - 2;
        let mark = p.ast_checkpoint();
        assert_eq!(p.r_lujvo(input, 0), input.len() as i32);
        assert!(p.ast_truncated());
        assert_eq!(p.ast_len, AST_CAP - 2);
        p.ast_restore(mark);
        assert!(!p.ast_truncated());
        assert!(p.ast_mode);
    }

}
