//! Single-label process. Use measurements/run.py for balanced assignment.
use std::hint::black_box;
use std::time::Instant;
use topic_091::{Batch, Plan};

fn data(shape: &str) -> (Vec<usize>, usize, Vec<(usize, usize)>) {
    let (length, alphabet, count) = match shape {
        "tiny" => {
            return (
                vec![0, 1, 0, 2, 1, 3, 3, 0],
                4,
                vec![(5, 7), (0, 4), (4, 8), (2, 6)],
            );
        }
        "few" => (16384, 4096, 32),
        "many" => (256, 64, 8192),
        "hot" => (16384, 8, 2048),
        "short" | "medium" | "broad" | "near" | "jump" | "repeat" => (16384, 4096, 2048),
        _ => panic!("unknown shape"),
    };
    let mut seed = 91_u64;
    let mut draw = |m: usize| {
        seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
        usize::try_from(seed >> 32).unwrap() % m
    };
    let ids = (0..length).map(|_| draw(alphabet)).collect();
    let ranges = (0..count)
        .map(|i| {
            let l = draw(length + 1);
            let r = draw(length + 1);
            match shape {
                "short" => (l, (l + 8).min(length)),
                "medium" => (l, (l + 256).min(length)),
                "near" => (i, i + length / 2),
                "jump" if i % 2 == 0 => (length - 8, length),
                "jump" => (0, 8),
                "repeat" => (length / 4, 3 * length / 4),
                _ => (l.min(r), l.max(r)),
            }
        })
        .collect();
    (ids, alphabet, ranges)
}

fn main() {
    let args: Vec<_> = std::env::args().collect();
    let shape = args.get(1).map_or("tiny", String::as_str);
    let (ids, alphabet, ranges) = data(shape);
    let batch = Batch::new(&ids, alphabet, &ranges).unwrap();
    let plans = [
        Plan::Scan,
        Plan::Input,
        Plan::Classic,
        Plan::Alternate,
        Plan::Snake,
        Plan::Latest,
        Plan::Scan,
    ];
    let Some(id) = args.get(2).and_then(|s| s.parse::<usize>().ok()) else {
        let want = batch.oracle();
        for plan in plans {
            assert_eq!(batch.solve(plan), want);
            let (actual, work) = batch.profile(plan);
            assert_eq!(actual, want);
            println!(
                "{shape} {plan:?} {} {} {} {} {} {} {} {}",
                ids.len(),
                alphabet,
                ranges.len(),
                work.visits,
                work.cells,
                work.buffers,
                work.bytes,
                work.width
            );
        }
        return;
    };
    let solve = || drop(black_box(black_box(&batch).solve(black_box(plans[id]))));
    let start = Instant::now();
    solve();
    let first = start.elapsed().as_nanos();
    for _ in 0..2 {
        solve();
    }
    let start = Instant::now();
    for _ in 0..3 {
        solve();
    }
    let warm = start.elapsed().as_nanos();
    println!("{first} {warm}");
}
