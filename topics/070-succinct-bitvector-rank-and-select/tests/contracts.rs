//! Independent bit-by-bit witnesses for rank, select, and record boundaries.

use succinct_bitvector_rank_and_select::{Bitmap, Index, Method};

const METHODS: [Method; 4] = [Method::Scan, Method::Dense, Method::Block, Method::Sampled];

fn compare(bits: &[bool], dirty_padding: bool) {
    let mut words = vec![0_u64; bits.len().div_ceil(64)];
    let mut positions = Vec::new();
    for (position, &bit) in bits.iter().enumerate() {
        if bit {
            positions.push(position);
            words[position / 64] |= 1 << (position % 64);
        }
    }
    if dirty_padding && !bits.len().is_multiple_of(64) {
        *words.last_mut().unwrap() |= u64::MAX << (bits.len() % 64);
    }
    for method in METHODS {
        let index = Index::new(Bitmap::new(&words, bits.len()).unwrap(), method);
        let mut ones = 0;
        for end in 0..=bits.len() {
            assert_eq!(index.rank1(end), Some(ones), "rank1({end})");
            assert_eq!(index.rank0(end), Some(end - ones), "rank0({end})");
            ones += usize::from(bits.get(end).copied().unwrap_or(false));
        }
        assert_eq!(index.rank1(bits.len() + 1), None);
        assert_eq!(index.rank0(usize::MAX), None);
        for (ordinal, &position) in positions.iter().enumerate() {
            assert_eq!(index.select1(ordinal), Some(position), "select1({ordinal})");
        }
        assert_eq!(index.select1(positions.len()), None);
        assert_eq!(index.select1(usize::MAX), None);
    }
}

#[test]
fn exhaustive_small_patterns() {
    for len in 0..=9 {
        for pattern in 0..(1 << len) {
            let bits: Vec<_> = (0..len).map(|i| (pattern >> i) & 1 == 1).collect();
            compare(&bits, true);
        }
    }
}

#[test]
fn seams_padding_and_sample_transitions() {
    for len in [31, 32, 33, 63, 64, 65, 511, 512, 513, 1025] {
        for modulus in [1, 2, 7, 63, 4096] {
            let bits: Vec<_> = (0..len).map(|i| i % modulus == 0).collect();
            compare(&bits, true);
        }
        compare(&vec![false; len], true);
    }
    assert!(Bitmap::new(&[0], 0).is_none());
    assert!(Bitmap::new(&[], 1).is_none());
}

#[test]
fn duplicate_prefixes_and_gap_after_a_sample() {
    let mut bits = vec![false; 2049];
    bits[512..545].fill(true);
    bits[2048] = true;
    compare(&bits, true);
}

#[test]
fn record_starts_and_terminal_marker() {
    for method in METHODS {
        let index = Index::new(Bitmap::new(&[1097], 11).unwrap(), method);
        for (byte, (ordinal, range)) in
            [(0, 0..3), (1, 3..6), (2, 6..10)]
                .into_iter()
                .flat_map(|(ordinal, range)| {
                    range
                        .clone()
                        .map(move |byte| (byte, (ordinal, range.clone())))
                })
        {
            assert_eq!(index.record_at(byte), Some((ordinal, range)));
        }
        assert_eq!(index.record_at(10), None);
        assert_eq!(index.record_at(usize::MAX), None);
        let empty = Index::new(Bitmap::new(&[1], 1).unwrap(), method);
        assert_eq!(empty.record_at(0), None);
    }
}
