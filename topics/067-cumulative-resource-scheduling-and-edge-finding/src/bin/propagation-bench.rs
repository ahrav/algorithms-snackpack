//! Run one timed process sample of a frozen propagation workload.
use cumulative_scheduling::{Method, Presence, Task, propagate};
use std::{env, hint::black_box, time::Instant};

fn workload(name: &str) -> (Vec<Task>, u32, usize) {
    match name {
        "tiny" => (
            vec![
                Task::required(0, 0, 6, 1),
                Task::required(1, 3, 2, 2),
                Task::required(1, 3, 2, 2),
                Task::required(1, 5, 1, 2),
            ],
            3,
            8192,
        ),
        "dense" | "sparse" => {
            let stride = if name == "dense" { 4 } else { 2048 };
            let mut tasks = Vec::new();
            for i in 0..24 {
                let start = i * stride;
                tasks.push(Task::required(start, start, 2, 2));
                tasks.push(Task {
                    presence: Presence::Optional,
                    ..Task::required(start, start + stride - 1, 1, 2)
                });
            }
            (tasks, 3, if name == "dense" { 1024 } else { 64 })
        }
        "windows" => (
            (0..24)
                .map(|i| Task::required(i, i + 10, 4 + i % 3, 2))
                .collect(),
            5,
            32,
        ),
        _ => panic!("use tiny, dense, sparse, or windows"),
    }
}

fn main() {
    let mut args = env::args().skip(1);
    let method = match args.next().as_deref() {
        Some("dense") => Method::Dense,
        Some("sweep") => Method::Sweep,
        Some("windows") => Method::Windows,
        _ => panic!("use dense, sweep, or windows"),
    };
    let (tasks, capacity, iterations) = workload(&args.next().expect("workload argument"));
    let start = Instant::now();
    for _ in 0..iterations {
        black_box(propagate(black_box(&tasks), capacity, method));
    }
    let elapsed = start.elapsed().as_nanos();
    let summary = propagate(&tasks, capacity, method).map(|domains| {
        domains
            .iter()
            .flatten()
            .map(|(lo, hi)| hi - lo + 1)
            .sum::<i64>()
    });
    println!(
        "{elapsed},{iterations},{}",
        summary.map_or(-1, |value| value)
    );
}
