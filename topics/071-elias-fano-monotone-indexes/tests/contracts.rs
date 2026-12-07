//! Independent queries and tests that distinguish layout invariants.
use elias_fano_monotone_indexes::{BLOCK_LEN, Descending, Index, Layout};

const LAYOUTS: [Layout; 4] = [
    Layout::Plain,
    Layout::Delta,
    Layout::Global,
    Layout::Partitioned,
];

fn verify(values: &[u64], targets: &[u64]) {
    for layout in LAYOUTS {
        let index = Index::new(values, layout).unwrap();
        for (i, &value) in values.iter().enumerate() {
            assert_eq!(index.access(i), Some(value), "{layout:?} i={i}");
        }
        assert_eq!(index.access(values.len()), None);
        assert_eq!(index.access(usize::MAX), None);
        for &target in targets {
            let expected = values.iter().rposition(|&value| value <= target);
            assert_eq!(index.predecessor(target), expected, "{layout:?} q={target}");
        }
    }
}

#[test]
fn empty_unsorted_and_full_unsigned_domain() {
    for layout in LAYOUTS {
        assert!(matches!(Index::new(&[9, 9, 0], layout), Err(Descending)));
        assert_eq!(Index::new(&[], layout).unwrap().storage().bytes, 0);
    }
    verify(&[], &[0, u64::MAX]);
    verify(&[u64::MAX], &[0, u64::MAX - 1, u64::MAX]);
    verify(&[0, u64::MAX], &[0, 1, u64::MAX - 1, u64::MAX]);
    verify(&[u64::MAX; 129], &[0, u64::MAX - 1, u64::MAX]);
}

#[test]
fn every_small_monotone_input() {
    fn extend(values: &mut Vec<u64>, remaining: usize, floor: u64) {
        if remaining == 0 {
            verify(values, &[0, 1, 2, 3, 4, 5, 6, 7]);
            return;
        }
        for value in floor..=6 {
            values.push(value);
            extend(values, remaining - 1, value);
            values.pop();
        }
    }
    for len in 0..=6 {
        extend(&mut Vec::new(), len, 0);
    }
}

#[test]
fn duplicates_cross_partitions_and_empty_buckets() {
    let mut values = vec![5; 3 * BLOCK_LEN + 1];
    values[0] = 3;
    values.push(1 << 37);
    values.push(u64::MAX - 1);
    verify(
        &values,
        &[0, 2, 3, 4, 5, 6, (1 << 37) - 1, 1 << 37, u64::MAX],
    );
    verify(&[3, 5, 5, 9, 26, 30], &(0..=31).collect::<Vec<_>>());
}

#[test]
fn packed_words_select_directory_and_tenth_delta_byte() {
    let mut values = (0..2301u64).map(|i| (i / 3) * 17181).collect::<Vec<_>>();
    let mut targets = values.iter().flat_map(|&v| [v, v + 1]).collect::<Vec<_>>();
    values.push(u64::MAX - 1);
    targets.extend([u64::MAX - 2, u64::MAX - 1, u64::MAX]);
    verify(&values, &targets);
    // A long run creates several select-directory groups with zero zeros.
    let mut values = vec![0; 2049];
    values.extend(1..=769);
    verify(&values, &(0..=771).collect::<Vec<_>>());
}
