//! Development-only Linux x86_64 stack-region experiment.
//! Parser object is allocated outside the measured stack. Guarded alternate
//! stack, no unwinding across assembly, paint gives a write-extent lower bound.
use lojban_peg_rs::{LojbanParser, ParseLimit, StartRule};
use std::arch::global_asm;
use std::ffi::{c_int, c_long, c_void};
use std::hint::black_box;
use std::io::{self, Read};
use std::ptr;

#[cfg(not(all(target_os = "linux", target_arch = "x86_64")))]
compile_error!("native stack probe requires Linux x86_64 SysV ABI");

global_asm!(
    ".global memo_stack_call",
    ".type memo_stack_call,@function",
    "memo_stack_call:",
    "push r12",
    "mov r12, rsp",
    "mov rsp, rdi",
    "and rsp, -16",
    "mov rdi, rsi",
    "call rdx",
    "mov rsp, r12",
    "pop r12",
    "ret",
    ".size memo_stack_call, .-memo_stack_call",
    ".global memo_stack_calibrate",
    ".type memo_stack_calibrate,@function",
    "memo_stack_calibrate:",
    "sub rsp, 8192",
    "mov byte ptr [rsp], 66",
    "add rsp, 8192",
    "mov eax, 7",
    "ret",
    ".size memo_stack_calibrate, .-memo_stack_calibrate",
);

unsafe extern "C" {
    fn mmap(
        addr: *mut c_void,
        len: usize,
        prot: c_int,
        flags: c_int,
        fd: c_int,
        offset: c_long,
    ) -> *mut c_void;
    fn mprotect(addr: *mut c_void, len: usize, prot: c_int) -> c_int;
    fn munmap(addr: *mut c_void, len: usize) -> c_int;
    fn sysconf(name: c_int) -> c_long;
    fn memo_stack_calibrate(ctx: *mut c_void) -> i32;
    fn memo_stack_call(
        top: *mut u8,
        ctx: *mut c_void,
        callback: unsafe extern "C" fn(*mut c_void) -> i32,
    ) -> i32;
}

struct Context<'a> {
    parser: &'a mut LojbanParser,
    input: &'a [u8],
    rule: StartRule,
    ast: bool,
}

extern "C" fn parse(ctx: *mut c_void) -> i32 {
    // SAFETY: caller holds the sole valid mutable reference, synchronous call.
    // extern C forbids unwinding across the stack-switch trampoline.
    let ctx = unsafe { &mut *ctx.cast::<Context>() };
    if ctx.ast {
        ctx.parser.parse_bytes_ast(black_box(ctx.input), ctx.rule)
    } else {
        ctx.parser.parse_bytes(black_box(ctx.input), ctx.rule)
    }
}

fn main() -> io::Result<()> {
    let mut args = std::env::args().skip(1);
    let mode = args.next().expect("mode");
    assert!(mode == "parse" || mode == "ast" || mode == "calibrate");
    let rule = StartRule::from_id(args.next().unwrap().parse().unwrap()).unwrap();
    let pages: usize = args.next().unwrap().parse().unwrap();
    let paint: u8 = args.next().unwrap().parse().unwrap();
    let page = unsafe { sysconf(30) }; // Linux _SC_PAGESIZE
    if page <= 0 || pages == 0 {
        return Err(io::Error::other("invalid page geometry"));
    }
    let page = page as usize;
    let reserve = 16 * 1024 * 1024usize;
    let active = pages
        .checked_mul(page)
        .ok_or_else(|| io::Error::other("overflow"))?;
    if active == 0 || active > reserve / 2 || reserve % page != 0 {
        return Err(io::Error::other("invalid active stack size"));
    }
    let mut input = Vec::new();
    io::stdin().read_to_end(&mut input)?;
    let mut parser = Box::new(LojbanParser::new());
    // SAFETY: private anonymous reservation, entirely inaccessible initially.
    let base = unsafe { mmap(ptr::null_mut(), reserve, 0, 2 | 32, -1, 0) };
    if base as isize == -1 {
        return Err(io::Error::last_os_error());
    }
    let base = base.cast::<u8>();
    // SAFETY: active range is within mapped reservation, top is one-past.
    let top = unsafe { base.add(reserve) };
    let low = unsafe { top.sub(active) };
    if unsafe { mprotect(low.cast(), active, 1 | 2) } != 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: active range is writable and no stack is currently using it.
    unsafe { ptr::write_bytes(low, paint, active) };
    let mut ctx = Context {
        parser: &mut parser,
        input: &input,
        rule,
        ast: mode == "ast",
    };
    // SAFETY: SysV x86_64 stack switch restores the original stack and r12,
    // active pages remain mapped, context lives on the original stack,
    // callback cannot unwind through the trampoline. Guarded probe process
    // may terminate on stack exhaustion; never called in production.
    let end = unsafe {
        memo_stack_call(
            top,
            (&mut ctx as *mut Context).cast(),
            if mode == "calibrate" {
                memo_stack_calibrate
            } else {
                parse
            },
        )
    };
    let touched = unsafe { std::slice::from_raw_parts(low, active) }
        .iter()
        .position(|&x| x != paint)
        .map_or(0, |i| active - i);
    if unsafe { munmap(base.cast(), reserve) } != 0 {
        return Err(io::Error::last_os_error());
    }
    let error = match parser.limit_error() {
        None => 0,
        Some(ParseLimit::InputTooLong) => 1,
        Some(ParseLimit::RecursionLimit) => 2,
    };
    println!(
        r#"{{"end":{end},"error":{error},"max_pos":{},"truncated":{},"ast":{:?},"page_bytes":{page},"active_bytes":{active},"write_extent_lower_bound_bytes":{touched},"paint":{paint}}}"#,
        parser.max_pos(),
        parser.ast_truncated(),
        parser.ast_slice()
    );
    Ok(())
}
