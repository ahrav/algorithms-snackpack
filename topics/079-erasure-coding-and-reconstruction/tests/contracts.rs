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
    // 2+2 and 2+3 include masks that leave repair shards only.
    for (k, r) in [(1, 1), (2, 2), (2, 3), (3, 2), (4, 2), (6, 3)] {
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
fn largest_codes_use_points_through_254() {
    // 1+254: interpolation through one point is constant, so every shard equals the data.
    let codec = Codec::new(1, 254).unwrap();
    let data = vec![vec![5, 0, 255]];
    let encoded = codec.encode(&data, false).unwrap();
    assert_eq!(encoded, vec![data[0].clone(); 255]);
    assert_eq!(codec.encode(&data, true).unwrap(), encoded);
    let mut last_only = vec![None; 255];
    last_only[254] = Some(encoded[254].clone());
    // 128+127: lose the first 127 data shards, the most this code tolerates.
    let wide = Codec::new(128, 127).unwrap();
    let shards: Vec<Vec<u8>> = (0..128usize)
        .map(|i| vec![(i * 13 + 29).to_le_bytes()[0]])
        .collect();
    let stored = wide.encode(&shards, false).unwrap();
    assert_eq!(stored.len(), 255);
    for x in [128u8, 254] {
        assert_eq!(stored[usize::from(x)], oracle(&shards, x));
    }
    let mut damaged: Vec<_> = stored.into_iter().map(Some).collect();
    for shard in damaged.iter_mut().take(127) {
        *shard = None;
    }
    for mode in [false, true] {
        assert_eq!(codec.recover(&last_only, mode), Some(data.clone()));
        assert_eq!(wide.recover(&damaged, mode), Some(shards.clone()));
    }
}

#[test]
fn one_plan_serves_repeated_inputs_and_rejects_malformed_ones() {
    let codec = Codec::new(3, 2).unwrap();
    let first = vec![vec![5, 1], vec![7, 2], vec![9, 3]];
    let second = vec![vec![0, 255], vec![255, 0], vec![1, 1]];
    for mode in [false, true] {
        let plan = codec.parity_plan(mode);
        for data in [&first, &second, &first] {
            assert_eq!(
                plan.apply(data).unwrap(),
                vec![oracle(data, 3), oracle(data, 4)]
            );
        }
        assert!(plan.apply(&[]).is_none());
        assert!(plan.apply(&first[..2]).is_none());
        assert!(plan.apply(&[vec![1], vec![2], vec![3], vec![4]]).is_none());
        assert!(plan.apply(&[vec![1, 2], vec![3], vec![4, 5]]).is_none());
    }
}

#[test]
fn malformed_zero_and_empty() {
    assert!(Codec::new(usize::MAX, 1).is_none());
    assert!(Codec::new(2, 0).is_none());
    let codec = Codec::new(3, 2).unwrap();
    for mode in [false, true] {
        assert!(codec.encode(&[], mode).is_none());
        assert!(codec.encode(&[vec![1], vec![2]], mode).is_none());
        assert!(
            codec
                .encode(&[vec![1], vec![2], vec![3], vec![4]], mode)
                .is_none()
        );
        assert!(codec.encode(&[vec![1], vec![], vec![3]], mode).is_none());
        assert!(codec.recover(&[], mode).is_none());
        assert!(codec.recover(&[None], mode).is_none());
        assert!(codec.recover(&vec![Some(vec![1]); 6], mode).is_none());
        // The unequal shard is among the first three survivors, then beyond them.
        for odd in [1, 3] {
            let mut shards = vec![
                Some(vec![1]),
                Some(vec![2]),
                Some(vec![3]),
                Some(vec![4]),
                None,
            ];
            shards[odd] = Some(vec![]);
            assert!(codec.recover(&shards, mode).is_none());
        }
        for data in [vec![vec![]; 3], vec![vec![0; 11]; 3]] {
            let encoded = codec.encode(&data, mode).unwrap();
            // Repairs of empty shards are empty and repairs of zero shards are zero.
            assert_eq!(encoded[3..], data[..2]);
            let mut damaged: Vec<_> = encoded.into_iter().map(Some).collect();
            damaged[0] = None;
            damaged[2] = None;
            assert_eq!(codec.recover(&damaged, mode), Some(data));
        }
    }
}

#[test]
fn xor_contract() {
    let mut encoded = vec![vec![5, 200], vec![7, 31], vec![9, 64]];
    let parity = xor_parity(&encoded).unwrap();
    assert_eq!(parity, vec![5 ^ 7 ^ 9, 200 ^ 31 ^ 64]);
    encoded.push(parity);
    let intact: Vec<_> = encoded.iter().cloned().map(Some).collect();
    assert_eq!(xor_recover(&intact), Some(encoded.clone()));
    for lost in 0..4 {
        let mut shards = intact.clone();
        shards[lost] = None;
        assert_eq!(xor_recover(&shards), Some(encoded.clone()));
        shards[(lost + 1) % 4] = None;
        assert!(xor_recover(&shards).is_none());
    }
}

#[test]
fn xor_boundaries() {
    assert!(xor_parity(&[]).is_none());
    assert!(xor_parity(&[vec![1], vec![2, 3]]).is_none());
    assert_eq!(xor_parity(&[vec![], vec![]]), Some(vec![]));
    assert_eq!(xor_parity(&[vec![7, 9]]), Some(vec![7, 9]));
    assert!(xor_recover(&[]).is_none());
    assert!(xor_recover(&[None]).is_none());
    assert!(xor_recover(&[Some(vec![1])]).is_none());
    assert!(xor_recover(&[Some(vec![1]), Some(vec![2, 3]), None]).is_none());
    assert_eq!(
        xor_recover(&[Some(vec![]), None]),
        Some(vec![vec![], vec![]])
    );
    assert_eq!(
        xor_recover(&[None, Some(vec![7, 9])]),
        Some(vec![vec![7, 9], vec![7, 9]])
    );
}
