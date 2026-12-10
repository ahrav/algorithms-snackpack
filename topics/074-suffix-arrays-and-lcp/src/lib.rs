//! Static byte suffix arrays, exact pattern intervals, and adjacent common prefixes.

use std::{cmp::Ordering, ops::Range};

/// Sort all nonempty suffixes by comparing their bytes directly.
#[must_use]
pub fn direct(text: &[u8]) -> Vec<usize> {
    let mut offsets: Vec<_> = (0..text.len()).collect();
    offsets.sort_unstable_by(|&left, &right| text[left..].cmp(&text[right..]));
    offsets
}

// Stable counting pass. The count array becomes a cursor for each key.
fn count_sort(
    input: &[usize],
    output: &mut [usize],
    counts: &mut [usize],
    key: impl Fn(usize) -> usize,
) {
    counts.fill(0);
    for &index in input {
        counts[key(index)] += 1;
    }
    let mut start = 0;
    for count in counts.iter_mut() {
        let next = start + *count;
        *count = start;
        start = next;
    }
    for &index in input {
        let cursor = &mut counts[key(index)];
        output[*cursor] = index;
        *cursor += 1;
    }
}

/// Sort all nonempty suffixes using two stable counting passes per doubling round.
#[must_use]
pub fn doubling(text: &[u8]) -> Vec<usize> {
    let n = text.len();
    let mut offsets: Vec<_> = (0..n).collect();
    let mut intermediate = vec![0; n];
    let mut rank: Vec<_> = text.iter().map(|&byte| usize::from(byte) + 1).collect();
    let mut next_rank = vec![0; n];
    let mut counts = vec![0; (n + 1).max(257)];
    let mut keys = 257;
    let mut width = 1;
    while width < n {
        let second = |i| rank.get(i + width).copied().unwrap_or(0);
        count_sort(&offsets, &mut intermediate, &mut counts[..keys], second);
        count_sort(&intermediate, &mut offsets, &mut counts[..keys], |i| {
            rank[i]
        });
        let mut groups = 1;
        next_rank[offsets[0]] = groups;
        for pair in offsets.windows(2) {
            let (left, right) = (pair[0], pair[1]);
            groups += usize::from((rank[left], second(left)) != (rank[right], second(right)));
            next_rank[right] = groups;
        }
        if groups == n {
            break;
        }
        std::mem::swap(&mut rank, &mut next_rank);
        keys = groups + 1;
        width *= 2;
    }
    offsets
}

const VACANT: usize = usize::MAX;

fn induce(
    symbols: &[usize],
    s_type: &[bool],
    bucket_ends: &[usize],
    seeds: &[usize],
    offsets: &mut [usize],
) {
    offsets.fill(VACANT);

    let mut tails = bucket_ends.to_vec();
    for &start in seeds.iter().rev() {
        let tail = &mut tails[symbols[start]];
        *tail -= 1;
        offsets[*tail] = start;
    }

    let mut heads = Vec::with_capacity(bucket_ends.len());
    heads.push(0);
    heads.extend_from_slice(&bucket_ends[..bucket_ends.len() - 1]);
    for slot in 0..offsets.len() {
        let start = offsets[slot];
        if start != VACANT && start > 0 && !s_type[start - 1] {
            let head = &mut heads[symbols[start - 1]];
            offsets[*head] = start - 1;
            *head += 1;
        }
    }

    tails.copy_from_slice(bucket_ends);
    for slot in (0..offsets.len()).rev() {
        let start = offsets[slot];
        if start != VACANT && start > 0 && s_type[start - 1] {
            let tail = &mut tails[symbols[start - 1]];
            *tail -= 1;
            offsets[*tail] = start - 1;
        }
    }
}

fn sais(symbols: &[usize], buckets: usize) -> Vec<usize> {
    let n = symbols.len();
    if n == 1 {
        return vec![0];
    }

    let mut s_type = vec![true; n];
    for i in (0..n - 1).rev() {
        s_type[i] = symbols[i] < symbols[i + 1] || (symbols[i] == symbols[i + 1] && s_type[i + 1]);
    }

    let samples: Vec<_> = (1..n).filter(|&i| s_type[i] && !s_type[i - 1]).collect();
    let mut sample_index = vec![VACANT; n];
    for (index, &start) in samples.iter().enumerate() {
        sample_index[start] = index;
    }

    let mut ends = vec![0; buckets];
    for &symbol in symbols {
        ends[symbol] += 1;
    }
    for i in 1..buckets {
        ends[i] += ends[i - 1];
    }

    let mut offsets = vec![VACANT; n];
    induce(symbols, &s_type, &ends, &samples, &mut offsets);

    // Compare samples through the next LMS position, including its symbol and type.
    let sample_end = |index: usize| samples.get(index + 1).map_or(n, |&next| next + 1);
    let mut names = vec![0; samples.len()];
    let mut name = 0;
    let mut previous = None;
    for &start in &offsets {
        let index = sample_index[start];
        if index == VACANT {
            continue;
        }
        let end = sample_end(index);
        if let Some((prior, prior_end)) = previous {
            name += usize::from(
                symbols[prior..prior_end] != symbols[start..end]
                    || s_type[prior..prior_end] != s_type[start..end],
            );
        }
        names[index] = name;
        previous = Some((start, end));
    }

    let mut sorted_samples = vec![0; samples.len()];
    if name + 1 == samples.len() {
        for (&rank, &start) in names.iter().zip(&samples) {
            sorted_samples[rank] = start;
        }
    } else {
        for (output, rank) in sorted_samples.iter_mut().zip(sais(&names, name + 1)) {
            *output = samples[rank];
        }
    }

    induce(symbols, &s_type, &ends, &sorted_samples, &mut offsets);
    offsets
}

/// Sort all nonempty suffixes using SA-IS. All 256 input byte values are supported.
#[must_use]
pub fn induced(text: &[u8]) -> Vec<usize> {
    let mut symbols = Vec::with_capacity(text.len() + 1);
    symbols.extend(text.iter().map(|&byte| usize::from(byte) + 1));
    symbols.push(0);
    let mut offsets = sais(&symbols, 257);
    offsets.remove(0);
    offsets
}

/// Return the half-open interval of suffixes starting with `pattern`.
///
/// The empty pattern matches all stored suffixes, excluding the empty suffix.
/// Each offset must belong to `text` and the suffixes must be in sorted order.
///
/// # Panics
///
/// Panics if a consulted offset exceeds the text length.
#[must_use]
pub fn match_range(text: &[u8], offsets: &[usize], pattern: &[u8]) -> Range<usize> {
    let compare = |offset| {
        let suffix: &[u8] = &text[offset..];
        suffix[..suffix.len().min(pattern.len())].cmp(pattern)
    };
    let left = offsets.partition_point(|&offset| compare(offset) == Ordering::Less);
    let right =
        left + offsets[left..].partition_point(|&offset| compare(offset) == Ordering::Equal);
    left..right
}

/// Compare adjacent suffixes from byte zero independently. The first entry is zero.
///
/// # Panics
///
/// Panics if an offset used for a comparison exceeds the text length.
#[must_use]
pub fn adjacent_direct(text: &[u8], offsets: &[usize]) -> Vec<usize> {
    let mut result = vec![0; offsets.len()];
    for (output, pair) in result.iter_mut().skip(1).zip(offsets.windows(2)) {
        *output = text[pair[0]..]
            .iter()
            .zip(&text[pair[1]..])
            .take_while(|(a, b)| a == b)
            .count();
    }
    result
}

/// Compute adjacent longest common prefix lengths using Kasai's algorithm.
///
/// Pass the sorted permutation of all nonempty suffix starts for `text`.
/// Entry zero is zero and empty input returns an empty vector.
///
/// # Panics
///
/// Panics if lengths differ or an offset is outside `text`.
#[must_use]
pub fn adjacent_kasai(text: &[u8], offsets: &[usize]) -> Vec<usize> {
    assert_eq!(text.len(), offsets.len());
    let mut ranks = vec![0; text.len()];
    for (rank, &offset) in offsets.iter().enumerate() {
        ranks[offset] = rank;
    }
    let mut common = vec![0; text.len()];
    let mut length = 0;
    for (offset, rank) in ranks.into_iter().enumerate() {
        if rank == 0 {
            length = 0;
            continue;
        }
        let previous = offsets[rank - 1];
        while offset + length < text.len()
            && previous + length < text.len()
            && text[offset + length] == text[previous + length]
        {
            length += 1;
        }
        common[rank] = length;
        length = length.saturating_sub(1);
    }
    common
}
