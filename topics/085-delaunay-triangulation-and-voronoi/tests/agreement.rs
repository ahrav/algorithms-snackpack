#![allow(
    clippy::many_single_char_names,
    reason = "Point labels and vectors match the geometric derivation"
)]
//! Check numeric decisions, topology, histories and rejection behavior.
use topic_085::{Error, Method, OUTER, build, center, incircle, valid};

const METHODS: [Method; 3] = [Method::Direct, Method::Cached, Method::Shuffled];

#[test]
fn flip_and_dual() {
    let [a, b, c, d] = [(-3, 0), (0, -2), (3, 0), (0, 2)];
    assert_eq!(incircle([a, b, c], d), 120);
    assert_eq!(incircle([a, c, b], d), -120);
    assert_eq!(incircle([(-2, 0), b, (2, 0)], d), 0);
    for (tri, sign) in [([a, b, d], -1), ([b, c, d], 1)] {
        let [x, y, q] = center(tri).unwrap();
        assert_eq!((6 * x, y), (sign * 5 * q, 0));
    }
    assert_eq!(center([a, (0, 0), c]), None);
    let m = build(&[], Method::Direct).unwrap();
    assert_eq!(m.faces, [[0, 1, 3], [1, 2, 3]]);
    assert!(valid(&[], &m.faces));
    assert!(!valid(&[], &[[0, 1, 2], [0, 2, 3]]));
    assert_eq!(
        incircle([OUTER[0], OUTER[1], OUTER[2]], OUTER[3]),
        120_000_000_000_000
    );
}

#[test]
fn rejection_and_invalid_meshes() {
    for method in METHODS {
        assert_eq!(build(&[(0, 0), (0, 0)], method), Err(Error::Duplicate));
        for bad in [(901, 0), (0, -901), (i16::MIN, 0)] {
            assert_eq!(build(&[bad, bad], method), Err(Error::Range));
        }
        assert!(valid(
            &[(-900, 900), (900, -900)],
            &build(&[(-900, 900), (900, -900)], method).unwrap().faces
        ));
    }
    for bad in [
        [[0, 1, 3], [0, 1, 3]],
        [[0, 3, 1], [1, 2, 3]],
        [[0, 1, 4], [1, 2, 3]],
    ] {
        assert!(!valid(&[], &bad));
    }
    assert!(!valid(&[], &[[0, 1, 3]]));
}

#[test]
fn edge_split() {
    for method in METHODS {
        let m = build(&[(0, 0)], method).unwrap();
        assert_eq!((m.tests, m.removed, m.faces.len()), (2, 2, 4));
        assert!(valid(&[(0, 0)], &m.faces));
        assert!(m.faces.iter().all(|t| t.contains(&4)));
    }
}

#[test]
fn every_grid_subset() {
    let grid: Vec<_> = (-1..=1)
        .flat_map(|x| (-1..=1).map(move |y| (x, y)))
        .collect();
    for mask in 0..512 {
        let mut p: Vec<_> = grid
            .iter()
            .enumerate()
            .filter_map(|(i, &x)| (mask & (1 << i) != 0).then_some(x))
            .collect();
        for _ in 0..2 {
            for method in METHODS {
                let m = build(&p, method).unwrap();
                assert_eq!(m.tests, p.len() as u64 * (p.len() as u64 + 1));
                assert!(valid(&p, &m.faces), "{p:?} {method:?}");
            }
            p.reverse();
        }
    }
}
