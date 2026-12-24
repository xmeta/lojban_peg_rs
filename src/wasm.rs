//! WebAssembly (`wasm32-unknown-unknown`) 単一インスタンス同期 ABI。
//!
//! ホストは並行呼び出しおよび解析中の入力バッファ書き換えを行わない前提です。
//! すべての長さ・位置の単位はバイト、`ast_len` の単位は `u32` 要素数です。

use crate::{ast_rule_name, Cause, LojbanParser, Mode, ParseLimit, StartRule, AST_RULE_COUNT};
use core::ptr::{addr_of, addr_of_mut};

const INPUT_CAP: usize = 256 * 1024;
static mut INPUT_BUF: [u8; INPUT_CAP] = [0u8; INPUT_CAP];
static mut PARSER: LojbanParser = LojbanParser::new();
// 0 = エラーなし; 1 = 入力長不正; 2 = 再帰上限; 3 = 不明な開始規則; 4 = 作業予算切れ
static mut ABI_ERROR: i32 = 0;
static mut DIAGNOSIS: [i32; 3] = [0; 3];

/// 直前の解析の上限を `parse_error()` の番号にする。
fn error_id() -> i32 {
    match unsafe { (*addr_of!(PARSER)).limit_error() } {
        None => 0,
        Some(ParseLimit::InputTooLong) => 1,
        Some(ParseLimit::RecursionLimit) => 2,
        Some(ParseLimit::WorkBudget) => 4,
    }
}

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

/// AST 規則 ID の個数（有効な ID は `0..ast_rule_count()`）。
#[no_mangle]
pub extern "C" fn ast_rule_count() -> i32 {
    AST_RULE_COUNT as i32
}

/// AST 規則名（ASCII）の先頭アドレス。範囲外の ID では 0。
#[no_mangle]
pub extern "C" fn ast_rule_name_ptr(rule_id: i32) -> *const u8 {
    match ast_rule_name(rule_id as u32) {
        Some(name) if rule_id >= 0 => name.as_ptr(),
        _ => core::ptr::null(),
    }
}

/// AST 規則名のバイト長。範囲外の ID では -1。
#[no_mangle]
pub extern "C" fn ast_rule_name_len(rule_id: i32) -> i32 {
    match ast_rule_name(rule_id as u32) {
        Some(name) if rule_id >= 0 => name.len() as i32,
        _ => -1,
    }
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
        parser.work_used = 0;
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
        *addr_of_mut!(ABI_ERROR) = error_id();
        result
    }
}

/// 文法のモードを設定する（0 = peg（既定）、1 = camxes）。次の解析から有効で、解析をまたいで保持される。
/// 設定できれば 1、不明な値なら何も変えずに 0 を返す。
#[no_mangle]
pub extern "C" fn set_mode(mode: i32) -> i32 {
    match Mode::from_id(mode) {
        Some(mode) => {
            unsafe { (*addr_of_mut!(PARSER)).set_mode(mode) };
            1
        }
        None => 0,
    }
}

/// 作業予算を設定する。0 は無制限（既定）。次の解析から有効で、解析をまたいで保持される。
#[no_mangle]
pub extern "C" fn set_work_budget(budget: u64) {
    unsafe {
        (*addr_of_mut!(PARSER)).set_work_budget((budget != 0).then_some(budget));
    }
}

/// 直前の解析で消費した作業単位の数（予算切れのときは予算 + 1）。
#[no_mangle]
pub extern "C" fn work_used() -> u64 {
    unsafe { (*addr_of!(PARSER)).work_used() }
}

/// `lojban_text` を診断する（docs/DIAGNOSTICS.md）。戻り値は 0 = 受理、1 = 語でない、
/// 2 = 引用が完成しない、3 = 続きとして読めない、-1 = `parse_error()` のとおり調べられない。
#[no_mangle]
pub extern "C" fn diagnose(len: i32) -> i32 {
    unsafe {
        *addr_of_mut!(DIAGNOSIS) = [0; 3];
        if len < 0 || len as usize > INPUT_CAP {
            *addr_of_mut!(ABI_ERROR) = 1;
            return -1;
        }
        let input = core::slice::from_raw_parts(addr_of!(INPUT_BUF).cast::<u8>(), len as usize);
        let result = (*addr_of_mut!(PARSER)).diagnose(input);
        *addr_of_mut!(ABI_ERROR) = error_id();
        let found = match result {
            Err(_) => return -1,
            Ok(None) => return 0,
            Ok(Some(found)) => found,
        };
        *addr_of_mut!(DIAGNOSIS) = [found.start as i32, found.end as i32, found.read_to as i32];
        match found.cause {
            Cause::NotAWord => 1,
            Cause::OpenQuote => 2,
            Cause::Unexpected => 3,
        }
    }
}

/// 直前の `diagnose` の位置 3 つ（`start`・`end`・`read_to`、`i32`）の場所。
#[no_mangle]
pub extern "C" fn diagnosis_ptr() -> *const i32 {
    addr_of!(DIAGNOSIS).cast::<i32>()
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
