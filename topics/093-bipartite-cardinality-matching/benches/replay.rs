//! Check a workload with one argument. Add an arm index for timing.
use std::{env, hint::black_box, time::Instant};
use topic_093::{FREE, Method, minimum_cover, profile, solve, verify};

fn graph(name: &str) -> (usize, Vec<Vec<usize>>) {
    let n = match name {
        "tiny" => {
            return (
                5,
                vec![vec![0, 1], vec![0], vec![2, 3], vec![2], vec![4], vec![4]],
            );
        }
        "small" => 16,
        "medium" => 128,
        "dense" | "diagonal" => 256,
        "deep" => 16384,
        "easy" | "contested" | "scarce" | "sparse" | "duplicates" => 1024,
        _ => panic!("unknown shape"),
    };
    let r = if name == "scarce" { 32 } else { n };
    let rows = (0..n)
        .map(|u| match name {
            "diagonal" => (0..r).map(|v| (u + v) % r).collect(),
            "dense" | "scarce" => (0..r).collect(),
            "deep" if u == n - 1 => vec![0],
            "deep" => vec![u, u + 1],
            "easy" if u == 0 => vec![0],
            "easy" => vec![u, u - 1],
            "sparse" => (0..8).map(|v| (u * 17 + v * 53) % r).collect(),
            _ if u == 0 => vec![0],
            "duplicates" => vec![u - 1, u - 1, u, u],
            _ => vec![u - 1, u],
        })
        .collect();
    (r, rows)
}

fn main() {
    let args: Vec<_> = env::args().skip(1).filter(|s| s != "--bench").collect();
    let Some(name) = args.first() else {
        return;
    };
    let (r, g) = graph(name);
    let methods = [Method::Single, Method::Layered, Method::Single];
    if args.len() == 1 {
        for method in methods {
            let s = solve(&g, r, method).unwrap();
            assert!(verify(&g, r, &s));
            let k = s.slots.iter().filter(|&&v| v != FREE).count();
            assert_eq!(k, r);
            if let Some(expected) = minimum_cover(&g, r) {
                assert_eq!(k, expected);
            }
            let (other, work) = profile(&g, r, method).unwrap();
            assert_eq!(s, other);
            println!(
                "{name} {method:?} {} {r} {} {k} {} {} {} {} {} {} {}",
                g.len(),
                g.iter().map(Vec::len).sum::<usize>(),
                work.rounds,
                work.breadth,
                work.depth,
                work.cover,
                work.writes,
                work.buffers,
                work.bytes
            );
        }
        return;
    }
    let m = methods[args[1].parse::<usize>().unwrap()];
    let once = || {
        drop(black_box(
            solve(black_box(&g), black_box(r), black_box(m)).unwrap(),
        ));
    };
    let start = Instant::now();
    once();
    let first = start.elapsed().as_nanos();
    for _ in 0..2 {
        once();
    }
    let start = Instant::now();
    for _ in 0..3 {
        once();
    }
    println!("{first} {}", start.elapsed().as_nanos());
}
