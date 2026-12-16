//! Independent parse enumeration, decoder boundaries, and round trips.
use topic_080_lempel_ziv::{MAX_MATCH, Parser, WINDOW, decode, encode};

const PARSERS: [Parser; 4] = [
    Parser::Greedy,
    Parser::Lazy,
    Parser::Optimal,
    Parser::Chain4,
];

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

// The same recurrence filled from the end, for blocks too long to enumerate.
fn table_oracle(s: &[u8]) -> usize {
    let mut costs = vec![0; s.len() + 1];
    for i in (0..s.len()).rev() {
        costs[i] = 2 + costs[i + 1];
        for start in i.saturating_sub(64)..i {
            let d = i - start;
            for l in 3..=32.min(s.len() - i) {
                if (0..l).all(|k| s[i + k] == s[start + k % d]) {
                    costs[i] = costs[i].min(4 + costs[i + l]);
                }
            }
        }
    }
    costs[0]
}

fn literals(bytes: impl IntoIterator<Item = u8>) -> Vec<u8> {
    bytes.into_iter().flat_map(|b| [0, b]).collect()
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
            assert_eq!(table_oracle(&s), expected);
            for p in PARSERS {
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
    // README table: four literals, Copy(4,3), Copy(1,3); or five literals, Copy(1,5).
    let mut greedy = literals(*b"aaab");
    greedy.extend_from_slice(&[1, 4, 0, 3, 1, 1, 0, 3]);
    let mut lazy = literals(*b"aaaba");
    lazy.extend_from_slice(&[1, 1, 0, 5]);
    for (p, expected) in PARSERS.into_iter().zip([&greedy, &lazy, &lazy, &greedy]) {
        let e = encode(s, p);
        assert_eq!(&e.bytes, expected, "{p:?}");
        assert_eq!(decode(&e.bytes, s.len()), Ok(s.to_vec()), "{p:?}");
    }
    assert_eq!((greedy.len(), lazy.len()), (16, 14));
    assert_eq!(decode(&[0, b'a', 1, 1, 0, 5], 6), Ok(b"aaaaaa".to_vec()));
}

#[test]
fn lazy_defers_for_a_gain_above_one_byte() {
    // "abc" matches three bytes at position 9 and "bcde" four at position 10: copy now.
    let s = b"abcXbcdeYabcde";
    let mut expected = literals(s[..9].iter().copied());
    expected.extend_from_slice(&[1, 9, 0, 3, 0, b'd', 0, b'e']);
    assert_eq!(encode(s, Parser::Lazy).bytes, expected);
    // "abc" matches three bytes at position 10 and "bcdef" five at position 11: defer.
    let s = b"abcXbcdefYabcdef";
    let mut expected = literals(s[..11].iter().copied());
    expected.extend_from_slice(&[1, 7, 0, 5]);
    assert_eq!(encode(s, Parser::Lazy).bytes, expected);
}

#[test]
fn malformed_and_exact_boundaries() {
    let sixty_five = literals(0..65);
    let mut past_window = sixty_five.clone();
    past_window.extend_from_slice(&[1, 65, 0, 3]);
    for (x, cap, error) in [
        (&[0][..], 100, "truncated literal"),
        (&[1], 100, "truncated copy"),
        (&[1, 1, 0], 100, "truncated copy"),
        (&[0, 97, 1, 1, 0], 100, "truncated copy"),
        (&[2], 100, "unknown tag"),
        (&[1, 0, 0, 3], 100, "invalid copy"),
        (&[1, 1, 0, 3], 100, "invalid copy"),
        (&[0, 97, 1, 1, 0, 2], 100, "invalid copy"),
        (&[0, 97, 1, 1, 0, 33], 100, "invalid copy"),
        // Distance 65 exceeds both the one-byte history and the window.
        (&[0, 97, 1, 65, 0, 3], 100, "invalid copy"),
        // Distance 2 is inside the window and exceeds the one-byte history.
        (&[0, 97, 1, 2, 0, 3], 100, "invalid copy"),
        // Distance 65 is inside the 65-byte history and exceeds the window.
        (&past_window, 100, "invalid copy"),
        // The high distance byte counts: 1 + 256 * 1 = 257.
        (&[0, 97, 1, 1, 1, 3], 100, "invalid copy"),
        (&[0, 97, 1, 1, 0, 32], 32, "output cap"),
        (&[0, 97], 0, "output cap"),
        (&[0, 97, 0, 98], 1, "output cap"),
    ] {
        assert_eq!(decode(x, cap), Err(error), "{x:?} cap {cap}");
    }
    assert_eq!(decode(&[0, 97, 1, 1, 0, 32], 33), Ok(vec![97; 33]));
    assert_eq!(decode(&[], 0), Ok(vec![]));
    let mut x = literals(0..64);
    x.extend_from_slice(&[1, 64, 0, 3]);
    let y = decode(&x, 67).unwrap();
    assert_eq!(&y[64..], &[0, 1, 2]);
}

#[test]
fn encoder_window_and_length_limits() {
    // Bytes 1,2,3 recur after a gap of distinct bytes. Distance 64 is the last legal one.
    for (gap, tail) in [(61u8, &[1, 64, 0, 3][..]), (62, &[0, 1, 0, 2, 0, 3])] {
        let mut s = vec![1, 2, 3];
        s.extend(10..10 + gap);
        s.extend_from_slice(&[1, 2, 3]);
        let mut expected = literals(s[..s.len() - 3].iter().copied());
        expected.extend_from_slice(tail);
        for p in PARSERS {
            let e = encode(&s, p);
            assert_eq!(e.bytes, expected, "{p:?} gap {gap}");
            assert_eq!(decode(&e.bytes, s.len()), Ok(s.clone()), "{p:?} gap {gap}");
        }
    }
    // One copy holds at most 32 bytes. Greedy, lazy and chain4 emit the tail shown;
    // optimal reaches the same cost and may place the literal first.
    for (n, tail) in [
        (33usize, &[][..]),
        (34, &[0, 97]),
        (35, &[0, 97, 0, 97]),
        (36, &[1, 1, 0, 3]),
    ] {
        let s = vec![b'a'; n];
        let mut expected = vec![0, 97, 1, 1, 0, 32];
        expected.extend_from_slice(tail);
        for p in PARSERS {
            let e = encode(&s, p);
            if matches!(p, Parser::Optimal) {
                assert_eq!(e.bytes.len(), expected.len(), "{p:?} run {n}");
            } else {
                assert_eq!(e.bytes, expected, "{p:?} run {n}");
            }
            assert_eq!(decode(&e.bytes, n), Ok(s.clone()), "{p:?} run {n}");
        }
    }
}

#[test]
fn search_counters_and_chain_limits() {
    // The 32-byte run of measurements/results.csv: probes and comparisons per parser.
    let run = [b'a'; 32];
    for (p, probes, comparisons) in [
        (Parser::Greedy, 1, 31),
        (Parser::Lazy, 3, 91),
        (Parser::Optimal, 496, 5456),
        (Parser::Chain4, 1, 31),
    ] {
        let e = encode(&run, p);
        assert_eq!((e.probes, e.comparisons), (probes, comparisons), "{p:?}");
    }
    // Five earlier "abc" precede the last one; only the oldest continues with 'd'.
    // Four chain probes stop before it. The full window reaches it.
    let s = b"abcdabc1abc2abc3abc4abcd";
    let chain = encode(s, Parser::Chain4);
    assert_eq!(
        &chain.bytes[chain.bytes.len() - 6..],
        &[1, 4, 0, 3, 0, b'd']
    );
    assert_eq!(chain.probes, 1 + 2 + 3 + 4 + 4);
    let greedy = encode(s, Parser::Greedy);
    assert_eq!(&greedy.bytes[greedy.bytes.len() - 4..], &[1, 20, 0, 4]);
    assert_eq!((chain.bytes.len(), greedy.bytes.len()), (38, 36));
    assert_eq!(decode(&chain.bytes, s.len()), Ok(s.to_vec()));
    // [7,0,251] and [7,1,0] share a hash bucket and differ in bytes. The collision
    // costs one probe and two comparisons and yields literals.
    let s = [7, 0, 251, 7, 1, 0];
    let chain = encode(&s, Parser::Chain4);
    assert_eq!(chain.bytes, literals(s));
    assert_eq!((chain.probes, chain.comparisons), (1, 2));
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
            let opt = table_oracle(&s);
            for p in PARSERS {
                let e = encode(&s, p);
                assert!(e.bytes.len() >= opt);
                if matches!(p, Parser::Optimal) {
                    assert_eq!(e.bytes.len(), opt);
                }
                assert_eq!(decode(&e.bytes, n), Ok(s.clone()));
                // README cost bounds: probes per visited position and comparisons per probe.
                let (probes, comparisons) = match p {
                    Parser::Greedy => (n * WINDOW, 3 * n * WINDOW),
                    Parser::Lazy => (2 * n * WINDOW, 2 * n * WINDOW * MAX_MATCH),
                    Parser::Optimal => (n * WINDOW, n * WINDOW * MAX_MATCH),
                    Parser::Chain4 => (4 * n, 12 * n),
                };
                assert!(e.probes <= probes, "{p:?} {n} {alphabet}");
                assert!(e.comparisons <= comparisons, "{p:?} {n} {alphabet}");
            }
        }
    }
}
