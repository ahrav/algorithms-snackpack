//! Exact cuts, generated multigraphs and failures a scalar answer hides.
use topic_092::{Edge, Error, Method, minimum_cut, profile, solve, verify};

const METHODS: [Method; 2] = [Method::EdmondsKarp, Method::Dinic];

fn check(n: usize, edges: &[Edge]) {
    let expected = minimum_cut(n, edges).unwrap();
    for m in METHODS {
        let s = solve(n, edges, m).unwrap();
        assert_eq!(s.value, expected, "{edges:?}");
        assert!(verify(n, edges, &s), "{s:?} {edges:?}");
        assert_eq!(profile(n, edges, m).unwrap().0, s);
    }
}

#[test]
fn every_binary_four_vertex_digraph() {
    let all: Vec<_> = (0..4)
        .flat_map(|a| (0..4).filter(move |&b| b != a).map(move |b| (a, b, 1)))
        .collect();
    for mask in 0u32..4096 {
        let g: Vec<_> = all
            .iter()
            .enumerate()
            .filter_map(|(i, &e)| (mask >> i & 1 == 1).then_some(e))
            .collect();
        check(4, &g);
    }
}

#[test]
fn weighted_multigraphs_in_both_orders() {
    let mut x = 92usize;
    let mut draw = || {
        x = x.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        x >> 9
    };
    for n in 2..=10 {
        for _ in 0..80 {
            let mut g: Vec<_> = (0..3 * n)
                .map(|_| (draw() % n, draw() % n, (draw() % 8) as u64))
                .collect();
            check(n, &g);
            g.reverse();
            check(n, &g);
        }
    }
}

#[test]
fn one_capacity_separates_a_blocked_layer_from_a_cut() {
    for cap in [0, 1] {
        let e = [
            (0, 1, 1),
            (0, 2, 1),
            (1, 3, 1),
            (1, 4, cap),
            (2, 3, 1),
            (3, 5, 1),
            (4, 5, 1),
        ];
        check(6, &e);
        for m in METHODS {
            let (s, w) = profile(6, &e, m).unwrap();
            assert_eq!(w.reversals, usize::try_from(cap).unwrap());
            assert_eq!(s.flow, [1, cap, 1 - cap, cap, cap, 1, cap]);
            assert_eq!(s.side, [true, cap == 0, cap == 0, cap == 0, false, false]);
            assert_eq!(w.searches, if cap == 0 { 2 } else { 3 });
        }
    }
}

#[test]
fn blocking_reuses_prefix_and_search() {
    let g = [(0, 1, 3), (1, 2, 1), (1, 3, 2), (2, 4, 1), (3, 4, 2)];
    check(5, &g);
    for m in METHODS {
        let (_, w) = profile(5, &g, m).unwrap();
        assert_eq!(w.pushes, 2);
        assert_eq!(w.searches, if m == Method::Dinic { 2 } else { 3 });
    }
}

#[test]
fn opposite_parallel_loops_and_wide_total() {
    let edges = [
        (0, 1, u64::MAX),
        (1, 0, 5),
        (0, 1, u64::MAX),
        (0, 0, 9),
        (0, 1, 0),
    ];
    check(2, &edges);
    for m in METHODS {
        let s = solve(2, &edges, m).unwrap();
        assert_eq!(s.value, 2 * u128::from(u64::MAX));
        assert_eq!(s.flow, [u64::MAX, 0, u64::MAX, 0, 0]);
    }
}

#[test]
fn forged_witnesses_fail() {
    let edges = [(0, 1, 2), (1, 2, 1), (2, 3, 1)];
    let s = solve(4, &edges, Method::Dinic).unwrap();
    assert!(verify(4, &edges, &s));
    for f in [vec![1, 0, 1], vec![1, 2, 1], vec![1, 1]] {
        let mut bad = s.clone();
        bad.flow = f;
        assert!(!verify(4, &edges, &bad));
    }
    let mut bad = s.clone();
    bad.side[2] = true; // An equal cut, but the exact reachable set excludes 2.
    assert!(!verify(4, &edges, &bad));
    bad = s;
    bad.value = 0;
    assert!(!verify(4, &edges, &bad));
}

#[test]
fn invalid_graphs_and_oracle_limit() {
    for m in METHODS {
        for n in 0..2 {
            assert_eq!(solve(n, &[], m), Err(Error::Terminals));
        }
        for e in [(2, 0, 1), (1, 2, 0)] {
            assert_eq!(solve(2, &[(0, 1, 1), e], m), Err(Error::Endpoint(1)));
        }
    }
    assert_eq!(minimum_cut(1, &[]), None);
    assert_eq!(minimum_cut(2, &[(2, 0, 1)]), None);
    assert_eq!(minimum_cut(20, &[]), Some(0));
    assert_eq!(minimum_cut(21, &[]), None);
}

#[test]
fn long_chain_needs_no_recursion() {
    let g: Vec<_> = (0..50_000).map(|i| (i, i + 1, 17)).collect();
    for m in METHODS {
        let s = solve(50_001, &g, m).unwrap();
        assert_eq!(s.value, 17);
        assert!(verify(50_001, &g, &s));
    }
}
