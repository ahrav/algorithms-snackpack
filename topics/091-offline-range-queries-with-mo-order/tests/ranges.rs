//! Exhaustive small transitions and larger differential checks.
use Plan::{Alternate, Classic, Input, Latest, Scan, Snake};
use topic_091::{Batch, Invalid, Plan};

fn compare(a: &[usize], k: usize, requests: &[(usize, usize)]) {
    let batch = Batch::new(a, k, requests).unwrap();
    let want = batch.oracle();
    for plan in [Scan, Input, Classic, Alternate, Snake, Latest] {
        assert_eq!(batch.solve(plan), want, "{plan:?} {requests:?}");
        assert_eq!(batch.profile(plan).0, want);
    }
}

#[test]
fn boundaries_and_precedence() {
    compare(&[], 0, &[]);
    compare(&[], 0, &[(0, 0), (0, 0)]);
    compare(&[2, 2], 3, &[]);
    assert_eq!(
        Batch::new(&[0, 3], 3, &[(1, 0)]).err(),
        Some(Invalid::Value(1))
    );
    assert_eq!(
        Batch::new(&[0], 1, &[(1, 1), (1, 0)]).err(),
        Some(Invalid::Range(1))
    );
    assert_eq!(
        Batch::new(&[0], 1, &[(0, 2)]).err(),
        Some(Invalid::Range(0))
    );
}

#[test]
fn every_pair_on_binary_arrays() {
    for len in 0..=6 {
        let ranges: Vec<_> = (0..=len)
            .flat_map(|l| (l..=len).map(move |r| (l, r)))
            .collect();
        for bits in 0..1usize << len {
            let ids: Vec<_> = (0..len).map(|i| (bits >> i) & 1).collect();
            for &x in &ranges {
                for &y in &ranges {
                    compare(&ids, 2, &[x, y]);
                }
            }
        }
    }
}

#[test]
fn order_and_repeated_boundaries() {
    let ids = [0, 1, 0, 2, 1, 3, 3, 0];
    let requests = [(5, 7), (0, 4), (4, 8), (2, 6)];
    let batch = Batch::new(&ids, 4, &requests).unwrap();
    assert_eq!(batch.oracle(), [1, 3, 3, 4]);
    assert_eq!(batch.profile(Input).1.visits, 32);
    assert_eq!(batch.profile(Snake).1.visits, 14);
    assert_eq!(batch.profile(Snake).1.width, 4);
    assert_eq!(batch.profile(Scan).1.visits, 14);
    compare(&ids, 4, &requests);
    compare(
        &ids,
        4,
        &[
            (7, 8),
            (0, 1),
            (5, 5),
            (0, 8),
            (5, 7),
            (5, 7),
            (8, 8),
            (1, 2),
        ],
    );
}

#[test]
fn histories_and_prefixes() {
    let ids: Vec<_> = (0..97).map(|i| (i * i + 3 * i) % 17).collect();
    let mut requests = Vec::new();
    for i in 0..160 {
        let l = (i * 37) % 98;
        let r = (i * i + 47) % 98;
        requests.push((l.min(r), l.max(r)));
        compare(&ids, 17, &requests);
    }
}
