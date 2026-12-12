//! Native-only experimental recognition library; not a public product API.
#![forbid(unsafe_code)]
#![cfg_attr(
    not(test),
    deny(
        clippy::indexing_slicing,
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::unreachable,
        clippy::todo,
        clippy::unimplemented
    )
)]
include!(concat!(env!("OUT_DIR"), "/lib_body.rs"));

#[cfg(feature = "memo-trace")]
mod memo_trace {
    use std::cell::RefCell;

    const MAX_EVENTS: usize = 2_000_000;
    std::thread_local! {
        static EVENTS: RefCell<Vec<(u8, u16, u64, u64)>> = const { RefCell::new(Vec::new()) };
    }

    pub(crate) fn record(op: u8, idx: usize, key: u64, resident: u64) {
        EVENTS.with(|events| {
            let mut events = events.borrow_mut();
            // Fail closed on the diagnostic budget; never truncate a trace.
            assert!(
                events.len() < MAX_EVENTS,
                "memo trace event budget exceeded"
            );
            events.push((op, idx as u16, key, resident));
        });
    }

    pub fn take() -> Vec<(u8, u16, u64, u64)> {
        EVENTS.with(|events| std::mem::take(&mut *events.borrow_mut()))
    }
}

#[cfg(feature = "memo-trace")]
pub use memo_trace::take as take_memo_trace;

#[cfg(any(feature = "memo-key-clear", feature = "memo-key-bitmap"))]
mod compact_key;

#[cfg(feature = "memo-key-epoch")]
#[path = "epoch_key.rs"]
mod compact_key;
