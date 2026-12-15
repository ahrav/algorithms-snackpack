//! Independent interpolation, erasure masks and input contracts.
use erasure_coding_and_reconstruction::{Codec, xor_parity, xor_recover};

fn multiply(a: u8, b: u8) -> u8 {
    let mut polynomial = 0u16;
    for bit in 0..8 {
        if b & (1 << bit) != 0 {
            polynomial ^= u16::from(a) << bit;
        }
    }
    for degree in (8..16).rev() {
        if polynomial & (1 << degree) != 0 {
            polynomial ^= 0x11d << (degree - 8);
        }
    }
    u8::try_from(polynomial).unwrap()
}

fn inverse(value: u8) -> u8 {
    (1u8..=255).find(|&x| multiply(x, value) == 1).unwrap()
}

fn oracle(data: &[Vec<u8>], x: u8) -> Vec<u8> {
    let mut result = vec![0; data[0].len()];
    for (i, shard) in data.iter().enumerate() {
        let mut coefficient = 1;
        for j in 0..data.len() {
            if i != j {
                coefficient = multiply(
                    coefficient,
                    multiply(
                        x ^ u8::try_from(j).unwrap(),
                        inverse(u8::try_from(i ^ j).unwrap()),
                    ),
                );
            }
        }
        for (out, &value) in result.iter_mut().zip(shard) {
            *out ^= multiply(coefficient, value);
        }
    }
    result
}

#[test]
fn two_coefficients_over_all_byte_values() {
    // At x=2, interpolation through x=0,1 has coefficients 3,2.
    let codec = Codec::new(2, 1).unwrap();
    let values: Vec<u8> = (0..=255).collect();
    for a in 0..=255 {
        let input = vec![vec![a; 256], values.clone()];
        let expected: Vec<_> = values
            .iter()
            .map(|&b| multiply(3, a) ^ multiply(2, b))
            .collect();
        for mode in [false, true] {
            assert_eq!(codec.parity_plan(mode).apply(&input).unwrap()[0], expected);
        }
    }
}

#[test]
fn all_small_erasure_masks_and_independent_encoding() {
    for (k, r) in [(1, 1), (3, 2), (4, 2), (6, 3)] {
        let codec = Codec::new(k, r).unwrap();
        let data: Vec<Vec<u8>> = (0..k)
            .map(|i| (0..7).map(|j| (i * 13 + j * 29).to_le_bytes()[0]).collect())
            .collect();
        let encoded = codec.encode(&data, false).unwrap();
        for (x, row) in encoded.iter().enumerate() {
            assert_eq!(*row, oracle(&data, u8::try_from(x).unwrap()));
        }
        assert_eq!(codec.encode(&data, true).unwrap(), encoded);
        for mask in 0usize..(1 << (k + r)) {
            let damaged: Vec<_> = encoded
                .iter()
                .enumerate()
                .map(|(i, s)| (mask & (1 << i) == 0).then(|| s.clone()))
                .collect();
            for mode in [false, true] {
                let recovered = codec.recover(&damaged, mode);
                if mask.count_ones() <= u32::try_from(r).unwrap() {
                    assert_eq!(recovered, Some(data.clone()), "k={k} r={r} mask={mask}");
                } else {
                    assert!(recovered.is_none());
                }
            }
        }
    }
}

#[test]
fn malformed_zero_and_empty() {
    assert!(Codec::new(usize::MAX, 1).is_none());
    assert!(Codec::new(2, 0).is_none());
    let codec = Codec::new(3, 2).unwrap();
    assert!(codec.encode(&[vec![1], vec![2]], false).is_none());
    assert!(codec.encode(&[vec![1], vec![], vec![3]], false).is_none());
    assert!(codec.recover(&[None], true).is_none());
    assert!(
        codec
            .recover(
                &[
                    Some(vec![1]),
                    Some(vec![2]),
                    Some(vec![3]),
                    Some(vec![]),
                    None
                ],
                true
            )
            .is_none()
    );
    for data in [vec![vec![]; 3], vec![vec![0; 11]; 3]] {
        let encoded = codec.encode(&data, true).unwrap();
        let mut damaged: Vec<_> = encoded.into_iter().map(Some).collect();
        damaged[0] = None;
        damaged[2] = None;
        assert_eq!(codec.recover(&damaged, false), Some(data));
    }
}

#[test]
fn xor_contract() {
    let mut encoded = vec![vec![5, 0], vec![7, 0], vec![9, 0]];
    encoded.push(xor_parity(&encoded).unwrap());
    for lost in 0..4 {
        let mut shards: Vec<_> = encoded.iter().cloned().map(Some).collect();
        shards[lost] = None;
        assert_eq!(xor_recover(&shards), Some(encoded.clone()));
        shards[(lost + 1) % 4] = None;
        assert!(xor_recover(&shards).is_none());
    }
}
