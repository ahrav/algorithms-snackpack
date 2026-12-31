//! Each measured process executes one label on one fixed input.
use std::{hint::black_box, time::Instant};
use topic_095::{Matching, blossom, exhaustive};
type Edge = (usize, usize);
fn edges(n: usize, kind: &str) -> Vec<Edge> {
    match kind {
        "nested" | "reversed" => {
            let mut e = vec![(1, 2), (3, 4), (0, 1), (0, 2), (1, 3), (1, 4), (3, 5)];
            if kind == "reversed" {
                e.reverse();
            }
            e
        }
        "path" => (1..n).map(|v| (v - 1, v)).collect(),
        "triangles" => (0..n)
            .step_by(3)
            .flat_map(|i| [(i, i + 1), (i + 1, i + 2), (i + 2, i)])
            .collect(),
        "badorder" => (0..n)
            .step_by(4)
            .flat_map(|i| [(i + 1, i + 2), (i, i + 1), (i + 2, i + 3)])
            .collect(),
        "dense" | "control" => (0..n)
            .flat_map(|a| (a + 1..n).map(move |b| (a, b)))
            .collect(),
        _ => panic!(),
    }
}
fn solve(n: usize, e: &[Edge], tag: &str) -> Matching {
    match tag {
        "Branch" => exhaustive(n, e),
        "Empty" => blossom(n, e, false),
        "Seed" | "Copy" => blossom(n, e, true),
        _ => panic!(),
    }
    .unwrap()
}
fn validate(m: &Matching, n: usize, e: &[Edge], want: usize) {
    let mut count = 0;
    for a in 0..64 {
        if let Some(b) = m.partner(a) {
            assert!(a < n && b < n && a != b && m.partner(b) == Some(a));
            assert!(e.contains(&(a, b)) || e.contains(&(b, a)));
            count += 1;
        }
    }
    assert_eq!((m.size, count), (want, want * 2));
}
fn main() {
    let args: Vec<_> = std::env::args().collect();
    if args.len() != 5 {
        return;
    }
    let n = args[1].parse().unwrap();
    let k = args[2].as_str();
    let tag = args[3].as_str();
    let reps: usize = args[4].parse().unwrap();
    let e = edges(n, k);
    let want = if k == "triangles" { n / 3 } else { n / 2 };
    if tag == "check" {
        for label in ["Branch", "Seed", "Empty"] {
            if n <= 12 || label != "Branch" {
                validate(&solve(n, &e, label), n, &e, want);
            }
        }
        println!("{want}");
        return;
    }
    let call = || black_box(solve(black_box(n), black_box(&e), black_box(tag)));
    let start = Instant::now();
    let m = call();
    let first = start.elapsed().as_nanos();
    validate(&m, n, &e, want);
    for _ in 0..3 {
        call();
    }
    let start = Instant::now();
    for _ in 0..reps {
        call();
    }
    let elapsed = start.elapsed().as_nanos();
    println!(
        "{} {} {} {} {} {} {}",
        m.size, m.calls, m.visits, m.shrinks, m.nested, first, elapsed
    );
}
