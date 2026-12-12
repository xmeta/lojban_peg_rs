//! Development-only Linux/x86_64 retired-instruction measurement.
//! Count user-mode instructions in repeated parser calls plus identical loop/check
//! overhead; excludes process startup, I/O, AST serialization and kernel/hypervisor.
use lojban_peg_rs::{LojbanParser, ParseLimit, StartRule};
use std::ffi::{c_int, c_long, c_ulong};
use std::fs::File;
use std::hint::black_box;
use std::io::{self, Read};
use std::os::fd::{AsRawFd, FromRawFd};

#[cfg(not(all(target_os = "linux", target_arch = "x86_64")))]
compile_error!("native instruction runner requires Linux x86_64");

unsafe extern "C" {
    fn syscall(number: c_long, ...) -> c_long;
    fn ioctl(fd: c_int, request: c_ulong, ...) -> c_int;
}

struct Counter {
    file: File,
    enabled: u64,
    running: u64,
}

impl Counter {
    fn new() -> io::Result<Self> {
        // Linux perf_event_attr (128-byte ABI, native-endian x86_64).
        // type=PERF_TYPE_HARDWARE; config=PERF_COUNT_HW_INSTRUCTIONS;
        // read_format=TOTAL_TIME_ENABLED|TOTAL_TIME_RUNNING;
        // disabled, exclude_kernel, exclude_hv.
        let mut attr = [0u64; 16];
        attr[0] = 128 << 32;
        attr[1] = 1;
        attr[4] = 3;
        attr[5] = 1 | (1 << 5) | (1 << 6);
        // SAFETY: initialized, aligned attr storage; current thread only;
        // no group or CPU restriction; kernel copies the declared 128 bytes.
        let fd = unsafe { syscall(298, attr.as_ptr(), 0i32, -1i32, -1i32, 8u64) };
        if fd < 0 {
            return Err(io::Error::last_os_error());
        }
        // SAFETY: successful syscall returns a new owned descriptor.
        let file = unsafe { File::from_raw_fd(fd as c_int) };
        Ok(Self {
            file,
            enabled: 0,
            running: 0,
        })
    }

    fn control(&self, request: c_ulong) -> io::Result<()> {
        // SAFETY: valid owned perf descriptor and argument zero, no pointer args.
        if unsafe { ioctl(self.file.as_raw_fd(), request, 0u64) } < 0 {
            Err(io::Error::last_os_error())
        } else {
            Ok(())
        }
    }

    fn sample(&mut self, f: impl FnOnce()) -> io::Result<[u64; 3]> {
        self.control(0x2403)?; // PERF_EVENT_IOC_RESET
        self.control(0x2400)?; // PERF_EVENT_IOC_ENABLE
        f();
        self.control(0x2401)?; // PERF_EVENT_IOC_DISABLE
        let mut raw = [0u8; 24];
        self.file.read_exact(&mut raw)?;
        let values: Vec<u64> = raw
            .chunks_exact(8)
            .map(|b| u64::from_ne_bytes(b.try_into().unwrap()))
            .collect();
        let enabled = values[1]
            .checked_sub(self.enabled)
            .ok_or_else(|| io::Error::other("counter time went backwards"))?;
        let running = values[2]
            .checked_sub(self.running)
            .ok_or_else(|| io::Error::other("counter time went backwards"))?;
        self.enabled = values[1];
        self.running = values[2];
        if values[0] == 0 || enabled == 0 || running != enabled {
            return Err(io::Error::other("counter zero, inactive, or multiplexed"));
        }
        Ok([values[0], enabled, running])
    }
}

fn main() -> io::Result<()> {
    let mut args = std::env::args().skip(1);
    let mode = args.next().expect("mode");
    let mut counter = Counter::new()?;
    if mode == "calibrate" {
        let mut rows = Vec::new();
        for n in [10_000u64, 100_000] {
            rows.push(counter.sample(|| {
                let mut x = 0u64;
                for i in 0..n {
                    x = black_box(x.wrapping_add(black_box(i)));
                }
                black_box(x);
            })?);
        }
        if rows[1][0] <= rows[0][0] * 5 || rows[1][0] >= rows[0][0] * 20 {
            return Err(io::Error::other("counter calibration did not scale"));
        }
        println!("{{\"calibration\":{rows:?}}}");
        return Ok(());
    }
    assert!(mode == "parse" || mode == "ast");
    let batch: u32 = args.next().unwrap().parse().unwrap();
    let samples: usize = args.next().unwrap().parse().unwrap();
    let rule = StartRule::from_id(args.next().unwrap().parse().unwrap()).unwrap();
    assert!(batch > 0 && samples > 0);
    let mut input = Vec::new();
    io::stdin().read_to_end(&mut input)?;
    let mut parser = LojbanParser::new();
    let mut parse = || {
        let bytes = black_box(input.as_slice());
        if mode == "ast" {
            parser.parse_bytes_ast(bytes, rule)
        } else {
            parser.parse_bytes(bytes, rule)
        }
    };
    let expected = parse();
    let mut counts = Vec::new();
    for sample in 0..samples + 3 {
        let mut run = || {
            for _ in 0..batch {
                assert_eq!(black_box(parse()), expected);
            }
        };
        if sample < 3 {
            run();
        } else {
            counts.push(counter.sample(run)?);
        }
    }
    let error = match parser.limit_error() {
        None => 0,
        Some(ParseLimit::InputTooLong) => 1,
        Some(ParseLimit::RecursionLimit) => 2,
    };
    println!(
        r#"{{"counts":{counts:?},"end":{expected},"error":{error},"max_pos":{},"truncated":{},"ast":{:?},"memo_bytes":{},"parser_bytes":{}}}"#,
        parser.max_pos(),
        parser.ast_truncated(),
        parser.ast_slice(),
        parser.memo_bytes(),
        core::mem::size_of::<LojbanParser>()
    );
    Ok(())
}
