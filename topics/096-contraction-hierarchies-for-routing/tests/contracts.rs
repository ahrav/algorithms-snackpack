//! Compare every ordered query to an independent edge-list solver.
use topic_096::{Network, Road, oracle, verify};

fn check(n: usize, roads: &[Road], order: &[usize]) {
    let g = Network::new(n, roads, Some(order));
    let plain = Network::new(n, roads, None);
    for s in 0..n {
        for (t, want) in oracle(n, roads, s).into_iter().enumerate() {
            for net in [&g, &plain] {
                verify(roads, s, t, want, net.route(s, t).as_ref());
            }
        }
    }
}

#[test]
fn all_three_vertex_maps() {
    let pairs = [(0, 1), (1, 0), (1, 2), (2, 1), (0, 2), (2, 0)];
    for mut bits in 0..3_u32.pow(6) {
        let mut roads = vec![];
        for (u, v) in pairs {
            let digit = bits % 3;
            if digit > 0 {
                roads.push((u, v, digit - 1));
            }
            bits /= 3;
        }
        for order in [
            [0, 1, 2],
            [0, 2, 1],
            [1, 0, 2],
            [1, 2, 0],
            [2, 0, 1],
            [2, 1, 0],
        ] {
            check(3, &roads, &order);
        }
    }
}

#[test]
fn shuffled_multigraphs() {
    let mut seed = 96_u32;
    let mut draw = |k: usize| {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (seed as usize >> 8) % k
    };
    for i in 0..512 {
        let n = 4 + draw(11);
        let mut order: Vec<_> = (0..n).collect();
        for j in (1..n).rev() {
            order.swap(j, draw(j + 1));
        }
        let mut roads = Vec::new();
        for _ in 0..i % (n * n + 1) {
            roads.push((draw(n), draw(n), [0, 1, 2, 5, u32::MAX][draw(5)]));
        }
        check(n, &roads, &order);
    }
}

#[test]
fn nested_witness_and_first_meeting() {
    for (ch, want, ids) in [(4, 10, vec![0, 1, 2, 3]), (7, 12, vec![4, 6])] {
        let roads = [
            (0, 1, 2),
            (1, 2, 3),
            (2, 3, ch),
            (3, 4, 1),
            (0, 5, 5),
            (1, 5, 3),
            (5, 4, 7),
        ];
        let order = [1, 2, 0, 4, 5, 3];
        let g = Network::new(6, &roads, Some(&order));
        assert_eq!((g.shortcuts, g.pairs), (2, 3));
        let r = g.route(0, 4).unwrap();
        assert_eq!((r.cost, r.roads), (want, ids));
        assert!(g.route(4, 0).is_none());
        check(6, &roads, &order);
    }
}

#[test]
fn removed_vertex_cannot_witness_again() {
    let roads = [(0, 1, 1), (1, 3, 1), (0, 2, 1), (2, 3, 1)];
    let g = Network::new(4, &roads, Some(&[1, 2, 0, 3]));
    assert_eq!(g.shortcuts, 1);
    assert_eq!(g.route(0, 3).unwrap().roads, [2, 3]);
}

#[test]
fn original_ids_on_both_halves() {
    let roads = [
        (0, 1, 9),
        (0, 1, 2),
        (1, 2, u32::MAX),
        (2, 3, u32::MAX),
        (3, 4, 0),
    ];
    let order = [1, 3, 0, 4, 2];
    check(5, &roads, &order);
    let r = Network::new(5, &roads, Some(&order)).route(0, 4).unwrap();
    assert_eq!(r.roads, [1, 2, 3, 4]);
    assert_eq!(r.cost, 1_u64 << 33);
    check(0, &[], &[]);
}

#[test]
#[should_panic(expected = "invalid rank")]
fn repeated_rank() {
    let _ = Network::new(2, &[], Some(&[1, 1]));
}
#[test]
#[should_panic(expected = "order length")]
fn incomplete_order() {
    let _ = Network::new(2, &[], Some(&[1]));
}
#[test]
#[should_panic(expected = "road endpoint")]
fn bad_road() {
    let _ = Network::new(2, &[(0, 2, 1)], None);
}
#[test]
#[should_panic(expected = "query endpoint")]
fn bad_query() {
    let _ = Network::new(2, &[], None).route(2, 0);
}
