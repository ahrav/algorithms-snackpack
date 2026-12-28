//! One labeled child process measures first use and three warm solves.
use std::{env, hint::black_box, time::Instant};
use topic_092::{Edge, Method, minimum_cut, profile, solve, verify};

fn graph(name: &str) -> (usize, Vec<Edge>) {
    match name {
        "repair" | "ordered" | "closed" => {
            let mut g = vec![
                (0, 1, 1),
                (0, 2, 1),
                (1, 3, 1),
                (1, 4, u64::from(name != "closed")),
                (2, 3, 1),
                (3, 5, 1),
                (4, 5, 1),
            ];
            if name == "ordered" {
                g.swap(2, 3);
            }
            (6, g)
        }
        "chain" => (4097, (0..4096).map(|a| (a, a + 1, 17)).collect()),
        "dense" | "sparse" | "skew" => {
            let k = 96;
            let t = 2 * k + 1;
            let mut g = Vec::new();
            for i in 0..k {
                let cap = if name == "skew" && i % 8 == 0 { 96 } else { 1 };
                g.push((0, i + 1, cap));
                g.push((k + i + 1, t, cap));
                let width = if name == "sparse" { 3 } else { k };
                for j in 0..width {
                    g.push((i + 1, k + 1 + (i + j) % k, 1));
                }
            }
            (t + 1, g)
        }
        "early" | "late" => {
            let mut g: Vec<_> = (1..=1024).map(|i| (0, i, 1)).collect();
            g.push((0, 1025, 1));
            if name == "early" {
                g.rotate_right(1);
            }
            (1026, g)
        }
        _ => {
            let k = match name {
                "two" => 2,
                "eight" => 8,
                "wide" => 256,
                _ => panic!("unknown graph"),
            };
            let g = (1..=k).flat_map(|u| [(0, u, 1), (u, k + 1, 1)]).collect();
            (k + 2, g)
        }
    }
}

fn main() {
    // Cargo appends --bench to custom benchmark invocations.
    let args: Vec<_> = env::args().skip(1).filter(|arg| arg != "--bench").collect();
    let Some(name) = args.first() else {
        return;
    };
    let (n, e) = graph(name);
    let methods = [Method::EdmondsKarp, Method::Dinic, Method::EdmondsKarp];
    if args.len() == 1 {
        for m in methods {
            let s = solve(n, &e, m).unwrap();
            assert!(verify(n, &e, &s));
            if n <= 20 {
                assert_eq!(Some(s.value), minimum_cut(n, &e));
            }
            let (other, w) = profile(n, &e, m).unwrap();
            assert_eq!(s, other);
            println!(
                "{name} {m:?} {n} {} {} {} {} {} {} {} {}",
                e.len(),
                s.value,
                w.searches,
                w.probes,
                w.pushes,
                w.reversals,
                w.buffers,
                w.bytes
            );
        }
        return;
    }
    let m = methods[args[1].parse::<usize>().unwrap()];
    let once = || {
        drop(black_box(
            solve(black_box(n), black_box(&e), black_box(m)).unwrap(),
        ));
    };
    let start = Instant::now();
    once();
    let cold = start.elapsed().as_nanos();
    for _ in 0..2 {
        once();
    }
    let start = Instant::now();
    for _ in 0..3 {
        once();
    }
    let warm = start.elapsed().as_nanos();
    println!("{cold} {warm}");
}
