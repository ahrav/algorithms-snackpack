//! Instrumented encode and decode process workload.
use std::fmt::Write;
use std::{hint::black_box, time::Instant};
use topic_080_lempel_ziv::{Parser, decode, encode};
fn data(shape: &str, n: usize) -> Vec<u8> {
    let mut state = 0x0123_4567_89ab_cdef_u64;
    (0..n)
        .map(|i| {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            match shape {
                "random" => state.to_le_bytes()[0],
                "run" => b'a',
                "trap" => b"aaabaaaaaa"[i % 10],
                "prefix" => {
                    if i % 8 == 7 {
                        state.to_le_bytes()[0]
                    } else {
                        b"abacaba"[i % 8]
                    }
                }
                _ => panic!("unknown workload"),
            }
        })
        .collect()
}
fn hex(x: &[u8]) -> String {
    x.iter().fold(String::new(), |mut text, byte| {
        write!(text, "{byte:02x}").unwrap();
        text
    })
}
fn main() {
    let a: Vec<String> = std::env::args().collect();
    if a.len() < 6 {
        for parser in [
            Parser::Greedy,
            Parser::Lazy,
            Parser::Optimal,
            Parser::Chain4,
        ] {
            let input = b"aaabaaaaaa";
            let encoded = encode(input, parser);
            assert_eq!(decode(&encoded.bytes, input.len()).unwrap(), input);
        }
        return;
    }
    let name = &a[1];
    let shape = &a[2];
    let n: usize = a[3].parse().unwrap();
    let operation = &a[4];
    let reps: usize = a[5].parse().unwrap();
    let parser = match name.as_str() {
        "greedy" => Parser::Greedy,
        "lazy" => Parser::Lazy,
        "optimal" => Parser::Optimal,
        "chain4" => Parser::Chain4,
        _ => panic!("unknown parser"),
    };
    let input = data(shape, n);
    let e = encode(&input, parser);
    assert_eq!(decode(&e.bytes, n).unwrap(), input);
    let start = Instant::now();
    for _ in 0..reps {
        if operation == "encode" {
            drop(black_box(encode(black_box(&input), parser)));
        } else {
            drop(black_box(decode(black_box(&e.bytes), n).unwrap()));
        }
    }
    let ns = start.elapsed().as_nanos();
    println!(
        "{{\"candidate\":\"{name}\",\"shape\":\"{shape}\",\"n\":{n},\"operation\":\"{operation}\",\"reps\":{reps},\"ns\":{ns},\"size\":{},\"probes\":{},\"comparisons\":{},\"input_hex\":\"{}\",\"encoded_hex\":\"{}\"}}",
        e.bytes.len(),
        e.probes,
        e.comparisons,
        hex(&input),
        hex(&e.bytes)
    );
}
