//! Independent parse enumeration, decoder boundaries, and round trips.
use topic_080_lempel_ziv::{Parser, decode, encode};

// Independent recursive enumeration. Compare bytes with a periodic source pattern.
fn oracle(s: &[u8], i: usize) -> usize {
    if i == s.len() {
        return 0;
    }
    let mut cost = 2 + oracle(s, i + 1);
    for start in i.saturating_sub(64)..i {
        let d = i - start;
        for l in 3..=32.min(s.len() - i) {
            if (0..l).all(|k| s[i + k] == s[start + k % d]) {
                cost = cost.min(4 + oracle(s, i + l));
            }
        }
    }
    cost
}

#[test]
fn exhaustive_binary_and_ternary_costs() {
    for n in 0..=8u32 {
        for mut bits in 0..3usize.pow(n) {
            let mut s = vec![0; usize::try_from(n).unwrap()];
            for b in &mut s {
                *b = u8::try_from(bits % 3).unwrap();
                bits /= 3;
            }
            let expected = oracle(&s, 0);
            for p in [
                Parser::Greedy,
                Parser::Lazy,
                Parser::Optimal,
                Parser::Chain4,
            ] {
                let e = encode(&s, p);
                assert_eq!(decode(&e.bytes, s.len()), Ok(s.clone()));
                assert!(e.bytes.len() >= expected);
                if matches!(p, Parser::Optimal) {
                    assert_eq!(e.bytes.len(), expected);
                }
            }
        }
    }
}

#[test]
fn running_example_and_overlap() {
    let s = b"aaabaaaaaa";
    assert_eq!(encode(s, Parser::Greedy).bytes.len(), 16);
    assert_eq!(encode(s, Parser::Lazy).bytes.len(), 14);
    assert_eq!(encode(s, Parser::Optimal).bytes.len(), 14);
    assert_eq!(decode(&[0, b'a', 1, 1, 0, 5], 6), Ok(b"aaaaaa".to_vec()));
}

#[test]
fn malformed_and_exact_boundaries() {
    for x in [
        &[0][..],
        &[1][..],
        &[1, 1, 0][..],
        &[2][..],
        &[1, 0, 0, 3][..],
        &[1, 1, 0, 3][..],
        &[0, 97, 1, 1, 0, 2][..],
        &[0, 97, 1, 1, 0, 33][..],
        &[0, 97, 1, 65, 0, 3][..],
    ] {
        assert!(decode(x, 100).is_err());
    }
    assert!(decode(&[0, 97, 1, 1, 0, 32], 32).is_err());
    assert_eq!(decode(&[0, 97, 1, 1, 0, 32], 33), Ok(vec![97; 33]));
    assert_eq!(decode(&[], 0), Ok(vec![]));
    assert!(decode(&[0, 97], 0).is_err());
    let mut x = Vec::new();
    for b in 0..64u8 {
        x.extend_from_slice(&[0, b]);
    }
    x.extend_from_slice(&[1, 64, 0, 3]);
    let y = decode(&x, 67).unwrap();
    assert_eq!(&y[64..], &[0, 1, 2]);
}

#[test]
fn seeded_long_and_window_expiry() {
    let mut state = 99u64;
    for n in [1, 2, 3, 31, 32, 33, 63, 64, 65, 128, 512] {
        for alphabet in [1, 2, 7, 256] {
            let s: Vec<u8> = (0..n)
                .map(|_| {
                    state ^= state << 13;
                    state ^= state >> 7;
                    state ^= state << 17;
                    u8::try_from(state % alphabet).unwrap()
                })
                .collect();
            let opt = encode(&s, Parser::Optimal).bytes.len();
            for p in [Parser::Greedy, Parser::Lazy, Parser::Chain4] {
                let e = encode(&s, p);
                assert!(e.bytes.len() >= opt);
                assert_eq!(decode(&e.bytes, n), Ok(s.clone()));
            }
        }
    }
}
