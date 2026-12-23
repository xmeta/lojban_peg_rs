//! 評価に手間がかかった結果だけを残す、小さなメモ表（#131）。
//!
//! 本体のメモ表は新しい結果で上書きするので、長い並びを走査すると、入れ子の外側の規則の結果まで
//! 追い出される。外側を評価し直すと、段ごとに同じ走査が繰り返され、作業量が段数に対して指数的に
//! 増える。そのような結果は数が少ないので、別の表に残して防ぐ。上書きされても判定は変わらない。

use super::Slot;

/// 組の数と、1 つの組に入る結果の数。段の間隔がそろった入れ子で、同じ組に重なっても残せるようにする。
const SETS: usize = 64;
const WAYS: usize = 4;
/// この作業量以上をかけた結果だけを残す。普通の文では、ほとんどの規則がこれより少ない。
pub(crate) const MIN_COST: u64 = 64;

pub(crate) struct CostlyMemo {
    /// `Slot::cost` に、評価にかかった作業量を入れる。
    sets: [[Slot; WAYS]; SETS],
    /// 今回の解析で残した結果の、最も後ろの位置。これより後ろは表を引かない。
    max_pos: i32,
}

impl CostlyMemo {
    pub(crate) const EMPTY: Self = Self {
        sets: [[Slot::ZERO; WAYS]; SETS],
        max_pos: -1,
    };

    #[cfg(test)]
    pub(crate) fn slots(&self) -> impl Iterator<Item = &Slot> {
        self.sets.iter().flatten()
    }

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
        let set = self.sets.get(Self::index(key))?;
        set.iter().find(|slot| slot.key == key).map(|slot| slot.val)
    }

    /// 組が埋まっていたら、手間の最も少ない結果と比べて多いほうを残し、少ないほうの手間を差し引く。
    /// 使い終わった結果は居座らず、ある結果が追い出されるのは、その評価と同じだけの作業を他の評価に
    /// 使った後になる。
    #[inline(never)]
    pub(crate) fn set(&mut self, key: u64, val: i32, cost: u64) {
        let cost = u32::try_from(cost).unwrap_or(u32::MAX);
        let Some(set) = self.sets.get_mut(Self::index(key)) else {
            return;
        };
        // 同じ結果の枠か、前の解析の枠（空きとみなす）を先に使う。
        // キーの下位 32 ビットのうち、規則 ID の 10 ビットより上が世代。
        let rank = |slot: &Slot| {
            if slot.key == key {
                (0, 0)
            } else if (slot.key ^ key) as u32 >> 10 != 0 {
                (1, 0)
            } else {
                (2, slot.cost)
            }
        };
        let Some(slot) = set.iter_mut().min_by_key(|slot| rank(slot)) else {
            return;
        };
        if rank(slot).0 == 2 && cost < slot.cost {
            slot.cost -= cost;
            return;
        }
        *slot = Slot { key, val, cost };
        self.max_pos = self.max_pos.max((key >> 32) as i32);
    }

    /// 位置と規則をよく混ぜて、組の番号にする。世代は混ぜない（作業量を解析ごとに変えないため）。
    fn index(key: u64) -> usize {
        let mut h = (key >> 32) as u32 ^ (key as u32 & 1023) << 22;
        h = (h ^ h >> 16).wrapping_mul(0x85EB_CA6B);
        h = (h ^ h >> 13).wrapping_mul(0xC2B2_AE35);
        (h >> 24) as usize & (SETS - 1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const GEN: u32 = 5 << 10;

    fn key(pos: i32, gen_base: u32) -> u64 {
        crate::LojbanParser::compose_key(pos, gen_base, 131)
    }

    /// 同じ組に重なる `WAYS + 1` 個の位置。
    fn colliding() -> Vec<i32> {
        let set = CostlyMemo::index(key(0, GEN));
        (0..)
            .filter(|&pos| CostlyMemo::index(key(pos, GEN)) == set)
            .take(WAYS + 1)
            .collect()
    }

    fn filled(pos: &[i32]) -> CostlyMemo {
        let mut memo = CostlyMemo::EMPTY;
        for &p in &pos[..WAYS] {
            memo.set(key(p, GEN), p + 1, 1000 + p as u64);
        }
        memo
    }

    #[test]
    fn keeps_four_colliding_results() {
        assert_eq!(WAYS, 4); // 減らすと、段の間隔がそろった入れ子で追い出し合いやすくなる
        let pos = colliding();
        let memo = filled(&pos);
        for &p in &pos[..WAYS] {
            assert_eq!(memo.get(p, key(p, GEN)), Some(p + 1));
        }
    }

    /// 手間の少ない結果は、相手の手間の分だけ重なるまで、手間の多い結果を追い出さない。
    #[test]
    fn cheaper_results_evict_only_after_spending_the_cost() {
        let pos = colliding();
        let mut memo = filled(&pos);
        // 最初に入れた位置 0 の結果が、手間 1000 で最も少ない。
        let new = key(pos[WAYS], GEN);
        for spent in [400, 800] {
            memo.set(new, 7, 400);
            assert_eq!(memo.get(pos[WAYS], new), None, "{spent}");
            assert_eq!(memo.get(0, key(0, GEN)), Some(1), "{spent}");
        }
        memo.set(new, 7, 400);
        assert_eq!(memo.get(pos[WAYS], new), Some(7));
        assert_eq!(memo.get(0, key(0, GEN)), None);
        for &p in &pos[1..WAYS] {
            assert_eq!(memo.get(p, key(p, GEN)), Some(p + 1));
        }
    }

    /// 前の解析の結果は使わず、手間にかかわらず場所を譲る。
    #[test]
    fn previous_parse_is_ignored_and_replaced() {
        let pos = colliding();
        let mut memo = filled(&pos);
        let next = GEN + (1 << 10);
        memo.begin();
        assert_eq!(memo.get(0, key(0, next)), None);
        for &p in &pos[..WAYS] {
            memo.set(key(p, next), p + 2, 1);
        }
        for &p in &pos[..WAYS] {
            assert_eq!(memo.get(p, key(p, next)), Some(p + 2));
        }
    }
}
