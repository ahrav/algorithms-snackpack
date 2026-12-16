//! Prepared, first-use and reconstruction timing boundaries.
use erasure_coding_and_reconstruction::{Codec, xor_parity};
use std::{hint::black_box, time::Instant};
#[allow(clippy::cast_precision_loss)]
fn main() {
    let args: Vec<_> = std::env::args().collect();
    if args.len() == 1 {
        return;
    }
    let mode = &args[1];
    let phase = &args[2];
    let k: usize = args[3].parse().unwrap();
    let r: usize = args[4].parse().unwrap();
    let length: usize = args[5].parse().unwrap();
    let zero = args[6] == "zero";
    let data: Vec<Vec<u8>> = (0..k)
        .map(|i| {
            (0..length)
                .map(|j| {
                    if zero {
                        0
                    } else {
                        (i * 13 + j * 29).to_le_bytes()[0]
                    }
                })
                .collect()
        })
        .collect();
    let lookup = mode == "table";
    let codec = Codec::new(k, r).unwrap();
    let expected = codec.parity_plan(false).apply(&data).unwrap();
    assert_eq!(codec.parity_plan(true).apply(&data).unwrap(), expected);
    let plan = codec.parity_plan(lookup);
    let encoded = codec.encode(&data, false).unwrap();
    let mut damaged: Vec<_> = encoded.into_iter().map(Some).collect();
    for shard in damaged.iter_mut().take(r.min(k)) {
        *shard = None;
    }
    assert_eq!(codec.recover(&damaged, lookup).unwrap(), data);
    let repetitions = (262_144 / (k * length).max(1)).clamp(2, 200);
    let start = Instant::now();
    for _ in 0..repetitions {
        if mode == "xor" {
            drop(black_box(xor_parity(black_box(&data)).unwrap()));
        } else if phase == "warm" {
            drop(black_box(plan.apply(black_box(&data)).unwrap()));
        } else if phase == "first" {
            let fresh = Codec::new(k, r).unwrap();
            drop(black_box(
                fresh.parity_plan(lookup).apply(black_box(&data)).unwrap(),
            ));
        } else {
            drop(black_box(
                codec.recover(black_box(&damaged), lookup).unwrap(),
            ));
        }
    }
    println!(
        "{:.3}",
        start.elapsed().as_nanos() as f64 / repetitions as f64
    );
}
