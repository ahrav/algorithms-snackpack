//! Independent checks for bounds, routes, duplicate runs and unsigned extremes.

use bounded_learned_sorted_indexes::{Fence, Model, binary, reference};

fn check(keys: &[u64], queries: &[u64]) {
    let fence = Fence::new(keys);
    for epsilon in [0, 1, 8, 64, usize::MAX] {
        let model = Model::new(keys, epsilon);
        for &query in queries {
            let expected = reference(keys, query);
            let (lo, hi) = model.bounds(query);
            assert!(
                lo <= expected && expected <= hi && hi <= keys.len(),
                "{keys:?} {query} {epsilon} ({lo},{hi})"
            );
            assert!(hi - lo <= epsilon.saturating_mul(2));
            assert_eq!(binary(keys, query), expected);
            assert_eq!(fence.lower_bound(query), expected);
            assert_eq!(model.lower_bound(query), expected);
        }
    }
}

#[test]
fn inclusive_upper_rank_is_a_valid_slice_result() {
    let keys = [10, 10, 20, 30, 30, 30, 100, 110];
    let model = Model::new(&keys, 1);
    assert_eq!(model.bounds(30), (1, 3));
    assert_eq!(model.lower_bound(30), 3);
    check(&keys, &[0, 10, 11, 20, 21, 30, 31, 99, 100, 101, 110, 111]);
}

#[test]
fn duplicate_run_spans_three_sampled_fences() {
    let mut keys = vec![3; 255];
    keys.extend([7; 770]);
    keys.extend([10; 5]);
    assert_eq!(Fence::new(&keys).lower_bound(7), 255);
    check(&keys, &[2, 3, 4, 6, 7, 8, 9, 10, 11]);
}

#[test]
fn exhaustive_small_multisets_include_every_integer_gap() {
    // Repeated base-4 digits assign a multiplicity to each of five distinct keys.
    let queries: Vec<_> = (0..=25).collect();
    for mut counts in 0..1024 {
        let mut keys = Vec::new();
        for key in [2, 3, 5, 11, 24] {
            keys.extend(std::iter::repeat_n(key, counts % 4));
            counts /= 4;
        }
        check(&keys, &queries);
    }
}

#[test]
fn full_unsigned_domain_and_large_shifts_preserve_rank() {
    let top = u64::MAX;
    let half = 1 << 63;
    check(&[], &[0, 1, top]);
    check(&[top; 700], &[0, top - 1, top]);
    check(
        &[0, 0, 1, half, half, top - 1, top],
        &[0, 1, 2, half - 1, half, half + 1, top - 2, top - 1, top],
    );
    let keys = [10, 10, 20, 30, 30, 30, 100, 110];
    let shifted = keys.map(|key| top - 112 + key);
    let low = Model::new(&keys, 1);
    let high = Model::new(&shifted, 1);
    for query in 0..=112 {
        assert_eq!(low.bounds(query), high.bounds(top - 112 + query));
    }
}
