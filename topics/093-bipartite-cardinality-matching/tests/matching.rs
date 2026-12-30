//! Contract checks against cover enumeration and direct assignment search.
use topic_093::{FREE, Method, Solution, minimum_cover, profile, solve, verify};

const BOTH: [Method; 2] = [Method::Single, Method::Layered];

fn best(rows: &[Vec<usize>], used: u32) -> usize {
    let Some((row, rest)) = rows.split_first() else {
        return 0;
    };
    let mut n = best(rest, used);
    for &v in row {
        if used & (1 << v) == 0 {
            n = n.max(1 + best(rest, used | (1 << v)));
        }
    }
    n
}

fn check(rows: &[Vec<usize>], r: usize) {
    let n = best(rows, 0);
    assert_eq!(minimum_cover(rows, r), Some(n));
    for method in BOTH {
        let s = solve(rows, r, method).unwrap();
        assert!(verify(rows, r, &s));
        assert_eq!(s.slots.iter().filter(|&&v| v != FREE).count(), n);
        assert_eq!(profile(rows, r, method).unwrap().0, s);
    }
}

#[test]
fn all_rectangles_through_four_by_four() {
    for l in 0..=4 {
        for r in 0..=4 {
            for mask in 0..1u32 << (l * r) {
                let rows: Vec<_> = (0..l)
                    .map(|i| (0..r).filter(|&j| mask & (1 << (i * r + j)) != 0).collect())
                    .collect();
                check(&rows, r);
            }
        }
    }
}

#[test]
fn two_shortest_repairs_share_a_phase() {
    let rows = [vec![0, 1], vec![0], vec![2, 3], vec![2], vec![4], vec![4]];
    let (s, counts) = profile(&rows, 5, Method::Layered).unwrap();
    assert_eq!((counts.rounds, counts.writes), (2, 7));
    assert_eq!(s.slots, [1, 0, 3, 2, 4, FREE]);
    assert_eq!(s.left, [true, true, true, true, false, false]);
    assert_eq!(s.right, [false, false, false, false, true]);
    check(&rows, 5);
}

#[test]
fn overlapping_paths_require_new_layers() {
    // A-X B-Y C-Z. D-X-A-P and E-X-A-P compete. E can later
    // reach Q through Y, B, Z and C.
    let rows = [vec![0, 3], vec![1, 2], vec![2, 4], vec![0], vec![0, 1]];
    check(&rows, 5);
    let (s, work) = profile(&rows, 5, Method::Layered).unwrap();
    assert_eq!(work.rounds, 3);
    assert_eq!(s.slots, [3, 2, 4, 0, 1]);
}

#[test]
fn duplicates_isolates_and_orders() {
    for rows in [
        [vec![0, 0, 1], vec![0], vec![]],
        [vec![1, 0, 0], vec![0, 0], vec![]],
    ] {
        check(&rows, 4);
    }
    check(&[vec![1, 0], vec![0, 1]], 2);
    check(&[vec![], vec![]], 0);
    check(&[], 4);
}

#[test]
fn invalid_ids_and_bounds() {
    for method in BOTH {
        assert_eq!(solve(&[vec![2]], 2, method), None);
        assert_eq!(profile(&[vec![FREE]], 0, method), None);
        assert_eq!(solve(&[], usize::MAX, method), None);
    }
    assert_eq!(minimum_cover(&[vec![1]], 1), None);
    assert_eq!(minimum_cover(&[], 17), None);
    assert_eq!(minimum_cover(&[], 16), Some(0));
    assert_eq!(minimum_cover(&[vec![]], usize::MAX), None);
}

#[test]
fn reject_false_certificates_even_at_equal_size() {
    let rows = [vec![0, 1], vec![0], vec![2], vec![2]];
    let s = Solution {
        slots: vec![1, 0, 2, FREE],
        left: vec![true, true, false, false],
        right: vec![false, false, true],
    };
    assert!(verify(&rows, 3, &s));
    let mut wrong = s.clone();
    wrong.left[2] = true;
    wrong.right[2] = false;
    assert!(!verify(&rows, 3, &wrong));
    let mut reused = s.clone();
    reused.slots[0] = 0;
    assert!(!verify(&rows, 3, &reused));
    let mut absent = s.clone();
    absent.slots.swap(0, 1);
    assert!(!verify(&rows, 3, &absent));
    let mut size = s.clone();
    size.slots[2] = FREE;
    assert!(!verify(&rows, 3, &size));
    let mut invalid = s.clone();
    invalid.slots[2] = 3;
    assert!(!verify(&rows, 3, &invalid));
    let mut bad = rows.clone();
    bad[0].push(3);
    assert!(!verify(&bad, 3, &s));
    for field in 0..3 {
        let mut short = s.clone();
        match field {
            0 => {
                short.slots.pop();
            }
            1 => {
                short.left.pop();
            }
            _ => {
                short.right.pop();
            }
        }
        assert!(!verify(&rows, 3, &short));
    }
}

#[test]
fn long_path_uses_explicit_storage() {
    let n = 50_000;
    let mut rows: Vec<_> = (0..n - 1).map(|i| vec![i, i + 1]).collect();
    rows.push(vec![0]);
    for method in BOTH {
        let (s, work) = profile(&rows, n, method).unwrap();
        assert_eq!(work.writes, 99_999);
        assert!(verify(&rows, n, &s));
        assert!(s.slots.iter().copied().eq((1..n).chain([0])));
    }
}
