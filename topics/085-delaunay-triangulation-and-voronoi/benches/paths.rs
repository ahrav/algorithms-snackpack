//! One process per condition. The check mode runs separately from timing.
use std::{collections::BTreeSet, hint::black_box, time::Instant};
use topic_085::{Method, Point, build, valid};

fn input(shape: &str, n: usize) -> Vec<Point> {
    let mut state = 8591_u32;
    let mut draw = || {
        state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        i16::try_from((state >> 8) % 1801).unwrap() - 900
    };
    let mut set = BTreeSet::new();
    while set.len() < n {
        let i = i16::try_from(set.len()).unwrap();
        set.insert(match shape {
            "cloud" => (draw(), draw()),
            "line" => (i - 200, 0),
            "grid" => {
                let w = i16::try_from(n.isqrt()).unwrap();
                (i % w, i / w)
            }
            _ => panic!("shape"),
        });
    }
    set.into_iter().collect()
}

fn main() {
    let args: Vec<_> = std::env::args().collect();
    if args.len() != 6 {
        return;
    }
    let n = args[3].parse().unwrap();
    let p = input(&args[2], n);
    let method = match args[4].as_str() {
        "direct" | "copy" => Method::Direct,
        "cached" => Method::Cached,
        "shuffle" => Method::Shuffled,
        _ => panic!("method"),
    };
    if args[1] == "check" {
        let m = build(&p, method).unwrap();
        assert!(valid(&p, &m.faces));
        assert_eq!(m.tests, n as u64 * (n as u64 + 1));
        println!("{} {} {}", m.tests, m.removed, m.faces.len());
        return;
    }
    let count: usize = args[5].parse().unwrap();
    let once = || drop(black_box(build(black_box(&p), black_box(method)).unwrap()));
    if args[1] == "profile" {
        for _ in 0..count {
            once();
        }
        return;
    }
    assert_eq!(args[1], "time");
    let start = Instant::now();
    once();
    let first = start.elapsed().as_nanos();
    once();
    once();
    let start = Instant::now();
    for _ in 0..count {
        once();
    }
    println!("{} {}", first, start.elapsed().as_nanos());
}
