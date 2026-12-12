//! Check intervals, exact offsets, and sample walks against independent models.

use std::num::NonZeroUsize;
use topic_075_fm_index_and_backward_search::{FmIndex, SuffixArray, scan};

fn positive(value: usize) -> NonZeroUsize {
    NonZeroUsize::new(value).unwrap()
}

fn direct(text: &[u8], pattern: &[u8]) -> Vec<usize> {
    if pattern.is_empty() {
        return Vec::new();
    }
    (0..text.len())
        .filter(|&i| text[i..].starts_with(pattern))
        .collect()
}

fn suffixes(text: &[u8]) -> Vec<usize> {
    let mut expected: Vec<_> = (0..=text.len()).collect();
    expected.sort_unstable_by_key(|&i| &text[i..]);
    expected
}

#[test]
fn banana_walk_and_half_open_endpoints() {
    let fm = FmIndex::new(b"banana", positive(4), positive(4));
    assert_eq!(fm.interval(b"a"), 1..4);
    assert_eq!(fm.interval(b"na"), 5..7);
    assert_eq!(fm.interval(b"ana"), 2..4);
    assert_eq!(fm.resolve_row(2), Some((3, 3)));
    assert_eq!(fm.resolve_row(3), Some((1, 1)));
    assert_eq!(fm.resolve_row(7), None);
}

#[test]
fn every_row_resolves_in_offset_mod_stride_steps() {
    let full: Vec<u8> = (0..=255).collect();
    let repeated = b"aba".repeat(49);
    for text in [b"".as_slice(), b"banana", &full, &repeated] {
        for block in [1, 4, 64, 1024] {
            for stride in [1, 4, 64, 1024] {
                let fm = FmIndex::new(text, positive(block), positive(stride));
                for (row, offset) in suffixes(text).into_iter().enumerate() {
                    assert_eq!(fm.resolve_row(row), Some((offset, offset % stride)));
                }
                assert_eq!(fm.resolve_row(fm.rows()), None);
            }
        }
    }
}

#[test]
fn exhaustive_binary_texts_and_patterns() {
    let corpus = |len, value: usize| -> Vec<u8> {
        (0..len)
            .map(|i| if (value >> i) & 1 == 0 { 0 } else { 255 })
            .collect()
    };
    for len in 0..=7 {
        for value in 0..1 << len {
            let text = corpus(len, value);
            let sa = SuffixArray::new(&text);
            let order = suffixes(&text);
            for block in [2, 4, 8] {
                let fm = FmIndex::new(&text, positive(block), positive(3));
                for plen in 0..=4 {
                    for pvalue in 0..1 << plen {
                        let pattern = corpus(plen, pvalue);
                        let expected = direct(&text, &pattern);
                        let suffix_order: Vec<_> = order
                            .iter()
                            .copied()
                            .filter(|offset| expected.contains(offset))
                            .collect();
                        assert_eq!(scan(&text, &pattern).collect::<Vec<_>>(), expected);
                        assert_eq!(sa.positions(&pattern), suffix_order);
                        assert_eq!(fm.interval(&pattern).len(), expected.len());
                        assert_eq!(fm.positions(&pattern).collect::<Vec<_>>(), suffix_order);
                    }
                }
            }
        }
    }
}

#[test]
fn raw_bytes_and_overlap_remain_searchable() {
    let text = [0, 255, 0, 255, 0, b'$', 255];
    let fm = FmIndex::new(&text, positive(8), positive(4));
    for pattern in [
        b"".as_slice(),
        &[0],
        &[255],
        &[0, 255, 0],
        b"$",
        &[0, 0],
        &[0; 8],
    ] {
        let mut actual: Vec<_> = fm.positions(pattern).collect();
        actual.sort_unstable();
        assert_eq!(actual, direct(&text, pattern));
    }
}
