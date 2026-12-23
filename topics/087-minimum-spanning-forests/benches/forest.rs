//! A single process measures a first solve or a fixed warm batch.
use std::{hint::black_box, time::Instant};
use topic_087::{Edge, METHODS, certify, exhaustive, forest};

fn graph(name: &str) -> (usize, Vec<Edge>, u32) {
    if name == "tiny" {
        return (
            5,
            vec![(0, 1, 1), (0, 2, 1), (1, 2, 1), (2, 3, 2), (1, 3, 4)],
            20_000,
        );
    }
    if name == "levels" {
        // Each phase pairs adjacent equal-sized subpaths.
        return (
            1024,
            (1_usize..1024)
                .map(|i| (i - 1, i, i64::from(i.trailing_zeros())))
                .collect(),
            8,
        );
    }
    let n = if name.ends_with("128") { 128 } else { 512 };
    let mut state = 87_u64;
    let mut next = || {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1);
        u32::try_from(state >> 32).unwrap()
    };
    let mut e = Vec::new();
    if name.starts_with("dense") || name == "ties" {
        for a in 0..n {
            for b in a + 1..n {
                let w = next();
                e.push((a, b, i64::from(if name == "ties" { w % 4 } else { w })));
            }
        }
        return (n, e, if n == 128 { 12 } else { 2 });
    }
    for a in 0..n {
        let width = if name == "islands" { 16 } else { n };
        let base = a / width * width;
        for j in 0..4 {
            let b = if j == 0 {
                (a + 1) % width
            } else {
                next() as usize % width
            };
            e.push((a, base + b, i64::from(next())));
        }
    }
    if name == "sorted" {
        e.sort_unstable_by_key(|e| e.2);
    }
    (n, e, if n == 128 { 64 } else { 16 })
}

fn main() {
    let args: Vec<_> = std::env::args().collect();
    if args.len() != 4 {
        return;
    }
    let (n, e, reps) = graph(&args[1]);
    if args[2] == "check" {
        let mut expected = None;
        for method in METHODS {
            let mut ids = forest(n, &e, method).unwrap();
            let cost = certify(n, &e, &ids).unwrap();
            if e.len() <= 16 {
                assert_eq!(exhaustive(n, &e), Some(cost));
            }
            ids.sort_unstable();
            assert_eq!(expected.get_or_insert_with(|| ids.clone()), &ids);
            println!(
                "{} {method:?} n={n} m={} chosen={} cost={cost} prim_slots={} adjacency={}",
                args[1],
                e.len(),
                ids.len(),
                n * n,
                2 * e.len()
            );
        }
        return;
    }
    let method = match args[3].as_str() {
        "K" | "A" => METHODS[0],
        "P" => METHODS[1],
        "B" => METHODS[2],
        _ => panic!("unknown solver"),
    };
    let solve = || {
        drop(black_box(
            forest(black_box(n), black_box(&e), method).unwrap(),
        ));
    };
    let count = match args[2].as_str() {
        "first" => 1,
        "warm" => {
            for _ in 0..3 {
                solve();
            }
            reps
        }
        _ => panic!("unknown boundary"),
    };
    let start = Instant::now();
    for _ in 0..count {
        solve();
    }
    println!("{count} {}", start.elapsed().as_nanos());
}
