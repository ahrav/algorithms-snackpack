//! Exact nonempty byte-pattern count and locate on a single immutable text.

use std::mem::size_of;
use std::num::NonZeroUsize;
use std::ops::Range;

const ALPHABET: usize = 257;
const ABSENT: u16 = u16::MAX;
const WORD: usize = u64::BITS as usize;

/// Yield every overlapping nonempty match in text order.
pub fn scan(text: &[u8], pattern: &[u8]) -> impl Iterator<Item = usize> {
    // A zero-width window panics. The filter implements the empty-pattern contract.
    text.windows(pattern.len().max(1))
        .enumerate()
        .filter_map(move |(offset, window)| {
            (!pattern.is_empty() && window == pattern).then_some(offset)
        })
}

/// The original text with independently searchable suffix offsets.
pub struct SuffixArray {
    text: Vec<u8>,
    offsets: Vec<usize>,
}

impl SuffixArray {
    /// Build an index using the preceding lesson's induced suffix sorter.
    #[must_use]
    pub fn new(text: &[u8]) -> Self {
        Self {
            text: text.to_vec(),
            offsets: suffix_arrays_and_lcp::induced(text),
        }
    }

    /// Return matching offsets in suffix order. An empty pattern returns no offsets.
    #[must_use]
    pub fn positions(&self, pattern: &[u8]) -> &[usize] {
        if pattern.is_empty() {
            return &[];
        }
        &self.offsets[suffix_arrays_and_lcp::match_range(&self.text, &self.offsets, pattern)]
    }

    /// Return text and suffix-offset capacities in bytes, excluding object headers.
    #[must_use]
    pub fn allocated_bytes(&self) -> usize {
        self.text.capacity() + self.offsets.capacity() * size_of::<usize>()
    }
}

struct Samples {
    bits: Vec<u64>,
    before_word: Vec<usize>,
    offsets: Vec<usize>,
}

impl Samples {
    fn new(sa: &[usize], stride: usize) -> Self {
        let mut bits = vec![0_u64; sa.len().div_ceil(WORD)];
        let mut offsets = Vec::with_capacity(sa.len().div_ceil(stride));
        for (row, &offset) in sa.iter().enumerate() {
            if offset.is_multiple_of(stride) {
                bits[row / WORD] |= 1 << (row % WORD);
                offsets.push(offset);
            }
        }
        let mut count = 0;
        let before_word = bits
            .iter()
            .map(|word| {
                let before = count;
                count += word.count_ones() as usize;
                before
            })
            .collect();
        Self {
            bits,
            before_word,
            offsets,
        }
    }

    fn get(&self, row: usize) -> Option<usize> {
        let word = row / WORD;
        let data = self.bits[word];
        let mask = 1_u64 << (row % WORD);
        (data & mask != 0).then(|| {
            let rank = self.before_word[word] + (data & (mask - 1)).count_ones() as usize;
            self.offsets[rank]
        })
    }

    fn allocated_bytes(&self) -> usize {
        self.bits.capacity() * size_of::<u64>()
            + (self.before_word.capacity() + self.offsets.capacity()) * size_of::<usize>()
    }
}

/// A Burrows–Wheeler transform with checkpoint rank and sampled locations.
pub struct FmIndex {
    alphabet: [u16; ALPHABET],
    last: Vec<u16>,
    cumulative: Vec<usize>,
    checkpoints: Vec<usize>,
    block: usize,
    samples: Samples,
}

impl FmIndex {
    /// Build an FM-index. Sample rows by their text offset modulo `stride`.
    #[must_use]
    pub fn new(text: &[u8], block: NonZeroUsize, stride: NonZeroUsize) -> Self {
        let mut alphabet = [ABSENT; ALPHABET];
        alphabet[0] = 0;
        for &byte in text {
            alphabet[usize::from(byte) + 1] = 0;
        }
        let mut symbols = 0_u16;
        for code in &mut alphabet {
            if *code != ABSENT {
                *code = symbols;
                symbols += 1;
            }
        }

        let mut sa = suffix_arrays_and_lcp::induced(text);
        sa.insert(0, text.len());
        let last: Vec<_> = sa
            .iter()
            .map(|&offset| {
                if offset == 0 {
                    0
                } else {
                    alphabet[usize::from(text[offset - 1]) + 1]
                }
            })
            .collect();

        let block = block.get();
        let sigma = usize::from(symbols);
        let mut counts = vec![0; sigma];
        let mut checkpoints = Vec::with_capacity((last.len() / block + 1) * sigma);
        checkpoints.extend_from_slice(&counts);
        for (index, &code) in last.iter().enumerate() {
            counts[usize::from(code)] += 1;
            if (index + 1).is_multiple_of(block) {
                checkpoints.extend_from_slice(&counts);
            }
        }
        let mut total = 0;
        let cumulative = counts
            .into_iter()
            .map(|count| {
                let before = total;
                total += count;
                before
            })
            .collect();
        let samples = Samples::new(&sa, stride.get());

        Self {
            alphabet,
            last,
            cumulative,
            checkpoints,
            block,
            samples,
        }
    }

    fn occurrence(&self, code: u16, end: usize) -> usize {
        let block = end / self.block;
        let checkpoint = self.checkpoints[block * self.cumulative.len() + usize::from(code)];
        checkpoint
            + self.last[block * self.block..end]
                .iter()
                .filter(|&&item| item == code)
                .count()
    }

    /// Match a nonempty pattern in half-open terminated suffix-row coordinates.
    #[must_use]
    pub fn interval(&self, pattern: &[u8]) -> Range<usize> {
        if pattern.is_empty() {
            return 0..0;
        }
        let (mut lo, mut hi) = (0, self.last.len());
        for &byte in pattern.iter().rev() {
            let code = self.alphabet[usize::from(byte) + 1];
            if code == ABSENT {
                return 0..0;
            }
            let base = self.cumulative[usize::from(code)];
            lo = base + self.occurrence(code, lo);
            hi = base + self.occurrence(code, hi);
            if lo == hi {
                break;
            }
        }
        lo..hi
    }

    /// Resolve a terminated suffix row into `(text_offset, LF_steps)`.
    /// The sentinel row resolves to the text length. Out-of-range rows return `None`.
    #[must_use]
    pub fn resolve_row(&self, mut row: usize) -> Option<(usize, usize)> {
        if row >= self.last.len() {
            return None;
        }
        let mut steps = 0;
        loop {
            if let Some(offset) = self.samples.get(row) {
                // Offset zero is always sampled, so this walk stops before wrapping.
                return Some((offset + steps, steps));
            }
            let code = self.last[row];
            row = self.cumulative[usize::from(code)] + self.occurrence(code, row);
            steps += 1;
        }
    }

    /// Resolve matching offsets in suffix order without allocating an output buffer.
    pub fn positions<'a>(&'a self, pattern: &[u8]) -> impl Iterator<Item = usize> + 'a {
        self.interval(pattern)
            .filter_map(|row| self.resolve_row(row).map(|(offset, _)| offset))
    }

    /// Return present codes' transform length, including the terminator.
    #[must_use]
    pub fn rows(&self) -> usize {
        self.last.len()
    }

    /// Return allocated rank, transform and sample bytes plus the inline alphabet map.
    /// Excludes headers and allocator overhead.
    #[must_use]
    pub fn allocated_bytes(&self) -> usize {
        size_of::<[u16; ALPHABET]>()
            + self.last.capacity() * size_of::<u16>()
            + (self.cumulative.capacity() + self.checkpoints.capacity()) * size_of::<usize>()
            + self.samples.allocated_bytes()
    }
}
