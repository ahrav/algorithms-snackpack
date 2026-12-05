//! Differential tests against the direct sort and scan reference models.

use wavelet_trees_and_matrices::{Index, Kind, reference};

fn check(values: &[u32], alphabet: u32) {
    for kind in [Kind::Tree, Kind::Matrix] {
        let index = Index::new(values, alphabet, kind).unwrap();
        for right in 0..=values.len() {
            for value in 0..=alphabet + 1 {
                assert_eq!(
                    index.rank(value, right),
                    reference::rank(values, value, right)
                );
            }
            for left in 0..=right {
                for k in 0..=right - left {
                    assert_eq!(
                        index.quantile(left, right, k),
                        reference::quantile(values, left, right, k)
                    );
                }
                for low in 0..=alphabet + 1 {
                    for high in 0..=alphabet + 1 {
                        assert_eq!(
                            index.frequency(left, right, low, high),
                            reference::frequency(values, left, right, low, high)
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn exhaustive_small_order_and_duplicates() {
    for len in 0..=5 {
        for mut code in 0..3usize.pow(len) {
            let values: Vec<_> = (0..len)
                .map(|_| {
                    let value = u32::try_from(code % 3).unwrap();
                    code /= 3;
                    value
                })
                .collect();
            check(&values, 3);
        }
    }
}

#[test]
fn empty_and_singleton() {
    check(&[], 0);
    check(&[], 32);
    check(&[0; 9], 1);
}

#[test]
fn word_boundaries_and_absent_routes() {
    for len in [63, 64, 65, 127, 128, 129] {
        let values: Vec<_> = (0..len)
            .map(|pos| if pos % 3 == 0 { 4 } else { 0 })
            .collect();
        for kind in [Kind::Tree, Kind::Matrix] {
            let index = Index::new(&values, 5, kind).unwrap();
            for end in [len - 1, len] {
                assert_eq!(index.rank(4, end), reference::rank(&values, 4, end));
                assert_eq!(index.rank(2, end), Some(0));
                assert_eq!(index.quantile(1, end, end - 2), Some(4));
                assert_eq!(
                    index.frequency(1, end, 1, 5),
                    reference::frequency(&values, 1, end, 1, 5)
                );
            }
        }
    }
}

#[test]
fn invalid_input_and_large_codes() {
    let values = [u32::MAX - 1, 0, 1 << 31, 17];
    for kind in [Kind::Tree, Kind::Matrix] {
        assert!(Index::new(&[3], 3, kind).is_none());
        assert!(Index::new(&[0], 0, kind).is_none());
        let index = Index::new(&values, u32::MAX, kind).unwrap();
        assert_eq!(index.quantile(0, 4, 2), Some(1 << 31));
        assert_eq!(index.rank(u32::MAX - 1, 4), Some(1));
        assert_eq!(index.frequency(0, 4, 1 << 31, u32::MAX), Some(2));
        assert_eq!(index.quantile(2, 1, 0), None);
        assert_eq!(index.rank(0, 5), None);
        assert_eq!(index.frequency(0, 5, 0, 1), None);
        assert_eq!(index.frequency(0, 4, 2, 1), None);
    }
}
