//! One fresh process per treatment. No arguments runs the smoke check.
use std::{env, hint::black_box, time::Instant};
use topic_094::{Plan, Row, enumerate, hungarian, network, valid_assignment, valid_flow, via_flow};

fn table(n: usize, kind: &str) -> Vec<Row> {
    if kind == "trap" {
        return vec![vec![Some(1), Some(3)], vec![Some(2), Some(10)]];
    }
    let mut seed = 94u64;
    (0..n)
        .map(|i| {
            (0..n)
                .map(|j| {
                    seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
                    let w = u32::try_from(seed >> 32).unwrap() % 1000;
                    match kind {
                        "ties" => Some(1),
                        "sparse" => ((j + n - i) % n < 3).then_some(w),
                        "diagonal" => Some(if i == j { 0 } else { w + 1 }),
                        "dense" => Some(w),
                        _ => panic!("unknown matrix"),
                    }
                })
                .collect()
        })
        .collect()
}
#[inline(never)]
fn solve(tag: &str, c: &[Row]) -> Plan {
    match tag {
        "Enum" => enumerate(c),
        "Hung" | "Copy" => hungarian(c),
        "Flow" => via_flow(c),
        _ => panic!("unknown solver"),
    }
    .unwrap()
}
fn check(c: &[Row]) {
    let a = hungarian(c).unwrap();
    assert!(a.labels.is_some() && valid_assignment(c, &a));
    let b = via_flow(c).unwrap();
    assert!(valid_assignment(c, &b));
    assert_eq!(a.cost, b.cost);
    let (arcs, f) = network(c).unwrap();
    assert!(valid_flow(
        2 * c.len() + 2,
        &arcs,
        u32::try_from(c.len()).unwrap(),
        &f
    ));
    assert_eq!(f.cost, b.cost);
    if c.len() <= 7 {
        let oracle = enumerate(c).unwrap();
        assert!(valid_assignment(c, &oracle));
        assert_eq!(oracle.cost, a.cost);
    }
    println!("{}", a.cost);
}
fn main() {
    let args: Vec<_> = env::args().collect();
    if args.len() != 5 {
        check(&table(2, "trap"));
        return;
    }
    let c = table(args[1].parse().unwrap(), &args[2]);
    let tag = &args[3];
    if tag == "check" {
        check(&c);
        return;
    }
    let reps: u32 = args[4].parse().unwrap();
    let once = || {
        let a = black_box(solve(black_box(tag), black_box(&c)));
        let pair = (a.cost, a.scans);
        drop(a);
        pair
    };
    let start = Instant::now();
    let (cost, scans) = once();
    let first = start.elapsed().as_nanos();
    for _ in 0..3 {
        black_box(once());
    }
    let start = Instant::now();
    for _ in 0..reps {
        black_box(once());
    }
    let warm = start.elapsed().as_nanos();
    println!("{cost} {scans} {first} {warm}");
}
