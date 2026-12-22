#![allow(
    clippy::many_single_char_names,
    reason = "Point labels and vectors match the geometric derivation"
)]
//! Check numeric decisions, topology, histories and rejection behavior.
use topic_085::{Error, Face, Method, OUTER, Point, build, center, incircle, valid};

const METHODS: [Method; 3] = [Method::Direct, Method::Cached, Method::Shuffled];
/// One interior site joined to all four outer edges.
const FAN: [Face; 4] = [[0, 1, 4], [1, 2, 4], [2, 3, 4], [3, 0, 4]];

#[test]
fn flip_and_dual() {
    let [a, b, c, d] = [(-3, 0), (0, -2), (3, 0), (0, 2)];
    assert_eq!(incircle([a, b, c], d), 120);
    assert_eq!(incircle([a, c, b], d), -120);
    assert_eq!(incircle([(-2, 0), b, (2, 0)], d), 0);
    // The denominator is four times the area 6. The centers are (0, 5/4) for
    // ABC and (-5/6, 0), (5/6, 0) after the flip.
    for ([p, q, r], want) in [
        ([a, b, c], [0, 30, 24]),
        ([a, b, d], [-20, 0, 24]),
        ([b, c, d], [20, 0, 24]),
    ] {
        assert_eq!(center([p, q, r]), Some(want));
        assert_eq!(center([p, r, q]), Some(want), "clockwise");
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
fn full_width_coordinates() {
    // A right triangle on three corners of the i16 box has legs of length l.
    // Its center O is (-1/2, -1/2), and twice its area is l^2. The incircle
    // value is l^2 * (l^2 / 2 - |d - O|^2). The fourth corner lies on the
    // circle, yet one of its three terms is -2 * l^4, below i64::MIN.
    let (min, max, l) = (i16::MIN, i16::MAX, 65_535_i128);
    let [a, b, c] = [(min, min), (max, min), (min, max)];
    for (d, want) in [
        ((max, max), 0),
        ((max - 1, max), l * l * (l - 1)),
        ((0, 0), l * l * (l * l - 1) / 2),
    ] {
        assert_eq!(incircle([a, b, c], d), want);
        assert_eq!(incircle([a, c, b], d), -want);
    }
    for tri in [[a, b, c], [a, c, b]] {
        assert_eq!(center(tri), Some([-l * l, -l * l, 2 * l * l]));
    }
}

#[test]
fn rejection_and_invalid_meshes() {
    for method in METHODS {
        for repeated in [[(0, 0), (0, 0), (1, 0)], [(0, 0), (1, 0), (0, 0)]] {
            assert_eq!(build(&repeated, method), Err(Error::Duplicate));
        }
        for bad in [
            (901, 0),
            (-901, 0),
            (0, 901),
            (0, -901),
            (i16::MIN, 0),
            (0, i16::MAX),
        ] {
            // The repeated pair comes first. Range still takes precedence.
            assert_eq!(build(&[(0, 0), (0, 0), bad], method), Err(Error::Range));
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

    // The fan is a correct mesh for each site below. Only the range differs.
    for (site, legal) in [
        ((900, 0), true),
        ((901, 0), false),
        ((-901, 0), false),
        ((0, 901), false),
        ((0, -901), false),
    ] {
        assert_eq!(valid(&[site], &FAN), legal, "{site:?}");
    }
    // A, the origin and C are collinear.
    assert!(!valid(
        &[(0, 0)],
        &[[0, 4, 2], [1, 2, 4], [2, 3, 4], [3, 0, 4]]
    ));
    // Each copy of the repeated site is used, and the face count is right.
    let twice = [FAN.as_slice(), &[[0, 1, 5], [1, 2, 5]]].concat();
    assert!(!valid(&[(0, 0), (0, 0)], &twice));
}

#[test]
fn overlapping_faces_fail_the_boundary_check() {
    // Six sites on x^2 + y^2 = 25, counterclockwise, as indices 4 through 9.
    // Every triangle among them has an empty open disk.
    let hexagon = [(5, 0), (3, 4), (-3, 4), (-5, 0), (-3, -4), (3, -4)];
    let built = build(&hexagon, Method::Direct).unwrap().faces;
    let (inner, around): (Vec<Face>, Vec<Face>) =
        built.into_iter().partition(|f| f.iter().all(|&i| i >= 4));
    assert_eq!(inner.len(), 4);
    let with = |four: [Face; 4]| [&around[..], &four].concat();
    let fan = [[4, 5, 6], [4, 6, 7], [4, 7, 8], [4, 8, 9]];
    assert!(valid(&hexagon, &with(fan)));
    // These use all six sites and twelve distinct directed edges, but 4-5 and
    // 5-6 are missing and the faces overlap.
    let overlapping = [[4, 6, 8], [5, 7, 9], [6, 7, 8], [8, 9, 4]];
    assert!(!valid(&hexagon, &with(overlapping)));
}

#[test]
fn ties_keep_the_existing_face() {
    // The first three sites in coordinate order form a face. The fourth lies
    // on its circle.
    let square = [(0, 0), (0, 1), (1, 0), (1, 1)];
    for method in [Method::Direct, Method::Cached] {
        let m = build(&square, method).unwrap();
        let first = |f: &Face| f.iter().all(|i| (4..=6).contains(i));
        assert!(m.faces.iter().any(first), "{method:?}");
    }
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
            let meshes = METHODS.map(|method| build(&p, method).unwrap());
            for (m, method) in meshes.iter().zip(METHODS) {
                assert_eq!(m.tests, p.len() as u64 * (p.len() as u64 + 1));
                assert!(valid(&p, &m.faces), "{p:?} {method:?}");
            }
            assert_eq!(meshes[0], meshes[1], "Direct and Cached on {p:?}");
            p.reverse();
        }
    }
}

#[test]
fn larger_shapes_match_recorded_counts() {
    // The line and grid of benches/paths.rs. The removed faces for Direct,
    // Cached and Shuffled come from measurements/counts.txt.
    let line = |n: i16| -> Vec<Point> { (0..n).map(|i| (i - 200, 0)).collect() };
    let grid = |n: i16, w: i16| -> Vec<Point> { (0..n).map(|i| (i % w, i / w)).collect() };
    for (p, tests, removed, faces) in [
        (line(64), 4160, [128, 128, 128], 130),
        (grid(64, 8), 4160, [282, 282, 170], 130),
        (line(512), 262_656, [1024, 1024, 1024], 1026),
        (grid(512, 22), 262_656, [6043, 6043, 1544], 1026),
    ] {
        let meshes = METHODS.map(|method| build(&p, method).unwrap());
        for (m, removed) in meshes.iter().zip(removed) {
            assert_eq!((m.tests, m.removed, m.faces.len()), (tests, removed, faces));
            assert!(valid(&p, &m.faces));
        }
        assert_eq!(meshes[0], meshes[1]);
        assert_eq!(meshes[2], build(&p, Method::Shuffled).unwrap());
    }
}
