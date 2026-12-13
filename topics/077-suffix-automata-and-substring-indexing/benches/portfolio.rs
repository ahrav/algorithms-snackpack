//! One treatment per process. Run via measurements/run.py.
use std::{env, hint::black_box, time::Instant};
use suffix_automata_and_substring_indexing::{Counts, Dense, Sparse, enumerate, scan};

fn input(shape: &str, n: usize, queries: usize) -> (Vec<u8>, Vec<Vec<u8>>) {
    if shape == "tiny" {
        return (
            b"abb".to_vec(),
            [b"b".as_slice(), b"ab", b"bb", b"ba"]
                .iter()
                .map(|p| p.to_vec())
                .collect(),
        );
    }
    let mut seed = 77u32;
    let text: Vec<u8> = (0..n)
        .map(|i| {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            let byte = seed.to_be_bytes()[0];
            match shape {
                "wide" => byte.min(254),
                "binary" => byte & 1,
                "chain" => u8::from(i != 0),
                "periodic" => u8::from(i % 2 == 0),
                _ => panic!("shape"),
            }
        })
        .collect();
    let patterns = (0..queries)
        .map(|i| {
            let m = if (i / 2) % 2 == 0 { 4 } else { 32 };
            let pos = (37 * i + 5) % (n - m + 1);
            let mut p = text[pos..pos + m].to_vec();
            if i % 2 == 1 {
                p[if i % 4 == 1 { 0 } else { m - 1 }] = 255;
            }
            p
        })
        .collect();
    (text, patterns)
}

fn batch(patterns: &[Vec<u8>], f: impl Fn(&[u8]) -> usize) -> usize {
    let mut total = 0;
    for p in black_box(patterns) {
        total += black_box(f(black_box(p)));
    }
    total
}

fn measure<I>(rounds: usize, build: impl Fn() -> I, query: impl Fn(&I) -> usize) {
    let start = Instant::now();
    let index = black_box(build());
    let result = black_box(query(&index));
    let first = start.elapsed().as_nanos();
    for _ in 0..3 {
        black_box(query(&index));
    }
    let start = Instant::now();
    for _ in 0..rounds {
        black_box(query(&index));
    }
    let elapsed = start.elapsed().as_nanos();
    let drop_start = Instant::now();
    drop(index);
    let drop_ns = drop_start.elapsed().as_nanos();
    println!("{first},{elapsed},{rounds},{result},{drop_ns}");
}
fn main() {
    let args: Vec<_> = env::args().collect();
    if args.len() != 6 {
        println!("Use measurements/replay.sh for the process design");
        return;
    }
    let n = args[2].parse().unwrap();
    let queries = args[3].parse().unwrap();
    let rounds = args[5].parse().unwrap();
    let (text, patterns) = input(&args[1], n, queries);
    let bytes_in = black_box(text.as_slice());
    let ps = patterns.as_slice();
    match args[4].as_str() {
        "verify" => {
            let a = Counts::<Sparse>::build(bytes_in);
            let b = Counts::<Dense>::build(bytes_in);
            let mut sum = 0;
            let mut starts = 0;
            let mut bytes = 0;
            for p in ps {
                let want = enumerate(bytes_in, p);
                assert_eq!(scan(bytes_in, p), want);
                assert_eq!(a.count(p), want);
                assert_eq!(b.count(p), want);
                sum += want;
                starts += n - p.len() + 1;
                bytes += p.len();
            }
            assert_eq!(&a.stats()[..3], &b.stats()[..3]);
            print!("{sum},{starts},{bytes}");
            for v in a.stats().into_iter().chain(b.stats()) {
                print!(",{v}");
            }
            println!();
        }
        "scan" => measure(rounds, || bytes_in, |s| batch(ps, |p| scan(s, p))),
        "model" => measure(rounds, || bytes_in, |s| batch(ps, |p| enumerate(s, p))),
        "sparse" | "control" => measure(
            rounds,
            || Counts::<Sparse>::build(bytes_in),
            |s| batch(ps, |p| s.count(p)),
        ),
        "dense" => measure(
            rounds,
            || Counts::<Dense>::build(bytes_in),
            |s| batch(ps, |p| s.count(p)),
        ),
        _ => panic!("arm"),
    }
}
