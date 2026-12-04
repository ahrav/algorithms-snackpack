//! Differential tests for range bounds, duplicates and block shape reuse.

use static_range_minimum_queries::{Blocked, Edges, Sparse, oracle, scan_min};

fn compare_all(values: &[i32]) {
    let sparse = Sparse::new(values);
    let blocked = Blocked::new(values, Edges::Scan);
    let shaped = Blocked::new(values, Edges::ShapeTable);
    for start in 0..=values.len() + 1 {
        for end in 0..=values.len() + 1 {
            let expected = oracle(values, start..end);
            assert_eq!(scan_min(values, start..end), expected);
            assert_eq!(sparse.query(start..end), expected);
            assert_eq!(blocked.query(start..end), expected);
            assert_eq!(
                shaped.query(start..end),
                expected,
                "{values:?}, {start}..{end}"
            );
        }
    }
}

#[test]
fn boundary_and_equal_contracts() {
    for len in [0, 1, 7, 8, 9, 15, 16, 17, 31, 32, 33] {
        compare_all(&vec![i32::MIN; len]);
    }
    compare_all(&[i32::MAX, i32::MIN, i32::MIN, i32::MAX]);
    assert_eq!(
        Blocked::new(&[7; 17], Edges::ShapeTable).distinct_shapes(),
        2
    );
}

#[test]
fn all_ternary_arrays_of_length_eight() {
    for mut code in 0..3usize.pow(8) {
        let mut values = [0; 8];
        for value in &mut values {
            *value = i32::try_from(code % 3).unwrap() - 1;
            code /= 3;
        }
        compare_all(&values);
    }
}

#[test]
fn mixed_full_blocks_and_short_tail() {
    let mut seed = 31u32;
    for len in 18..=77 {
        let values: Vec<_> = (0..len)
            .map(|_| {
                seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                i32::try_from((seed >> 17) % 47).unwrap()
            })
            .collect();
        compare_all(&values);
    }
}

#[test]
fn ranks_and_ties_share_only_the_correct_local_answers() {
    let values = [
        8, 8, 9, 7, 9, 9, 9, 10, 2, 3, 5, 1, 4, 5, 6, 10, 1, 1, 1, 1, 1, 1, 1, 1, -10, -10, -10,
    ];
    compare_all(&values);
    assert_eq!(
        Blocked::new(&values, Edges::ShapeTable).distinct_shapes(),
        3
    );
}
