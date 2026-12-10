//! Independent finite models and adversarial contract cases.

use suffix_arrays_and_lcp::{
    adjacent_direct, adjacent_kasai, direct, doubling, induced, match_range,
};

fn materialized(text: &[u8]) -> Vec<usize> {
    let mut entries: Vec<_> = (0..text.len()).map(|i| (text[i..].to_vec(), i)).collect();
    entries.sort();
    entries.into_iter().map(|(_, offset)| offset).collect()
}

fn check(text: &[u8], patterns: &[&[u8]]) {
    let expected = materialized(text);
    for candidate in [direct, doubling, induced] {
        assert_eq!(candidate(text), expected, "text = {text:?}");
    }

    let mut common = vec![0; text.len()];
    for (rank, pair) in expected.windows(2).enumerate() {
        let shortest = text.len() - pair[0].max(pair[1]);
        common[rank + 1] = (0..=shortest)
            .find(|&len| text[pair[0]..pair[0] + len] != text[pair[1]..pair[1] + len])
            .map_or(shortest, |len| len - 1);
    }
    assert_eq!(adjacent_kasai(text, &expected), common);
    assert_eq!(adjacent_direct(text, &expected), common);

    for &pattern in patterns {
        let wanted: Vec<_> = if pattern.is_empty() {
            (0..text.len()).collect()
        } else {
            text.windows(pattern.len())
                .enumerate()
                .filter_map(|(start, bytes)| (bytes == pattern).then_some(start))
                .collect()
        };
        let range = match_range(text, &expected, pattern);
        let mut got = expected[range.clone()].to_vec();
        got.sort_unstable();
        assert_eq!(got, wanted, "text = {text:?}, pattern = {pattern:?}");
        for &offset in &expected[..range.start] {
            assert!(text[offset..] < *pattern && !text[offset..].starts_with(pattern));
        }
        for &offset in &expected[range.end..] {
            assert!(text[offset..] > *pattern && !text[offset..].starts_with(pattern));
        }
    }
}

#[test]
fn banana_and_overlaps() {
    let text = b"banana";
    let offsets = induced(text);
    assert_eq!(offsets, [5, 3, 1, 0, 4, 2]);
    assert_eq!(adjacent_kasai(text, &offsets), [0, 1, 3, 0, 0, 2]);
    assert_eq!(match_range(text, &offsets, b"ana"), 1..3);
    check(text, &[b"", b"ana", b"ban", b"zz", b"bananas", b"an"]);
    check(b"aaaaa", &[b"aaa", b"aaaaa", b"aaaaaa"]);
}

#[test]
fn exhaustive_ternary_texts_through_length_eight() {
    let alphabet = [0, 1, 255];
    for length in 0..=8 {
        for mut code in 0..3_usize.pow(length) {
            let mut text = vec![0; length as usize];
            for byte in &mut text {
                *byte = alphabet[code % 3];
                code /= 3;
            }
            check(&text, &[b"", &[0], &[255], &[1, 0], &[2], &[0, 0, 0]]);
        }
    }
}

#[test]
fn full_byte_alphabet_and_true_sentinel() {
    let text: Vec<_> = (0..=255).rev().chain(0..=255).collect();
    check(&text, &[&[], &[0], &[0, 0], &[255], &[255, 0], &[254, 255]]);
}

#[test]
fn repeated_lms_names_and_long_equal_runs() {
    let mut text = b"mmiissiissiippii".repeat(16);
    text.extend_from_slice(&[255; 128]);
    check(&text, &[b"issi", b"ssii", &[255; 65], &[255; 129]]);
}
