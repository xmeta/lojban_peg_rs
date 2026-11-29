//! 音韻論・字句判定・selma'o 分類用の静的参照テーブルと純粋ヘルパ関数群。

// 0x01: 有声子音 (voiced), 0x02: 無声子音 (unvoiced), 0x10: y/Y
pub(crate) const F_SYLLABIC: u8 = 0x04;
pub(crate) const F_CONS: u8 = 0x07;
pub(crate) const F_VOWEL: u8 = 0x08;
pub(crate) const F_VY: u8 = 0x18;
pub(crate) const F_H: u8 = 0x20;
pub(crate) const F_SPACE: u8 = 0x40;
pub(crate) const F_STRESSED: u8 = 0x80;

#[rustfmt::skip]
pub(crate) const CHAR_FLAGS: [u8; 256] = [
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

#[rustfmt::skip]
pub(crate) const FORBIDDEN_PAIR_MASK: [u32; 32] = [
    0x00000000, 0x00000000, 0x0119084C, 0x0548049C, 0x01190858, 0x00000000, 0x044004D4, 0x011908C8,
    0x00000000, 0x00000000, 0x05190C48, 0x05400C94, 0x00001000, 0x04002000, 0x00004000, 0x00000000,
    0x04410494, 0x00000000, 0x00040000, 0x0448049C, 0x04500494, 0x00000000, 0x01590848, 0x00000000,
    0x05400C9C, 0x00000000, 0x05190C48, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];

#[rustfmt::skip]
pub(crate) const INITIAL_PAIR_MASK: [u32; 32] = [
    0x00000000, 0x00000000, 0x00041000, 0x00157840, 0x04040400, 0x00000000, 0x00041000, 0x00041000,
    0x00000000, 0x00000000, 0x00402094, 0x00041000, 0x00000000, 0x00041000, 0x00000000, 0x00000000,
    0x00041000, 0x00000000, 0x00000000, 0x00157840, 0x000C0008, 0x00000000, 0x00041000, 0x00000000,
    0x00041000, 0x00000000, 0x00402094, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];

/// 全 121 selma'o（597語）の最小フラット Trie ノード（16バイト境界）。
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct TrieNode {
    pub(crate) next: [u16; 7],
    pub(crate) selmao: u8,
    pub(crate) has_child: u8,
}

#[allow(non_upper_case_globals)]
pub(crate) mod selmao {
    pub(crate) const SELMAO_A: u8 = 1;
    pub(crate) const SELMAO_BAI: u8 = 2;
    pub(crate) const SELMAO_BAhE: u8 = 3;
    pub(crate) const SELMAO_BE: u8 = 4;
    pub(crate) const SELMAO_BEI: u8 = 5;
    pub(crate) const SELMAO_BEhO: u8 = 6;
    pub(crate) const SELMAO_BIhE: u8 = 7;
    pub(crate) const SELMAO_BIhI: u8 = 8;
    pub(crate) const SELMAO_BO: u8 = 9;
    pub(crate) const SELMAO_BOI: u8 = 10;
    pub(crate) const SELMAO_BU: u8 = 11;
    pub(crate) const SELMAO_BY: u8 = 12;
    pub(crate) const SELMAO_CAI: u8 = 13;
    pub(crate) const SELMAO_CAhA: u8 = 14;
    pub(crate) const SELMAO_CEI: u8 = 15;
    pub(crate) const SELMAO_CEhE: u8 = 16;
    pub(crate) const SELMAO_CO: u8 = 17;
    pub(crate) const SELMAO_COI: u8 = 18;
    pub(crate) const SELMAO_CU: u8 = 19;
    pub(crate) const SELMAO_CUhE: u8 = 20;
    pub(crate) const SELMAO_DAhO: u8 = 21;
    pub(crate) const SELMAO_DOI: u8 = 22;
    pub(crate) const SELMAO_DOhU: u8 = 23;
    pub(crate) const SELMAO_FA: u8 = 24;
    pub(crate) const SELMAO_FAhA: u8 = 25;
    pub(crate) const SELMAO_FAhO: u8 = 26;
    pub(crate) const SELMAO_FEhE: u8 = 27;
    pub(crate) const SELMAO_FEhU: u8 = 28;
    pub(crate) const SELMAO_FIhO: u8 = 29;
    pub(crate) const SELMAO_FOI: u8 = 30;
    pub(crate) const SELMAO_FUhA: u8 = 31;
    pub(crate) const SELMAO_FUhE: u8 = 32;
    pub(crate) const SELMAO_FUhO: u8 = 33;
    pub(crate) const SELMAO_GA: u8 = 34;
    pub(crate) const SELMAO_GAhO: u8 = 35;
    pub(crate) const SELMAO_GEhU: u8 = 36;
    pub(crate) const SELMAO_GI: u8 = 37;
    pub(crate) const SELMAO_GIhA: u8 = 38;
    pub(crate) const SELMAO_GOI: u8 = 39;
    pub(crate) const SELMAO_GOhA: u8 = 40;
    pub(crate) const SELMAO_GUhA: u8 = 41;
    pub(crate) const SELMAO_I: u8 = 42;
    pub(crate) const SELMAO_JA: u8 = 43;
    pub(crate) const SELMAO_JAI: u8 = 44;
    pub(crate) const SELMAO_JOI: u8 = 45;
    pub(crate) const SELMAO_JOhI: u8 = 46;
    pub(crate) const SELMAO_KE: u8 = 47;
    pub(crate) const SELMAO_KEI: u8 = 48;
    pub(crate) const SELMAO_KEhE: u8 = 49;
    pub(crate) const SELMAO_KI: u8 = 50;
    pub(crate) const SELMAO_KOhA: u8 = 51;
    pub(crate) const SELMAO_KU: u8 = 52;
    pub(crate) const SELMAO_KUhE: u8 = 53;
    pub(crate) const SELMAO_KUhO: u8 = 54;
    pub(crate) const SELMAO_LA: u8 = 55;
    pub(crate) const SELMAO_LAU: u8 = 56;
    pub(crate) const SELMAO_LAhE: u8 = 57;
    pub(crate) const SELMAO_LE: u8 = 58;
    pub(crate) const SELMAO_LEhU: u8 = 59;
    pub(crate) const SELMAO_LI: u8 = 60;
    pub(crate) const SELMAO_LIhU: u8 = 61;
    pub(crate) const SELMAO_LOhO: u8 = 62;
    pub(crate) const SELMAO_LOhU: u8 = 63;
    pub(crate) const SELMAO_LU: u8 = 64;
    pub(crate) const SELMAO_LUhU: u8 = 65;
    pub(crate) const SELMAO_MAI: u8 = 66;
    pub(crate) const SELMAO_MAhO: u8 = 67;
    pub(crate) const SELMAO_ME: u8 = 68;
    pub(crate) const SELMAO_MEhU: u8 = 69;
    pub(crate) const SELMAO_MOI: u8 = 70;
    pub(crate) const SELMAO_MOhE: u8 = 71;
    pub(crate) const SELMAO_MOhI: u8 = 72;
    pub(crate) const SELMAO_NA: u8 = 73;
    pub(crate) const SELMAO_NAI: u8 = 74;
    pub(crate) const SELMAO_NAhE: u8 = 75;
    pub(crate) const SELMAO_NAhU: u8 = 76;
    pub(crate) const SELMAO_NIhE: u8 = 77;
    pub(crate) const SELMAO_NIhO: u8 = 78;
    pub(crate) const SELMAO_NOI: u8 = 79;
    pub(crate) const SELMAO_NU: u8 = 80;
    pub(crate) const SELMAO_NUhA: u8 = 81;
    pub(crate) const SELMAO_NUhI: u8 = 82;
    pub(crate) const SELMAO_NUhU: u8 = 83;
    pub(crate) const SELMAO_PA: u8 = 84;
    pub(crate) const SELMAO_PEhE: u8 = 85;
    pub(crate) const SELMAO_PEhO: u8 = 86;
    pub(crate) const SELMAO_PU: u8 = 87;
    pub(crate) const SELMAO_RAhO: u8 = 88;
    pub(crate) const SELMAO_ROI: u8 = 89;
    pub(crate) const SELMAO_SA: u8 = 90;
    pub(crate) const SELMAO_SE: u8 = 91;
    pub(crate) const SELMAO_SEI: u8 = 92;
    pub(crate) const SELMAO_SEhU: u8 = 93;
    pub(crate) const SELMAO_SI: u8 = 94;
    pub(crate) const SELMAO_SOI: u8 = 95;
    pub(crate) const SELMAO_SU: u8 = 96;
    pub(crate) const SELMAO_TAhE: u8 = 97;
    pub(crate) const SELMAO_TEI: u8 = 98;
    pub(crate) const SELMAO_TEhU: u8 = 99;
    pub(crate) const SELMAO_TO: u8 = 100;
    pub(crate) const SELMAO_TOI: u8 = 101;
    pub(crate) const SELMAO_TUhE: u8 = 102;
    pub(crate) const SELMAO_TUhU: u8 = 103;
    pub(crate) const SELMAO_UI: u8 = 104;
    pub(crate) const SELMAO_VA: u8 = 105;
    pub(crate) const SELMAO_VAU: u8 = 106;
    pub(crate) const SELMAO_VEI: u8 = 107;
    pub(crate) const SELMAO_VEhA: u8 = 108;
    pub(crate) const SELMAO_VEhO: u8 = 109;
    pub(crate) const SELMAO_VIhA: u8 = 110;
    pub(crate) const SELMAO_VUhO: u8 = 111;
    pub(crate) const SELMAO_VUhU: u8 = 112;
    pub(crate) const SELMAO_XI: u8 = 113;
    pub(crate) const SELMAO_ZAhO: u8 = 114;
    pub(crate) const SELMAO_ZEI: u8 = 115;
    pub(crate) const SELMAO_ZEhA: u8 = 116;
    pub(crate) const SELMAO_ZI: u8 = 117;
    pub(crate) const SELMAO_ZIhE: u8 = 118;
    pub(crate) const SELMAO_ZO: u8 = 119;
    pub(crate) const SELMAO_ZOI: u8 = 120;
    pub(crate) const SELMAO_ZOhU: u8 = 121;
}

#[rustfmt::skip]
pub(crate) const TRIE_ROOT: [u16; 256] = [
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

#[rustfmt::skip]
pub(crate) const TRIE_SYM: [u8; 256] = [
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

#[rustfmt::skip]
pub(crate) const TRIE_NODES: [TrieNode; 701] = [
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

/// 128-bit FIRST-SET ビットマスクに `sid` が含まれるか判定する。
#[inline(always)]
pub(crate) const fn mask128_has(lo: u64, hi: u64, sid: u8) -> bool {
    if sid < 64 {
        ((lo >> sid) & 1) != 0
    } else {
        ((hi >> (sid - 64)) & 1) != 0
    }
}

/// 下降二重母音 (`ai`, `au`, `ei`, `oi`) 判定。
#[inline(always)]
pub(crate) const fn is_fd_pair(c0: u8, c1: u8) -> bool {
    let a = c0 | 32;
    let b = c1 | 32;
    (b == b'i' && (a == b'a' || a == b'e' || a == b'o')) || (a == b'a' && b == b'u')
}

/// 全二重母音判定。
#[inline(always)]
pub(crate) const fn is_d_pair(c0: u8, c1: u8) -> bool {
    let a = c0 | 32;
    let b = c1 | 32;
    let b_is_v = (CHAR_FLAGS[b as usize] & F_VOWEL) != 0;
    ((a == b'i' || a == b'u') && b_is_v)
        || (b == b'i' && (a == b'a' || a == b'e' || a == b'o'))
        || (a == b'a' && b == b'u')
}

/// 歯擦音 (`c`, `s`, `j`, `z`) 判定。
#[inline(always)]
pub(crate) const fn is_sibilant_byte(b: u8) -> bool {
    let c = b | 32;
    c == b'c' || c == b's' || c == b'j' || c == b'z'
}

/// 母音・y 連続列に対する非再帰・O(1) 空間の厳密 DP（長さ 3 以上のレアケース用）。
/// 戻り値: `(vowel_ok, y_ok, fd_ok, d_ok, nuc_len, glide_ok)`
#[inline(never)]
pub(crate) fn eval_vy_run(
    s: &[u8],
    pos: usize,
    audit: &mut crate::vy_cache::VyRunCache,
) -> (bool, bool, bool, bool, i32, bool) {
    let len = s.len();
    let mut end = pos;
    while end < len && (CHAR_FLAGS[s[end] as usize] & F_VY) != 0 {
        audit.count(1);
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
        audit.count(1);
        q -= 1;
        let b0 = s[q];
        let c0 = b0 | 32;
        let has_next = q + 1 < end;
        let b1 = if has_next { s[q + 1] } else { 0 };
        cur_y = c0 == b'y' && (y1 || !n1);
        cur_v = c0 != b'y' && !n1;
        cur_fd = has_next && is_fd_pair(b0, b1) && !n2 && !g2;
        cur_d = cur_fd || (has_next && is_d_pair(b0, b1) && !n2 && !g2);
        cur_nuc_len = if cur_v {
            1
        } else if cur_d {
            2
        } else if cur_y && !n1 {
            1
        } else {
            0
        };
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

/// `FUhE` / `CAI` / `UI` / `DAhO` / `FUhO` が位置 `pos` から開始しうるかの厳密な必要条件（偽陰性ゼロ）。
#[inline(always)]
pub(crate) fn could_start_indicator(s: &[u8], pos: i32) -> bool {
    let p = pos as usize;
    let len = s.len();
    if p >= len {
        return false;
    }
    let b0 = s[p];
    let f0 = CHAR_FLAGS[b0 as usize];
    if (f0 & F_VOWEL) != 0 {
        return true;
    }
    if (f0 & F_CONS) == 0 || p + 1 >= len {
        return false;
    }
    let b1 = s[p + 1];
    if (CHAR_FLAGS[b1 as usize] & F_VOWEL) == 0 {
        return false;
    }
    let c0 = b0 | 32;
    let c1 = b1 | 32;
    if c0 == b'x' && c1 == b'u' {
        return true;
    }
    if p + 2 >= len {
        return false;
    }
    let b2 = s[p + 2];
    if b2 == b',' || (CHAR_FLAGS[b2 as usize] & F_H) != 0 {
        return true;
    }
    let c2 = b2 | 32;
    if c2 == b'i' {
        return (c1 == b'e' && c0 == b'p')
            || (c1 == b'a' && (c0 == b'c' || c0 == b's' || c0 == b'd'));
    }
    if c2 == b'u' {
        return c1 == b'a' && (c0 == b'k' || c0 == b'p');
    }
    false
}

/// `BRIVLA` (`gismu` / `lujvo` / `fuhivla`) は必ず次の空白/EOF までに母音を 2 個以上含む。
#[inline(always)]
pub(crate) fn has_2_vowels_in_word(s: &[u8], pos: i32) -> bool {
    let mut p = pos as usize;
    let len = s.len();
    let mut v = 0u32;
    while p < len {
        let f = CHAR_FLAGS[s[p] as usize];
        if (f & F_SPACE) != 0 {
            break;
        }
        if (f & F_VOWEL) != 0 {
            v += 1;
            if v >= 2 {
                return true;
            }
        }
        p += 1;
    }
    false
}
