//! Compare immutable integer indexes with occurrence-preserving queries.
#![forbid(unsafe_code)]

use std::mem::size_of;

/// Occurrences per delta or Elias-Fano partition.
pub const BLOCK_LEN: usize = 128;
const SELECT_WORDS: usize = 8;

/// The physical representation used by an index.
#[derive(Clone, Copy, Debug)]
pub enum Layout {
    /// Direct sorted array of 64-bit integers.
    Plain,
    /// Anchored blocks with base-128 variable-length gaps.
    Delta,
    /// One Elias-Fano encoding for the entire sequence.
    Global,
    /// Fixed-size Elias-Fano blocks with a plain directory.
    Partitioned,
}

/// The input contained a descending pair.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Descending;

/// Retained heap storage. Includes vector capacity and partition metadata.
#[derive(Clone, Copy, Debug)]
pub struct Storage {
    /// Bytes requested by retained vectors, before allocator bookkeeping.
    pub bytes: usize,
    /// Number of nonempty retained heap allocations.
    pub allocations: usize,
}

impl Storage {
    fn add_vec<T>(&mut self, values: &Vec<T>) {
        self.bytes += values.capacity() * size_of::<T>();
        self.allocations += usize::from(values.capacity() != 0);
    }
}

/// An immutable index over nondecreasing `u64` values.
///
/// Occurrence indices are zero-based. Repeated values keep their positions.
pub struct Index {
    len: usize,
    data: Data,
}

enum Data {
    Plain(Vec<u64>),
    Delta(Delta),
    Global(EliasFano),
    Partitioned(Vec<Partition>),
}

impl Index {
    /// Build the chosen layout.
    ///
    /// # Errors
    ///
    /// Returns `Descending` if an adjacent pair is in descending order.
    pub fn new(input: &[u64], layout: Layout) -> Result<Self, Descending> {
        if !input.is_sorted() {
            return Err(Descending);
        }
        let data = match layout {
            Layout::Plain => Data::Plain(input.to_vec()),
            Layout::Delta => Data::Delta(Delta::new(input)),
            Layout::Global => Data::Global(EliasFano::new(input, 0)),
            Layout::Partitioned => Data::Partitioned(
                input
                    .chunks(BLOCK_LEN)
                    .map(|chunk| Partition {
                        first: chunk[0],
                        last: chunk[chunk.len() - 1],
                        data: EliasFano::new(chunk, chunk[0]),
                    })
                    .collect(),
            ),
        };
        Ok(Self {
            len: input.len(),
            data,
        })
    }

    /// Return the value at occurrence `i`, or `None` outside the sequence.
    #[must_use]
    pub fn access(&self, i: usize) -> Option<u64> {
        if i >= self.len {
            return None;
        }
        Some(match &self.data {
            Data::Plain(values) => values[i],
            Data::Delta(delta) => delta.access(i),
            Data::Global(ef) => ef.access(i),
            Data::Partitioned(blocks) => {
                let block = &blocks[i / BLOCK_LEN];
                block.first + block.data.access(i % BLOCK_LEN)
            }
        })
    }

    /// Return the last occurrence whose value is at most `target`.
    /// Returns `None` when the input is empty or all values exceed the target.
    #[must_use]
    pub fn predecessor(&self, target: u64) -> Option<usize> {
        let end = match &self.data {
            Data::Plain(values) => values.partition_point(|&value| value <= target),
            Data::Delta(delta) => delta.upper_bound(self.len, target),
            Data::Global(ef) => ef.upper_bound(target),
            Data::Partitioned(blocks) => {
                let part = blocks.partition_point(|block| block.last <= target);
                blocks.get(part).map_or(self.len, |block| {
                    part * BLOCK_LEN
                        + target
                            .checked_sub(block.first)
                            .map_or(0, |relative| block.data.upper_bound(relative))
                })
            }
        };
        end.checked_sub(1)
    }

    /// Count retained vector capacities, including the nested partition vectors.
    /// The common inline handle, allocator overhead and temporary build memory
    /// are outside this count.
    #[must_use]
    pub fn storage(&self) -> Storage {
        let mut result = Storage {
            bytes: 0,
            allocations: 0,
        };
        match &self.data {
            Data::Plain(values) => result.add_vec(values),
            Data::Delta(delta) => {
                result.add_vec(&delta.blocks);
                result.add_vec(&delta.gaps);
            }
            Data::Global(ef) => ef.add_storage(&mut result),
            Data::Partitioned(blocks) => {
                result.add_vec(blocks);
                for block in blocks {
                    block.data.add_storage(&mut result);
                }
            }
        }
        result
    }
}

struct Delta {
    blocks: Vec<DeltaBlock>,
    gaps: Vec<u8>,
}

struct DeltaBlock {
    first: u64,
    last: u64,
    offset: usize,
}

impl Delta {
    fn new(input: &[u64]) -> Self {
        let mut blocks = Vec::with_capacity(input.len().div_ceil(BLOCK_LEN));
        let mut gaps = Vec::new();
        for chunk in input.chunks(BLOCK_LEN) {
            blocks.push(DeltaBlock {
                first: chunk[0],
                last: chunk[chunk.len() - 1],
                offset: gaps.len(),
            });
            for pair in chunk.windows(2) {
                let mut gap = pair[1] - pair[0];
                while gap >= 128 {
                    gaps.push((gap.to_le_bytes()[0] & 127) | 128);
                    gap >>= 7;
                }
                gaps.push(gap.to_le_bytes()[0]);
            }
        }
        Self { blocks, gaps }
    }

    fn access(&self, i: usize) -> u64 {
        let block = &self.blocks[i / BLOCK_LEN];
        let mut bytes = self.gaps[block.offset..].iter().copied();
        let mut value = block.first;
        for _ in 0..i % BLOCK_LEN {
            value += decode_gap(&mut bytes);
        }
        value
    }

    fn upper_bound(&self, len: usize, target: u64) -> usize {
        let part = self.blocks.partition_point(|block| block.last <= target);
        let Some(block) = self.blocks.get(part) else {
            return len;
        };
        let start = part * BLOCK_LEN;
        let end = start + (len - start).min(BLOCK_LEN);
        let mut bytes = self.gaps[block.offset..].iter().copied();
        let mut value = block.first;
        for i in start..end {
            if value > target {
                return i;
            }
            if i + 1 < end {
                value += decode_gap(&mut bytes);
            }
        }
        end
    }
}

fn decode_gap(bytes: &mut impl Iterator<Item = u8>) -> u64 {
    let mut gap = 0;
    for shift in (0..64).step_by(7) {
        let byte = bytes.next().expect("builder emitted a complete gap");
        gap |= u64::from(byte & 127) << shift;
        if byte < 128 {
            return gap;
        }
    }
    unreachable!("builder emitted at most ten bytes for a u64 gap");
}

struct Partition {
    first: u64,
    last: u64,
    data: EliasFano,
}

struct EliasFano {
    lows: Vec<u64>,
    high: HighBits,
    width: usize,
    max: u64,
    len: usize,
}

impl EliasFano {
    fn new(input: &[u64], base: u64) -> Self {
        let len = input.len();
        let max = input.last().map_or(0, |last| last - base);
        let width = (max / len.max(1) as u64).max(1).ilog2() as usize;
        let mask = (1u64 << width) - 1;
        let (word, shift) = low_position(len, width);
        let mut lows = vec![0; word + usize::from(shift != 0)];
        let high_len = if len == 0 {
            0
        } else {
            len + high_part(max, width) + 1
        };
        let mut highs = vec![0; high_len.div_ceil(64)];
        for (i, &value) in input.iter().enumerate() {
            let relative = value - base;
            let bit = high_part(relative, width) + i;
            highs[bit / 64] |= 1 << (bit % 64);
            if width != 0 {
                let low = relative & mask;
                let (word, shift) = low_position(i, width);
                lows[word] |= low << shift;
                if shift + width > 64 {
                    lows[word + 1] |= low >> (64 - shift);
                }
            }
        }
        Self {
            lows,
            high: HighBits::new(highs, high_len),
            width,
            max,
            len,
        }
    }

    fn low(&self, i: usize) -> u64 {
        if self.width == 0 {
            return 0;
        }
        let (word, shift) = low_position(i, self.width);
        let mut value = self.lows[word] >> shift;
        if shift + self.width > 64 {
            value |= self.lows[word + 1] << (64 - shift);
        }
        value & ((1 << self.width) - 1)
    }

    fn access(&self, i: usize) -> u64 {
        let high = self.high.select(i, true) - i;
        ((high as u64) << self.width) | self.low(i)
    }

    fn upper_bound(&self, target: u64) -> usize {
        if target >= self.max {
            return self.len;
        }
        let bucket = high_part(target, self.width);
        let target_low = target & ((1 << self.width) - 1);
        let mut left = if bucket == 0 {
            0
        } else {
            self.high.select(bucket - 1, false) - (bucket - 1)
        };
        let mut right = self.high.select(bucket, false) - bucket;
        while left < right {
            let mid = left + (right - left) / 2;
            if self.low(mid) <= target_low {
                left = mid + 1;
            } else {
                right = mid;
            }
        }
        left
    }

    fn add_storage(&self, result: &mut Storage) {
        result.add_vec(&self.lows);
        result.add_vec(&self.high.words);
        result.add_vec(&self.high.prefix_ones);
    }
}

// Split the product into complete words and a remainder before multiplying.
fn low_position(i: usize, width: usize) -> (usize, usize) {
    let rem = i % 64 * width;
    (i / 64 * width + rem / 64, rem % 64)
}

fn high_part(value: u64, width: usize) -> usize {
    // The selected width puts the maximum high part below twice the input
    // length. Construction and search both pass values at most that maximum.
    usize::try_from(value >> width).expect("the high part fits in usize")
}

struct HighBits {
    words: Vec<u64>,
    len: usize,
    // Count of ones before each group of SELECT_WORDS words.
    prefix_ones: Vec<usize>,
}

impl HighBits {
    fn new(words: Vec<u64>, len: usize) -> Self {
        let mut prefix_ones = Vec::with_capacity(words.len().div_ceil(SELECT_WORDS));
        let mut ones = 0;
        for group in words.chunks(SELECT_WORDS) {
            prefix_ones.push(ones);
            ones += group
                .iter()
                .map(|word| word.count_ones() as usize)
                .sum::<usize>();
        }
        Self {
            words,
            len,
            prefix_ones,
        }
    }

    fn select(&self, ordinal: usize, one: bool) -> usize {
        let preceding = |group: usize, ones: usize| {
            if one {
                ones
            } else {
                group * SELECT_WORDS * 64 - ones
            }
        };
        // The last group whose start is at or before this zero/one rank.
        let (mut left, mut right) = (0, self.prefix_ones.len());
        while left < right {
            let mid = left + (right - left) / 2;
            if preceding(mid, self.prefix_ones[mid]) <= ordinal {
                left = mid + 1;
            } else {
                right = mid;
            }
        }
        let group = left - 1;
        let mut remaining = ordinal - preceding(group, self.prefix_ones[group]);
        let first = group * SELECT_WORDS;
        let end = first + (self.words.len() - first).min(SELECT_WORDS);
        for word_i in first..end {
            let valid = (self.len - word_i * 64).min(64);
            let word = if one {
                self.words[word_i]
            } else {
                !self.words[word_i] & (u64::MAX >> (64 - valid))
            };
            let count = word.count_ones() as usize;
            if remaining < count {
                return word_i * 64 + select_in_word(word, remaining);
            }
            remaining -= count;
        }
        unreachable!("the requested bit occurs in this group");
    }
}

fn select_in_word(mut word: u64, mut ordinal: usize) -> usize {
    let mut offset = 0;
    for half in [32, 16, 8, 4, 2, 1] {
        let low = word & ((1 << half) - 1);
        let count = low.count_ones() as usize;
        if ordinal < count {
            word = low;
        } else {
            word >>= half;
            ordinal -= count;
            offset += half;
        }
    }
    offset
}
