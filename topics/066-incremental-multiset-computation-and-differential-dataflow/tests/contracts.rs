//! Compare batch results with enumerated physical row pairs.

use incremental_multiset::{JoinCount, Method, Update, compact_scalar, is_complete};

const METHODS: [Method; 3] = [Method::Rebuild, Method::Raw, Method::Consolidated];

fn literal_join(left: &[usize], right: &[usize]) -> i64 {
    left.iter()
        .flat_map(|a| right.iter().map(move |b| (a, b)))
        .filter(|(a, b)| a == b)
        .count()
        .try_into()
        .unwrap()
}

#[test]
fn simultaneous_updates_exhaust_small_bags() {
    for before_l in 0..=4 {
        for before_r in 0..=4 {
            for after_l in 0..=4 {
                for after_r in 0..=4 {
                    let batch = [
                        Update {
                            key: 0,
                            left: -5,
                            right: 0,
                        },
                        Update {
                            key: 1,
                            left: 0,
                            right: 1,
                        },
                        Update {
                            key: 0,
                            left: 5 + after_l - before_l,
                            right: after_r - before_r,
                        },
                        Update {
                            key: 1,
                            left: 0,
                            right: -1,
                        },
                    ];
                    let mut left = vec![0; after_l.try_into().unwrap()];
                    left.push(1);
                    let mut right = vec![0; after_r.try_into().unwrap()];
                    right.extend([1, 1]);
                    let expected = literal_join(&left, &right);
                    for method in METHODS {
                        for records in [batch.to_vec(), batch.into_iter().rev().collect()] {
                            let mut join =
                                JoinCount::new(vec![[before_l, before_r], [1, 2]], records.len());
                            assert_eq!(join.apply(method, &records), expected);
                            assert_eq!(join.apply(method, &[]), expected);
                            assert_eq!(
                                join.apply(
                                    method,
                                    &[Update {
                                        key: 0,
                                        left: 1,
                                        right: 1
                                    }]
                                ),
                                literal_join(
                                    &[left.as_slice(), &[0]].concat(),
                                    &[right.as_slice(), &[0]].concat()
                                )
                            );
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn frontier_observes_equality_and_incomparable_times() {
    let frontier = [(1, 3), (2, 0)];
    assert!(is_complete(&frontier, (1, 2)));
    assert!(!is_complete(&frontier, (1, 3)));
    assert!(!is_complete(&frontier, (2, 1)));
    assert!(!is_complete(&frontier, (3, 3)));
    assert!(is_complete(&[], (0, 0)));
}

#[test]
fn scalar_compaction_preserves_only_declared_history() {
    let updates = [
        (0, 0, 2),
        (0, 1, 2),
        (1, 0, 1),
        (1, 2, -1),
        (0, 4, -1),
        (0, 4, 1),
    ];
    let compacted = compact_scalar(&updates, 2);
    assert_eq!(compacted.len(), 1);
    assert_eq!(compacted.get(&(0, 2)), Some(&4));
    for key in 0..2 {
        for t in 2..=5 {
            let before: i64 = updates
                .iter()
                .filter(|&&(k, time, _)| k == key && time <= t)
                .map(|&(_, _, weight)| weight)
                .sum();
            let after: i64 = compacted
                .iter()
                .filter(|&(&(k, time), _)| k == key && time <= t)
                .map(|(_, weight)| *weight)
                .sum();
            assert_eq!(before, after);
        }
    }
    assert!(compacted.keys().all(|&(_, time)| time >= 2));
}
