//! Boundaries, exhaustive small domains and independent models.
use topic_083::{Point, area, filtered, hull, screen, walk, wide};
fn check(input: &[Point], want: &[Point]) {
    assert_eq!(walk(input), want);
    for turn in [wide, filtered, area] {
        assert_eq!(hull(input, turn), want, "{input:?}");
    }
}
#[test]
fn endpoints_duplicates_and_order() {
    check(&[], &[]);
    check(&[(1, 1); 4], &[(1, 1)]);
    check(&[(3, 4), (3, 2), (3, 3), (3, 4)], &[(3, 2), (3, 4)]);
    check(
        &[(1, 0), (1, 1), (2, 2), (0, 0), (0, 2), (2, 0), (0, 2)],
        &[(0, 0), (2, 0), (2, 2), (0, 2)],
    );
}
#[test]
fn unit_turn_survives_cancellation() {
    for k in 27..=30 {
        let n = 1 << k;
        let [a, b, c] = [(0, 0), (n, n - 1), (n + 1, n)];
        assert_eq!(screen([a, b, c]), None);
        assert!(filtered([a, b, c]).is_gt());
        assert!(filtered([a, c, b]).is_lt());
        assert!(filtered([a, b, b]).is_eq());
        check(&[c, b, b, a], &[a, b, c]);
    }
}
#[test]
fn full_width_turns() {
    let vals = [i32::MIN, -1, 0, 1, i32::MAX];
    let points: Vec<_> = vals.iter().flat_map(|&x| vals.map(|y| (x, y))).collect();
    for &a in &points {
        for &b in &points {
            for &c in &points {
                let t = [a, b, c];
                let exact = area(t);
                assert_eq!(filtered(t), exact);
                assert_eq!(wide(t), exact);
                if let Some(s) = screen(t) {
                    assert_eq!(s, exact);
                }
            }
        }
    }
    let (l, h) = (i32::MIN, i32::MAX);
    check(&points, &[(l, l), (h, l), (h, h), (l, h)]);
}
#[test]
fn all_grid_subsets_match_walk() {
    for mask in 0..512 {
        let mut points: Vec<_> = (0..9)
            .filter(|i| mask & (1 << i) != 0)
            .map(|i| (i % 3, i / 3))
            .collect();
        let expected = walk(&points);
        check(&points, &expected);
        points.reverse();
        points.extend_from_within(..);
        check(&points, &expected);
    }
}
