//! WebAssembly (`wasm32-unknown-unknown`) 単一インスタンス同期 ABI。
//!
//! ホストは並行呼び出しおよび解析中の入力バッファ書き換えを行わない前提です。
//! すべての長さ・位置の単位はバイト、`ast_len` の単位は `u32` 要素数です。

use crate::{LojbanParser, ParseLimit, StartRule};
use core::ptr::{addr_of, addr_of_mut};

const INPUT_CAP: usize = 256 * 1024;
static mut INPUT_BUF: [u8; INPUT_CAP] = [0u8; INPUT_CAP];
static mut PARSER: LojbanParser = LojbanParser::new();
// 0 = エラーなし; 1 = 入力長不正; 2 = 再帰上限; 3 = 不明な開始規則
static mut ABI_ERROR: i32 = 0;

#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! {
    core::arch::wasm32::unreachable()
}

#[no_mangle]
pub extern "C" fn input_ptr() -> *mut u8 {
    addr_of_mut!(INPUT_BUF).cast::<u8>()
}

#[no_mangle]
pub extern "C" fn input_cap() -> i32 {
    INPUT_CAP as i32
}

#[no_mangle]
pub extern "C" fn memo_bytes() -> i32 {
    unsafe { (*addr_of!(PARSER)).memo_bytes() as i32 }
}

#[no_mangle]
pub extern "C" fn max_pos() -> i32 {
    unsafe { (*addr_of!(PARSER)).max_pos() }
}

#[no_mangle]
pub extern "C" fn ast_ptr() -> *const u32 {
    unsafe { addr_of!((*addr_of!(PARSER)).ast_buf).cast::<u32>() }
}

#[no_mangle]
pub extern "C" fn ast_len() -> i32 {
    unsafe { (*addr_of!(PARSER)).ast_slice().len() as i32 }
}

#[no_mangle]
pub extern "C" fn ast_truncated() -> i32 {
    unsafe { i32::from((*addr_of!(PARSER)).ast_truncated()) }
}

#[no_mangle]
pub extern "C" fn parse_error() -> i32 {
    unsafe { *addr_of!(ABI_ERROR) }
}

fn run(len: i32, start_id: i32, ast: bool) -> i32 {
    unsafe {
        let parser = &mut *addr_of_mut!(PARSER);
        *addr_of_mut!(ABI_ERROR) = 0;
        // 不正な ABI 呼び出しであっても前回解析の観測可能状態を必ず消去する
        parser.ast_len = 0;
        parser.ast_truncated = false;
        parser.max_pos = 0;
        parser.limit_error = None;
        if len < 0 || len as usize > INPUT_CAP {
            *addr_of_mut!(ABI_ERROR) = 1;
            return -1;
        }
        let Some(rule) = StartRule::from_id(start_id) else {
            *addr_of_mut!(ABI_ERROR) = 3;
            return -1;
        };
        let input = core::slice::from_raw_parts(addr_of!(INPUT_BUF).cast::<u8>(), len as usize);
        let result = if ast {
            parser.parse_bytes_ast(input, rule)
        } else {
            parser.parse_bytes(input, rule)
        };
        *addr_of_mut!(ABI_ERROR) = match parser.limit_error() {
            None => 0,
            Some(ParseLimit::InputTooLong) => 1,
            Some(ParseLimit::RecursionLimit) => 2,
        };
        result
    }
}

#[no_mangle]
pub extern "C" fn parse(len: i32, start_id: i32) -> i32 {
    run(len, start_id, false)
}

#[no_mangle]
pub extern "C" fn parse_ast(len: i32, start_id: i32) -> i32 {
    run(len, start_id, true)
}

 // Diagnostic exports exist only in audit-work builds, not the production ABI.
#[cfg(feature = "audit-work")]
#[no_mangle]
pub extern "C" fn audit_vy_work() -> u64 {
    unsafe { (*addr_of!(PARSER)).vy_cache.work }
}

#[cfg(feature = "audit-work")]
#[no_mangle]
pub extern "C" fn audit_vy_builds() -> u64 {
    unsafe { (*addr_of!(PARSER)).vy_cache.builds }
}

#[cfg(feature = "audit-work")]
#[no_mangle]
pub extern "C" fn audit_vy_promoted() -> i32 {
    unsafe { i32::from((*addr_of!(PARSER)).vy_cache.promoted()) }
}
