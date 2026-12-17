//! Emit bounded source/frame pairs for an independent Python decoder.
use std::fmt::Write;
use topic_081::{Codec, encode};

fn hex(bytes: &[u8]) -> String {
    let mut text = String::new();
    for v in bytes {
        write!(&mut text, "{v:02x}").unwrap();
    }
    text
}

fn main() {
    for n in 0..=5u32 {
        for mut index in 0..4usize.pow(n) {
            let mut input = vec![0; usize::try_from(n).unwrap()];
            for value in &mut input {
                *value = u8::try_from(index % 4).unwrap();
                index /= 4;
            }
            for codec in [
                Codec::Raw,
                Codec::Packed,
                Codec::Huffman,
                Codec::Range,
                Codec::Rans,
            ] {
                for stale in [false, true] {
                    println!(
                        "{} {}",
                        hex(&input),
                        hex(&encode(&input, codec, stale).unwrap())
                    );
                }
            }
        }
    }
}
