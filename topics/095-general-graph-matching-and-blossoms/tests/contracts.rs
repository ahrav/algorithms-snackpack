//! Edge-subset checks and adversarial witnesses.
use topic_095::{Error, Matching, blossom, exhaustive};

type Edge = (usize, usize);
fn oracle(edges: &[Edge], used: u64) -> usize {
    let Some((&(u, v), rest)) = edges.split_first() else {
        return 0;
    };
    let skip = oracle(rest, used);
    let mask = (1 << u) | (1 << v);
    if used & mask == 0 {
        skip.max(1 + oracle(rest, used | mask))
    } else {
        skip
    }
}
fn check(n: usize, e: &[Edge], m: &Matching, want: usize) {
    let mut endpoints = 0;
    for v in 0..64 {
        if let Some(w) = m.partner(v) {
            assert!(v < n && w < n && v != w);
            assert_eq!(m.partner(w), Some(v));
            assert!(e.contains(&(v, w)) || e.contains(&(w, v)));
            endpoints += 1;
        }
    }
    assert_eq!(endpoints, 2 * want);
    assert_eq!(m.size, want);
}
fn compare(n: usize, e: &[Edge]) {
    let want = oracle(e, 0);
    check(n, e, &exhaustive(n, e).unwrap(), want);
    for seed in [true, false] {
        check(n, e, &blossom(n, e, seed).unwrap(), want);
    }
}
#[test]
fn all_simple_graphs_through_six() {
    let mut count = 0;
    for n in 0..=6 {
        let edges: Vec<_> = (0..n)
            .flat_map(|u| (u + 1..n).map(move |v| (u, v)))
            .collect();
        for bits in 0..1_usize << edges.len() {
            let subset: Vec<_> = edges
                .iter()
                .enumerate()
                .filter(|(i, _)| bits & (1 << i) != 0)
                .map(|(_, e)| *e)
                .collect();
            compare(n, &subset);
            count += 1;
        }
    }
    assert_eq!(count, 33868);
}
#[test]
fn lifts_two_cycles() {
    let mut e = [(1, 2), (3, 4), (0, 1), (0, 2), (1, 3), (1, 4), (3, 5)];
    let r = blossom(6, &e, true).unwrap();
    assert_eq!((r.shrinks, r.nested, r.calls), (2, 1, 1));
    check(6, &e, &r, 3);
    for _ in 0..7 {
        e.rotate_left(1);
        compare(6, &e);
    }
    e.reverse();
    compare(6, &e);
    compare(6, &e[1..]);
}
#[test]
fn sampled_larger_edge_orders() {
    let mut x = 95_u64;
    for n in 7..=12 {
        for _ in 0..256 {
            let mut next = || {
                x = x.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
                usize::from(x.to_be_bytes()[0]) % n
            };
            let mut e = Vec::new();
            for _ in 0..16 {
                let (a, b) = (next(), next());
                if a != b {
                    e.push((a, b));
                }
            }
            compare(n, &e);
        }
    }
}
#[test]
fn high_bit_repeats_and_singletons() {
    compare(64, &[(0, 63), (63, 0), (0, 63), (2, 3), (3, 4), (4, 2)]);
    for seed in [true, false] {
        let e: Vec<_> = (0..64)
            .flat_map(|a| (a + 1..64).map(move |b| (a, b)))
            .collect();
        let m = blossom(64, &e, seed).unwrap();
        check(64, &e, &m, 32);
        assert_eq!(m.partner(64), None);
    }
}
#[test]
fn invalid_edges() {
    for (n, e, err) in [
        (65, vec![], Error::TooLarge),
        (0, vec![(0, 0)], Error::Endpoint(0)),
        (64, vec![(1, 2), (64, 0)], Error::Endpoint(1)),
        (3, vec![(0, 1), (2, 2), (3, 4)], Error::Loop(1)),
    ] {
        assert_eq!(exhaustive(n, &e), Err(err));
        for seed in [true, false] {
            assert_eq!(blossom(n, &e, seed), Err(err));
        }
    }
}
