//! Measure one build/query/drop and repeated queries on a resident index.
use std::{env, hint::black_box, time::Instant};
use topic_086::{Index, Method, oracle};

fn points<const D: usize>(shape: &str, n: usize) -> Vec<[i16; D]> {
    let mut state = 20_261_222_u64;
    (0..n + 32)
        .map(|i| {
            std::array::from_fn(|j| {
                state = state
                    .wrapping_mul(6_364_136_223_846_793_005)
                    .wrapping_add(1_442_695_040_888_963_407);
                let x = i16::try_from(state >> 50).unwrap();
                match shape {
                    "uniform" => x - 8192,
                    "cluster" => i16::try_from((i % 8) * 1500).unwrap() + x % 101 - 50,
                    "ties" => {
                        if i >= n {
                            0
                        } else if i % D == j {
                            if i % 2 == 0 { 100 } else { -100 }
                        } else {
                            0
                        }
                    }
                    _ => panic!("unknown input"),
                }
            })
        })
        .collect()
}
fn sample<const D: usize>(args: &[String]) {
    let n = args[3].parse().unwrap();
    let k = args[5].parse().unwrap();
    let reps: u32 = args[6].parse().unwrap();
    let points = points::<D>(&args[2], n);
    let (rows, queries) = points.split_at(n);
    if args[1] == "check" {
        let truth: Vec<_> = queries.iter().map(|q| oracle(rows, q, k)).collect();
        for method in [Method::Scan, Method::Box, Method::Ball, Method::Pivot] {
            let index = Index::new(rows, method);
            let (mut scores, mut bounds, mut skips) = (0, 0, 0);
            for (q, want) in queries.iter().zip(&truth) {
                let answer = index.search(q, k);
                assert_eq!(&answer.hits, want);
                scores += answer.scored;
                bounds += answer.bounds;
                skips += answer.skipped;
            }
            println!("{method:?} {scores} {bounds} {skips} {}", index.bytes());
        }
        return;
    }
    let method = match args[1].as_str() {
        "scan" | "control" => Method::Scan,
        "box" => Method::Box,
        "ball" => Method::Ball,
        "pivot" => Method::Pivot,
        "empty" => {
            black_box(rows);
            println!("0 0 0");
            return;
        }
        _ => panic!("unknown method"),
    };
    let start = Instant::now();
    {
        let index = black_box(Index::new(black_box(rows), method));
        drop(black_box(index.search(black_box(&queries[0]), k)));
    }
    let first = start.elapsed().as_nanos();
    let start = Instant::now();
    let index = black_box(Index::new(black_box(rows), method));
    let build = start.elapsed().as_nanos();
    let batch = || {
        for q in queries {
            drop(black_box(index.search(black_box(q), k)));
        }
    };
    batch();
    batch();
    let start = Instant::now();
    for _ in 0..reps {
        batch();
    }
    let total = start.elapsed().as_nanos();
    println!("{first} {build} {total}");
}
fn main() {
    let args: Vec<_> = env::args().collect();
    if args.len() < 7 {
        return;
    }
    match args[4].as_str() {
        "2" => sample::<2>(&args),
        "8" => sample::<8>(&args),
        "32" => sample::<32>(&args),
        _ => panic!("unsupported dimensions"),
    }
}
