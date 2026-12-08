//! Exactness and bijection contracts for all three layouts.

use minimal_perfect_hashing::{BuildError, Index, Method};
use std::collections::{BTreeMap, BTreeSet};

const METHODS: [Method; 3] = [Method::Sorted, Method::Peeling, Method::Splitting];

#[test]
fn empty_singleton_duplicates_and_full_width_keys() {
    for method in METHODS {
        let empty = Index::build(method, &[]).unwrap();
        assert_eq!(empty.candidate_slot(0), None);
        assert_eq!(empty.get(u64::MAX), None);
        assert!(matches!(
            Index::build(method, &[(7, 2), (7, 3)]),
            Err(BuildError::DuplicateKey)
        ));
        let one = Index::build(method, &[(u64::MAX, u64::MAX)]).unwrap();
        assert_eq!(one.candidate_slot(u64::MAX), Some(0));
        assert_eq!(one.get(u64::MAX), Some(u64::MAX));
        assert_eq!(one.get(0), None);
    }
}

#[test]
fn member_slots_form_dense_permutations_and_values_match_ordered_map() {
    for len in [2, 3, 4, 5, 31, 32, 33, 63, 64, 65, 127, 1024] {
        let input: Vec<_> = (0..len).rev().map(|i| (i * (1 << 39), i ^ 71)).collect();
        let oracle: BTreeMap<_, _> = input.iter().copied().collect();
        for method in METHODS {
            let index = Index::build(method, &input).unwrap();
            let assigned: BTreeSet<_> = input
                .iter()
                .map(|&(key, _)| index.candidate_slot(key).unwrap())
                .collect();
            assert_eq!(assigned, (0..input.len()).collect());
            for &(key, _) in &input {
                for query in [key, key + 1, key ^ (1 << 63), u64::MAX] {
                    assert_eq!(index.get(query), oracle.get(&query).copied());
                }
            }
        }
    }
}

#[test]
fn an_absent_key_can_have_a_slot() {
    for method in [Method::Peeling, Method::Splitting] {
        let index = Index::build(method, &[(7, 70), (21, 210), (44, 440), (90, 900)]).unwrap();
        let unknown = (100..1000)
            .find(|&key| index.candidate_slot(key).is_some())
            .unwrap();
        assert_eq!(index.get(unknown), None);
    }
}
