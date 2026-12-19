//! One process runs a verification pass or one labelled timing sample.
use std::cmp::Ordering;
use std::hint::black_box;
use std::time::Instant;
use topic_083::{Point, Triple, area, filtered, hull, screen, walk, wide};

fn make(size: usize, shape: &str) -> Vec<Triple> {
    let mut state = 83_u32;
    let mut draw = || {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        i32::from_ne_bytes(state.to_ne_bytes())
    };
    (0..size)
        .map(|i| {
            let m = (1 << 29) + (draw() & 0x0fff_ffff);
            let a = (0, 0);
            let b = (m, m - 1);
            let c = (m + 1, m);
            match shape {
                "near" => [a, b, c],
                "mix" if i % 4 == 0 => [a, b, c],
                "line" => [a, (m, m), (m + 1, m + 1)],
                "cloud" | "mix" => [(draw(), draw()), (draw(), draw()), (draw(), draw())],
                _ => panic!("unknown distribution"),
            }
        })
        .collect()
}

fn verify(ts: &[Triple], pts: &[Point]) {
    let mut ties = 0;
    for &t in ts {
        let expected = area(t);
        assert_eq!(wide(t), expected);
        assert_eq!(filtered(t), expected);
        ties += usize::from(screen(t).is_none());
    }
    let expected = walk(pts);
    for f in [wide, area, filtered] {
        assert_eq!(hull(pts, f), expected);
    }
    let (mut tests, mut fallbacks) = (0, 0);
    assert_eq!(
        hull(pts, |t| {
            tests += 1;
            fallbacks += usize::from(screen(t).is_none());
            filtered(t)
        }),
        expected
    );
    println!("{ties} {tests} {fallbacks} {}", expected.len());
}

#[inline(never)]
fn batch(ts: &[Triple], turn: impl Fn(Triple) -> Ordering) -> usize {
    ts.iter()
        .map(|&t| match turn(t) {
            Ordering::Greater => 2,
            Ordering::Equal => 1,
            Ordering::Less => 0,
        })
        .sum()
}

#[inline(never)]
fn build(pts: &[Point], turn: impl Fn(Triple) -> Ordering) -> usize {
    let corners = hull(pts, turn);
    black_box(&corners).len()
}

fn time(
    ts: &[Triple],
    pts: &[Point],
    kind: &str,
    warm: bool,
    turn: impl Fn(Triple) -> Ordering + Copy,
) {
    let run = || match kind {
        "turn" => batch(black_box(ts), turn),
        "hull" => build(black_box(pts), turn),
        _ => panic!("unknown operation"),
    };
    let mut rounds = 1;
    if warm {
        rounds = if kind == "turn" {
            1_000_000 / ts.len()
        } else {
            100_000 / ts.len()
        };
        for _ in 0..rounds {
            black_box(run());
        }
    }
    let mut sum = 0;
    let start = Instant::now();
    for _ in 0..rounds {
        sum += black_box(run());
    }
    let ns = start.elapsed().as_nanos();
    let items = if kind == "turn" { ts.len() } else { pts.len() };
    println!("{ns} {} {sum}", rounds * items);
}

fn main() {
    let args: Vec<_> = std::env::args().collect();
    if args.len() == 1 {
        return;
    }
    assert_eq!(args.len(), 6);
    let ts = make(args[1].parse().unwrap(), &args[3]);
    let pts = ts.as_flattened();
    let warm = args[5] == "warm";
    match args[4].as_str() {
        "verify" => verify(&ts, pts),
        "wide" => time(&ts, pts, &args[2], warm, wide),
        "area" => time(&ts, pts, &args[2], warm, area),
        "filtered" => time(&ts, pts, &args[2], warm, filtered),
        _ => panic!("unknown candidate"),
    }
}
