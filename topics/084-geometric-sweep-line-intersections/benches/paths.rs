//! Single-process samples. Use measurements/run.py to assign fresh processes.
use std::{env, hint::black_box, time::Instant};
use topic_084::{Report, Segment, all_pairs, spans, sweep};

fn workload(kind: &str, n: i16) -> Vec<Segment> {
    assert!(n > 0 && n <= 2048 && n % 8 == 0);
    if kind == "dense" {
        assert!(n <= 176);
    }
    let mut rows: Vec<_> = (0..n)
        .map(|i| {
            let (left, right) = match kind {
                "short" => ((3 * i, 0), (3 * i + 2, n)),
                "wide" => ((0, i), (n, i + n)),
                "cluster" => ((0, i), (n, i ^ 7)),
                "fan" => ((0, i), (n, n - 1 - i)),
                "dense" => ((0, i), (n, -(i * i))),
                _ => panic!("unknown fixture"),
            };
            Segment::new(left, right).unwrap()
        })
        .collect();
    // Fixed permutation with the same positions in all arms.
    for i in (1..rows.len()).rev() {
        rows.swap(i, (i * 147 + 73) % (i + 1));
    }
    rows
}
fn run(f: fn(&[Segment]) -> Report, rows: &[Segment], count: u32) -> u128 {
    let now = Instant::now();
    for _ in 0..count {
        drop(black_box(f(black_box(rows))));
    }
    now.elapsed().as_nanos()
}
fn main() {
    let args: Vec<_> = env::args().collect();
    if args.len() < 5 {
        return;
    }
    let rows = workload(&args[2], args[3].parse().unwrap());
    let times: u32 = args[4].parse().unwrap();
    if args[1] == "check" {
        let truth = all_pairs(&rows).pairs;
        for (label, mut report) in [
            ("pairs", all_pairs(&rows)),
            ("spans", spans(&rows)),
            ("sweep", sweep(&rows)),
        ] {
            report.pairs.sort_unstable();
            assert_eq!(report.pairs, truth);
            println!(
                "{label} {} {} {} {} {}",
                truth.len(),
                report.probes,
                report.events,
                report.peak,
                report.visits
            );
        }
        return;
    }
    let f = match args[1].as_str() {
        "pairs" | "control" => all_pairs,
        "spans" => spans,
        "sweep" => sweep,
        "empty" => |_: &[Segment]| Report::default(),
        _ => panic!("unknown method"),
    };
    let first = run(f, &rows, 1);
    if times == 0 {
        println!("{first}");
        return;
    }
    run(f, &rows, 2);
    let total = run(f, &rows, times);
    println!("{first} {total} {times}");
}
