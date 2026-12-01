//! Fixed workloads for spatial index replay.

use spatial_indexes::{Index, Method, Rect, Segment, reference};
use std::{hint::black_box, time::Instant};

fn inputs(case: &str) -> (Vec<Segment>, Vec<Rect>, usize) {
    let (n, repeats) = match case {
        "tiny" => (32, 256),
        "clustered" | "elongated" | "wide" | "overlap" => (4096, 12),
        "large" => (16384, 4),
        _ => panic!("unknown workload {case}"),
    };
    let mut state = 65001_u64;
    let mut random = |limit: i32| {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1);
        ((state >> 32) % u64::try_from(limit).unwrap()) as i32
    };
    let rows = (0..n)
        .map(|_| match case {
            "overlap" => {
                let a = random(1000);
                let b = random(1000);
                Segment::new((-3000, -3000 + a), (3000, 3000 - b))
            }
            "elongated" | "wide" => {
                let x = random(3000);
                let y = random(3000);
                Segment::new((x, y), (x + 900 + random(1500), y + random(41) - 20))
            }
            _ => {
                let x = random(8) * 512 + random(60);
                let y = random(8) * 512 + random(60);
                Segment::new((x, y), (x + random(25), y + random(25) - 12))
            }
        })
        .collect();
    let windows = (0..128)
        .map(|_| {
            let (x, y, radius) = match case {
                "overlap" => (random(100) - 50, random(100) - 50, 2),
                "elongated" => (random(4500), random(3000), 6),
                "wide" => (random(4500), random(3000), 300),
                _ => (
                    random(8) * 512 + random(60),
                    random(8) * 512 + random(60),
                    5,
                ),
            };
            Rect::new((x - radius, y - radius), (x + radius, y + radius))
        })
        .collect();
    (rows, windows, repeats)
}

fn check(rows: &[Segment], windows: &[Rect], index: &Index<'_>) {
    let mut totals = [0; 4];
    for &window in windows {
        let want_candidates = rows
            .iter()
            .enumerate()
            .filter_map(|(id, &s)| reference::candidate(s, window).then_some(id))
            .collect::<Vec<_>>();
        let want_hits = rows
            .iter()
            .enumerate()
            .filter_map(|(id, &s)| reference::intersects(s, window).then_some(id))
            .collect::<Vec<_>>();
        let mut candidates = Vec::new();
        let mut flags = Vec::new();
        let work = index.inspect(window, |id, hit| {
            candidates.push(id);
            if hit {
                flags.push(id);
            }
        });
        candidates.sort_unstable();
        flags.sort_unstable();
        assert_eq!(candidates, want_candidates);
        assert_eq!(flags, want_hits);
        let mut hits = Vec::new();
        index.query(window, |id| hits.push(id));
        hits.sort_unstable();
        assert_eq!(hits, want_hits);
        for (total, value) in totals.iter_mut().zip([
            work.node_boxes,
            work.object_boxes,
            work.candidates,
            work.hits,
        ]) {
            *total += value;
        }
    }
    println!("{} {} {} {}", totals[0], totals[1], totals[2], totals[3]);
}

fn run_queries(index: &Index<'_>, queries: &[Rect]) -> u64 {
    let mut sum = 0_u64;
    for (ordinal, &window) in queries.iter().enumerate() {
        index.query(black_box(window), |id| {
            sum = sum.wrapping_add(
                ((id as u64) ^ ((ordinal as u64) << 32)).wrapping_mul(0x9E37_79B9_7F4A_7C15),
            );
        });
    }
    sum
}

fn main() {
    let args: Vec<_> = std::env::args()
        .skip(1)
        .filter(|arg| arg != "--bench")
        .collect();
    if args.is_empty() {
        let (rows, windows, _) = inputs("tiny");
        for method in [Method::Scan, Method::Incremental, Method::Str] {
            check(&rows, &windows, &Index::new(&rows, method));
        }
        return;
    }
    let [case, method, flags @ ..] = args.as_slice() else {
        panic!("expected workload and method");
    };
    let method = match method.as_str() {
        "scan" => Method::Scan,
        "incremental" => Method::Incremental,
        "str" => Method::Str,
        _ => panic!("unknown method {method}"),
    };
    let (rows, windows, repeats) = inputs(case);
    let start = Instant::now();
    let index = black_box(Index::new(black_box(&rows), black_box(method)));
    let build = start.elapsed().as_nanos();
    if flags.first().is_some_and(|flag| flag == "check") {
        check(&rows, &windows, &index);
        return;
    }
    assert!(flags.is_empty());
    let start = Instant::now();
    black_box(run_queries(&index, &windows[..1]));
    let first = start.elapsed().as_nanos();
    let want = black_box(run_queries(&index, &windows));
    let start = Instant::now();
    let mut digest = 0_u64;
    for _ in 0..repeats {
        digest = digest.wrapping_add(black_box(run_queries(&index, black_box(&windows))));
    }
    let query = start.elapsed().as_nanos();
    assert_eq!(digest, want.wrapping_mul(repeats as u64));
    let start = Instant::now();
    drop(black_box(index));
    let teardown = start.elapsed().as_nanos();
    println!(
        "{build} {first} {query} {teardown} {} {want}",
        windows.len() * repeats
    );
}
