//! Isolate one implementation per process. See measurements/run.py.
use regular_expression_automata::{Engine, Pattern, Plan, reference};
use std::{env, hint::black_box, time::Instant};

fn input(shape: &str, n: usize, width: usize) -> (Pattern, Vec<u8>) {
    let mut seed = 78u32;
    let data = (0..n)
        .map(|i| {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            match shape {
                "binary" if seed >> 31 != 0 => b'b',
                "wide" => seed.to_be_bytes()[0],
                "cycle" if i % 2 == 1 => b'b',
                "success" if i == n - 1 => b'b',
                _ => b'a',
            }
        })
        .collect();
    let p = match shape {
        "choice" => Pattern::Choice,
        "nullable" => Pattern::Nullable,
        "late" | "success" => Pattern::Late,
        _ if width == 4 => Pattern::Fourth,
        _ if width == 10 => Pattern::Tenth,
        _ => panic!("workload"),
    };
    (p, data)
}

fn verify(pattern: Pattern, text: &[u8]) {
    let expected = reference(pattern, text);
    print!("{}", expected.len());
    for plan in [Plan::Direct, Plan::Preclosed, Plan::Eight, Plan::Large] {
        let mut e = Engine::new(pattern, plan);
        print!(",{}", e.bytes());
        for _ in 0..2 {
            let (ends, w) = e.profile(text);
            assert_eq!(expected, ends);
            print!(",{},{},{},{}", w.tests, w.visits, w.hits, w.misses);
        }
        assert_eq!(expected, e.ends(text));
    }
    println!();
}

fn main() {
    let args: Vec<_> = env::args().collect();
    if args.len() != 6 {
        verify(Pattern::Choice, b"aa");
        return;
    }
    let (p, text) = input(&args[1], args[2].parse().unwrap(), args[3].parse().unwrap());
    let rounds: usize = args[5].parse().unwrap();
    let plan = match args[4].as_str() {
        "direct" | "control" => Plan::Direct,
        "table" => Plan::Preclosed,
        "small" => Plan::Eight,
        "large" => Plan::Large,
        "verify" => return verify(p, &text),
        _ => panic!("arm"),
    };
    let start = Instant::now();
    let mut e = Engine::new(black_box(p), black_box(plan));
    let result = black_box(e.ends(black_box(&text))).len();
    let first = start.elapsed().as_nanos();
    for _ in 0..4 {
        black_box(e.ends(black_box(&text)));
    }
    let start = Instant::now();
    let mut total = 0;
    for _ in 0..rounds {
        total += black_box(e.ends(black_box(&text))).len();
    }
    let warm = start.elapsed().as_nanos();
    assert_eq!(total, result * rounds);
    let start = Instant::now();
    drop(e);
    let teardown = start.elapsed().as_nanos();
    println!("{first},{warm},{rounds},{result},{teardown}");
}
