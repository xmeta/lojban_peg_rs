use std::hint::black_box;
use std::io::{self, Read};
use std::time::Instant;
fn measure(init: impl FnOnce() -> Box<dyn FnMut(&str) -> &'static str>) {
    let mut args = std::env::args().skip(1);
    let warmups: usize = args.next().unwrap().parse().unwrap();
    let samples: usize = args.next().unwrap().parse().unwrap();
    assert!(samples > 0 && args.next().is_none());
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let start = Instant::now();
    let mut parse = init();
    let init_ns = start.elapsed().as_nanos();
    let expected = black_box(parse(black_box(&input)));
    for _ in 0..warmups {
        assert_eq!(black_box(parse(black_box(&input))), expected);
    }
    let mut times = Vec::with_capacity(samples);
    for _ in 0..samples {
        let start = Instant::now();
        let status = black_box(parse(black_box(&input)));
        let elapsed = start.elapsed().as_nanos();
        assert_eq!(status, expected);
        times.push(elapsed);
    }
    println!("{{\"status\":\"{expected}\",\"init_ns\":{init_ns},\"samples_ns\":{times:?}}}");
}
