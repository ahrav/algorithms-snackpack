//! Independent subset and certificate checks.
use topic_087::{Edge, METHODS, certify, exhaustive, forest};
fn check(n: usize, e: &[Edge]) {
    let best = exhaustive(n, e).unwrap();
    let mut first = None;
    for method in METHODS {
        let mut ids = forest(n, e, method).unwrap();
        assert_eq!(certify(n, e, &ids), Some(best), "{method:?} {e:?} {ids:?}");
        ids.sort_unstable();
        assert_eq!(first.get_or_insert_with(|| ids.clone()), &ids);
    }
}

#[test]
fn all_four_vertex_graphs() {
    for mut code in 0..4096 {
        let mut e = Vec::new();
        for a in 0..4 {
            for b in a + 1..4 {
                let k = code % 4;
                if k > 0 {
                    e.push((a, b, k - 2));
                }
                code /= 4;
            }
        }
        check(4, &e);
    }
}
#[test]
fn multigraphs_and_boundaries() {
    check(0, &[]);
    check(5, &[]);
    check(
        6,
        &[
            (1, 1, i64::MIN),
            (2, 1, -5),
            (1, 2, -5),
            (2, 0, -2),
            (0, 1, -3),
            (3, 4, 8),
        ],
    );
    for w in [i64::MIN, i64::MAX] {
        let e = [(0, 1, w), (1, 2, w), (2, 0, w)];
        check(3, &e);
        for m in METHODS {
            let mut ids = forest(3, &e, m).unwrap();
            ids.sort_unstable();
            assert_eq!(ids, [0, 1]);
        }
        assert_eq!(certify(3, &e, &[1, 2]), Some(2 * i128::from(w)));
    }
    for m in METHODS {
        assert_eq!(forest(2, &[(1, 0, 0), (2, 0, 0), (0, 4, 1)], m), Err(1));
        assert_eq!(
            forest(3, &[(0, 1, 2), (1, 0, 1), (0, 1, 1)], m),
            Ok(vec![1])
        );
    }
    assert_eq!(exhaustive(1, &[(0, 0, 1); 17]), None);
    assert_eq!(exhaustive(0, &[(0, 0, 0)]), None);
}
#[test]
fn reject_bad_certificates() {
    let e = [(0, 1, -5), (1, 2, -2), (0, 2, -3), (2, 2, -8)];
    for ids in [
        &[0, 1][..],
        &[0],
        &[0, 1, 2],
        &[0, 0, 2],
        &[0, 2, 3],
        &[0, 4],
    ] {
        assert_eq!(certify(4, &e, ids), None);
    }
    assert_eq!(certify(4, &e, &[2, 0]), Some(-8));
    assert_eq!(certify(2, &e, &[]), None);
}
