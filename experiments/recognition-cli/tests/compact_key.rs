#![cfg(any(
    feature = "memo-key-clear",
    feature = "memo-key-bitmap",
    feature = "memo-key-epoch"
))]
#[cfg(not(feature = "memo-key-epoch"))]
#[path = "../src/compact_key.rs"]
mod compact_key;
#[cfg(feature = "memo-key-epoch")]
#[path = "../src/epoch_key.rs"]
mod compact_key;
use compact_key::Cache;

fn key(p: u32, r: u32, g: u32) -> u64 {
    ((p as u64) << 32) | (((g << 10) | r) as u64)
}
fn idx(k: u64) -> usize {
    let p = (k >> 32) as u32;
    let r = k as u32 & 1023;
    ((p.wrapping_mul(2654435761) ^ r.wrapping_mul(40503)) & 1023) as usize
}

#[test]
fn all_position_classes_and_rule_boundaries() {
    let mut c = Cache::new();
    let mut seen = std::collections::HashSet::new();
    for r in 0..1024 {
        for p in [0, 1, 1023, 1024, 1025, 0x7fff_ffff, 0x8000_0000, u32::MAX] {
            let k = key(p, r, 1);
            // Reconstruction from tag and index: inverse of odd multiplier
            // modulo 1024 is 849 (computed independently below).
            let inv = (1u32..1024)
                .find(|v| 2654435761u32.wrapping_mul(*v) & 1023 == 1)
                .unwrap();
            let recovered = ((p >> 10) << 10)
                | (((idx(k) as u32 ^ (r.wrapping_mul(40503) & 1023)).wrapping_mul(inv)) & 1023);
            assert_eq!(recovered, p);
            assert!(seen.insert((idx(k), p >> 10, r)));
            c.set(idx(k), k, -1, 1 << 10);
            assert_eq!(c.get(idx(k), k, 1 << 10), Some(-1));
            let other = key(p ^ 1024, r, 1);
            assert_eq!(idx(other), idx(k));
            assert_eq!(c.get(idx(other), other, 1 << 10), None);
        }
    }
}

#[test]
fn compare_full_key_model_across_generation_and_stale_writes() {
    let mut c = Cache::new();
    let mut full = [(0u64, 0i32); 1024];
    let mut g = 1u32;
    let mut rng = 0xa321_84ff_33d1_61a2u64;
    for i in 0..200_000 {
        if i % 997 == 0 {
            let wrapped = g == 0x3fffff;
            g = if wrapped {
                1
            } else if i % 2991 == 0 {
                0x3fffff
            } else {
                g + 1
            };
            c.clear();
            // Canonical full-key table clears only on absolute wrap.
            if wrapped {
                full.fill((0, 0));
            }
        }
        rng ^= rng << 13;
        rng ^= rng >> 7;
        rng ^= rng << 17;
        let p = (rng >> 32) as u32;
        let r = (rng as u32) & 1023;
        let k = key(p, r, g);
        let j = idx(k);
        let val = if i % 3 == 0 {
            -1
        } else {
            (rng as i32) & i32::MAX
        };
        let prior = key(p, r, if g == 1 { 0x3fffff } else { g - 1 });
        let expected = if full[j].0 == k {
            Some(full[j].1)
        } else {
            None
        };
        assert_eq!(c.get(j, k, g << 10), expected);
        c.set(j, k, val, g << 10);
        full[j] = (k, val);
        assert_eq!(c.get(j, k, g << 10), Some(val));
        if i % 5 == 0 {
            c.set(j, prior, val, g << 10);
            full[j] = (prior, val);
            assert_eq!(c.get(j, k, g << 10), None);
        }
    }
    c.clear();
    assert_eq!(c.get(0, key(0, 0, g), g << 10), None);
}

#[test]
fn epoch_rollover_and_large_position_migration() {
    let mut c = Cache::new();
    let a = key(42, 11, 1);
    let b = key(0xffff_ffff, 17, 1);
    assert_ne!(idx(a), idx(b));
    c.set(idx(a), a, 72, 1 << 10);
    c.set(idx(b), b, -1, 1 << 10);
    assert_eq!(c.get(idx(a), a, 1 << 10), Some(72));
    assert_eq!(c.get(idx(b), b, 1 << 10), Some(-1));
    c.clear();
    for g in 2..=8200 {
        let k = key(42, 11, g);
        assert_eq!(c.get(idx(k), k, g << 10), None);
        c.set(idx(k), k, 72, g << 10);
        assert_eq!(c.get(idx(k), k, g << 10), Some(72));
        c.clear();
    }
}

#[cfg(feature = "memo-key-epoch")]
#[test]
fn untouched_slots_do_not_resurrect_and_boundary_is_exact() {
    let mut c = Cache::new();
    let a = key((1 << 20) - 1, 1023, 1);
    let b = key(1 << 20, 0, 1);
    assert_ne!(idx(a), idx(b));
    c.set(idx(a), a, 11, 1 << 10);
    assert_eq!(c.get(idx(a), a, 1 << 10), Some(11));
    // First epoch value recurs after 4095 advances, and twice.
    for g in 2..=8192 {
        c.clear();
        let fresh = key((1 << 20) - 1, 1023, g);
        assert_eq!(c.get(idx(fresh), fresh, g << 10), None);
    }
    let a = key((1 << 20) - 1, 1023, 8192);
    let b = key(1 << 20, 0, 8192);
    c.set(idx(a), a, 11, 8192 << 10);
    c.set(idx(b), b, -1, 8192 << 10);
    assert_eq!(c.get(idx(a), a, 8192 << 10), Some(11));
    assert_eq!(c.get(idx(b), b, 8192 << 10), Some(-1));
    c.clear();
    let a = key((1 << 20) - 1, 1023, 8193);
    let b = key(1 << 20, 0, 8193);
    assert_eq!(c.get(idx(a), a, 8193 << 10), None);
    assert_eq!(c.get(idx(b), b, 8193 << 10), None);
}
