//! Time one replay per process and emit all completed answers for external checking.

use std::hint::black_box;
use std::time::Instant;

use incremental_multiset::{JoinCount, Method, Update};

const EPOCHS: usize = 64;

fn workload(name: &str) -> (usize, Vec<Vec<Update>>) {
    let keys = if name == "tiny" { 8 } else { 32_768 };
    let batches = (0..EPOCHS)
        .map(|epoch| {
            let sign = if epoch % 2 == 0 { 1 } else { -1 };
            match name {
                "tiny" | "sparse" | "dense" => {
                    let width = match name {
                        "tiny" => 6,
                        "sparse" => 12,
                        _ => keys,
                    };
                    (0..width)
                        .map(|i| Update {
                            key: (i * 8191 + epoch * 37) % keys,
                            left: sign,
                            right: -sign,
                        })
                        .collect()
                }
                "skew" => (0..1024)
                    .map(|i| Update {
                        key: (i * 7 + epoch) % 16,
                        left: sign,
                        right: -sign,
                    })
                    .collect(),
                "cancel" => (0..4096)
                    .map(|i| {
                        let delta = if i % 2 == 0 { sign } else { -sign };
                        let (key, left, right) = if i == 0 {
                            (16 + epoch, sign, -sign)
                        } else if i == 1 {
                            (0, 0, 0)
                        } else {
                            ((i / 2 * 7 + epoch) % 16, delta, -delta)
                        };
                        Update { key, left, right }
                    })
                    .collect(),
                _ => panic!("unknown workload {name}"),
            }
        })
        .collect();
    (keys, batches)
}

fn replay(join: &mut JoinCount, method: Method, batches: &[Vec<Update>], answers: &mut [i64]) {
    for (batch, answer) in batches.iter().zip(answers) {
        *answer = join.apply(method, black_box(batch));
    }
}

fn main() {
    let args: Vec<String> = std::env::args()
        .skip(1)
        .filter(|arg| arg != "--bench")
        .collect();
    let (mode, name) = match args.as_slice() {
        [] => ("raw", "tiny"),
        [mode, name] => (mode.as_str(), name.as_str()),
        _ => panic!("usage: replay [rebuild|raw|consolidated tiny|sparse|dense|skew|cancel]"),
    };
    let (method, reserve) = match mode {
        "rebuild" => (Method::Rebuild, false),
        "raw" => (Method::Raw, false),
        "consolidated" => (Method::Consolidated, true),
        _ => panic!("unknown method {mode}"),
    };
    let (keys, batches) = workload(name);
    let counts: Vec<_> = (0..keys)
        .map(|key| {
            [
                128 + i64::try_from(key % 7).unwrap(),
                128 + i64::try_from(key % 11).unwrap(),
            ]
        })
        .collect();
    let capacity = if reserve {
        batches.iter().map(Vec::len).max().unwrap()
    } else {
        0
    };
    let mut answers = [0; EPOCHS];
    {
        let mut warm = JoinCount::new(counts.clone(), capacity);
        replay(&mut warm, method, &batches, &mut answers);
        black_box(answers);
    }

    let start = Instant::now();
    let mut join = JoinCount::new(counts.clone(), capacity);
    let setup_ns = start.elapsed().as_nanos();
    let start = Instant::now();
    replay(&mut join, method, &batches, &mut answers);
    let duration_ns = start.elapsed().as_nanos();
    let answers = answers.map(|answer| answer.to_string()).join(",");
    println!("{setup_ns}\t{duration_ns}\t{answers}");
}
