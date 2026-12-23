//! 評価に手間がかかった結果だけを残す、小さなメモ表（#131）。
//!
//! 本体のメモ表は新しい結果で上書きするので、長い並びを走査すると、入れ子の外側の規則の結果まで
//! 追い出される。外側を評価し直すと、段ごとに同じ走査が繰り返され、作業量が段数に対して指数的に
//! 増える。そのような結果は数が少ないので、別の表に残して防ぐ。上書きされても判定は変わらない。

use super::Slot;

const SLOTS: usize = 64;
/// この作業量以上をかけた結果だけを残す。普通の文では、ほとんどの規則がこれより少ない。
pub(crate) const MIN_COST: u64 = 64;

pub(crate) struct CostlyMemo {
    /// `Slot::cost` に、評価にかかった作業量を入れる。
    slots: [Slot; SLOTS],
    /// 今回の解析で残した結果の、最も後ろの位置。これより後ろは表を引かない。
    max_pos: i32,
}

impl CostlyMemo {
    pub(crate) const EMPTY: Self = Self {
        slots: [Slot::ZERO; SLOTS],
        max_pos: -1,
    };

    /// 新しい解析を始める。キーに世代が入っているので、枠は消さなくてよい。
    pub(crate) fn begin(&mut self) {
        self.max_pos = -1;
    }

    /// 世代番号が一周したときに、古いキーを消す。
    pub(crate) fn clear(&mut self) {
        *self = Self::EMPTY;
    }

    #[inline(always)]
    pub(crate) fn get(&self, pos: i32, key: u64) -> Option<i32> {
        if pos > self.max_pos {
            return None;
        }
        self.get_slow(key)
    }

    #[inline(never)]
    fn get_slow(&self, key: u64) -> Option<i32> {
        match self.slots.get(Self::index(key)) {
            Some(slot) if slot.key == key => Some(slot.val),
            _ => None,
        }
    }

    /// 枠が重なったら、手間が多いほうを残し、少ないほうの手間を差し引く。使い終わった結果は居座らず、
    /// ある結果が追い出されるのは、その評価と同じだけの作業を他の評価に使った後になる。
    #[inline(never)]
    pub(crate) fn set(&mut self, key: u64, val: i32, cost: u64) {
        let cost = u32::try_from(cost).unwrap_or(u32::MAX);
        let Some(slot) = self.slots.get_mut(Self::index(key)) else {
            return;
        };
        // 下位 32 ビットのうち、規則 ID の 10 ビットより上が世代。
        let same_parse = (slot.key ^ key) as u32 >> 10 == 0;
        if same_parse && slot.key != key && cost < slot.cost {
            slot.cost -= cost;
            return;
        }
        *slot = Slot { key, val, cost };
        self.max_pos = self.max_pos.max((key >> 32) as i32);
    }

    fn index(key: u64) -> usize {
        let pos = (key >> 32) as u32;
        let rule = key as u32 & 1023;
        let hash = pos
            .wrapping_mul(2654435761)
            .wrapping_add(rule.wrapping_mul(0x9E37_79B1));
        (hash >> 12) as usize & (SLOTS - 1)
    }
}
