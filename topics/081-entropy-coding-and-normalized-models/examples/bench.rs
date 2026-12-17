//! Fixed-boundary encode and decode process measurement.
use std::{fmt::Write, hint::black_box, time::Instant};
use topic_081::{Codec, decode, encode, workload};

fn main() {
    let args: Vec<_> = std::env::args().collect();
    if args.len() != 7 {
        println!(
            "usage: bench N KIND current|stale raw|raw-aa|packed|huffman|range|rans encode|decode REPETITIONS"
        );
        return;
    }
    let n: usize = args[1].parse().unwrap();
    let input = workload(n, &args[2]);
    let stale = args[3] == "stale";
    let codec = match args[4].as_str() {
        "raw" | "raw-aa" => Codec::Raw,
        "packed" => Codec::Packed,
        "huffman" => Codec::Huffman,
        "range" => Codec::Range,
        "rans" => Codec::Rans,
        _ => panic!("codec"),
    };
    let reps: usize = args[6].parse().unwrap();
    let frame = encode(&input, codec, stale).unwrap();
    assert_eq!(decode(&frame, n).unwrap(), input);
    let mut sink = 0;
    let start = Instant::now();
    for _ in 0..reps {
        let value = if args[5] == "encode" {
            encode(black_box(&input), codec, stale).unwrap()
        } else {
            decode(black_box(&frame), n).unwrap()
        };
        sink ^= black_box(value.len());
        black_box(value);
    }
    let elapsed = start.elapsed().as_nanos();
    let mut hex = String::new();
    for value in &frame {
        write!(&mut hex, "{value:02x}").unwrap();
    }
    println!(
        "{{\"ns\":{elapsed},\"reps\":{reps},\"size\":{},\"sink\":{sink},\"frame\":\"{hex}\"}}",
        frame.len()
    );
}
