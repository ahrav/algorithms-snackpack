//! Exact model, round-trip, and hostile-input contract checks.
use topic_081::{Codec, Error, MAX_SYMBOLS, canonical, decode, encode, normalize};

const CODECS: [Codec; 5] = [
    Codec::Raw,
    Codec::Packed,
    Codec::Huffman,
    Codec::Range,
    Codec::Rans,
];

#[test]
fn exact_model_and_canonical_vector() {
    let input: Vec<_> = b"ABACABADABACABAD".iter().map(|v| v - b'A').collect();
    assert_eq!(normalize(&input), Ok([128, 64, 32, 32]));
    assert_eq!(normalize(&[]), Ok([64; 4]));
    assert_eq!(normalize(&[0; 256]), Ok([253, 1, 1, 1]));
    assert_eq!(
        canonical([128, 64, 32, 32]),
        Ok([(0, 1), (2, 2), (6, 3), (7, 3)])
    );
    let frame = encode(&input, Codec::Huffman, false).unwrap();
    assert_eq!(&frame[13..17], &28u32.to_le_bytes());
    assert_eq!(frame.len(), 21);
    assert_eq!(&frame[17..], &[0x4c, 0x9d, 0x32, 0x70]);
}

#[test]
fn exhaustive_small_blocks_and_model_invariants() {
    for n in 0..=7 {
        for mut code in 0..4usize.pow(n) {
            let mut input = vec![0; usize::try_from(n).unwrap()];
            for s in &mut input {
                *s = u8::try_from(code % 4).unwrap();
                code /= 4;
            }
            let f = normalize(&input).unwrap();
            assert!(f.iter().all(|&v| v > 0));
            assert_eq!(f.iter().sum::<u16>(), 256);
            for codec in CODECS {
                for stale in [false, true] {
                    let frame = encode(&input, codec, stale).unwrap();
                    assert_eq!(
                        decode(&frame, input.len()),
                        Ok(input.clone()),
                        "{codec:?} {stale} {input:?}"
                    );
                }
            }
        }
    }
}

#[test]
fn malformed_boundaries_and_limits() {
    for codec in CODECS {
        let frame = encode(&[0, 1, 2, 3, 0], codec, false).unwrap();
        assert_eq!(decode(&frame, 4), Err(Error::Limit));
        for end in 0..frame.len() {
            assert!(decode(&frame[..end], 5).is_err());
        }
        let mut trailing = frame.clone();
        trailing.push(0);
        assert_eq!(decode(&trailing, 5), Err(Error::Format));
        if !matches!(codec, Codec::Raw | Codec::Packed) {
            let mut bad = frame.clone();
            bad[5] = 0;
            bad[6] = 0;
            assert_eq!(decode(&bad, 5), Err(Error::Model));
        }
    }
    assert_eq!(normalize(&[4]), Err(Error::Symbol));
    assert_eq!(encode(&[4], Codec::Raw, false), Err(Error::Symbol));
    assert_eq!(canonical([0, 128, 64, 64]), Err(Error::Model));
    assert_eq!(canonical([1, 1, 1, 1]), Err(Error::Model));
    assert_eq!(decode(&[9, 0, 0, 0, 0], 0), Err(Error::Format));
    let mut huge = vec![0];
    huge.extend(u32::try_from(MAX_SYMBOLS + 1).unwrap().to_le_bytes());
    assert_eq!(decode(&huge, usize::MAX), Err(Error::Limit));
    let mut padding = encode(&[0], Codec::Huffman, false).unwrap();
    *padding.last_mut().unwrap() |= 1;
    assert_eq!(decode(&padding, 1), Err(Error::Format));
}

#[test]
fn sampled_corrupt_inputs_stay_bounded() {
    let mut state = 81u64;
    for i in 0..5000 {
        let mut bytes = Vec::new();
        for _ in 0..i % 80 {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            bytes.push(u8::try_from(state & 255).unwrap());
        }
        if let Ok(out) = decode(&bytes, 64) {
            assert!(out.len() <= 64);
            assert!(out.iter().all(|&s| s < 4));
        }
    }
    for codec in CODECS {
        let frame = encode(&[0, 1, 0, 2, 0, 3, 0, 1], codec, false).unwrap();
        for position in 0..frame.len() {
            for bit in 0..8 {
                let mut changed = frame.clone();
                changed[position] ^= 1 << bit;
                if let Ok(out) = decode(&changed, 8) {
                    assert!(out.len() <= 8);
                    assert!(out.iter().all(|&s| s < 4));
                }
            }
        }
    }
}

#[test]
fn maximum_block_and_long_refill_sequences() {
    let large = vec![0; MAX_SYMBOLS];
    assert_eq!(normalize(&large), Ok([253, 1, 1, 1]));
    for codec in [Codec::Raw, Codec::Packed] {
        assert_eq!(
            decode(&encode(&large, codec, false).unwrap(), MAX_SYMBOLS),
            Ok(large.clone())
        );
    }
    assert_eq!(
        encode(&vec![0; MAX_SYMBOLS + 1], Codec::Raw, false),
        Err(Error::Limit)
    );
    for kind in ["uniform", "skew", "shift", "single"] {
        let input = topic_081::workload(4096, kind);
        for codec in CODECS {
            for stale in [false, true] {
                assert_eq!(
                    decode(&encode(&input, codec, stale).unwrap(), input.len()),
                    Ok(input.clone())
                );
            }
        }
    }
}
