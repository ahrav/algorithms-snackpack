//! Immutable rank, select, and record-boundary lookup on packed words.

use std::mem::size_of_val;
use std::ops::Range;

const WORD_BITS: usize = u64::BITS as usize;
const BLOCK_WORDS: usize = 8;
const SAMPLE_ONES: usize = 32;

/// A logical bitmap with bit zero at the least significant bit of word zero.
#[derive(Clone, Copy)]
pub struct Bitmap<'a> {
    words: &'a [u64],
    len: usize,
}

impl<'a> Bitmap<'a> {
    /// Borrows exactly the words required for `len` bits. Ignores high padding.
    #[must_use]
    pub fn new(words: &'a [u64], len: usize) -> Option<Self> {
        (words.len() == len.div_ceil(WORD_BITS)).then_some(Self { words, len })
    }

    fn word(self, index: usize) -> u64 {
        let word = self.words[index];
        let tail = self.len % WORD_BITS;
        if index + 1 == self.words.len() && tail != 0 {
            word & low_mask(tail)
        } else {
            word
        }
    }

    fn count_words(self, range: Range<usize>) -> usize {
        range
            .map(|index| self.word(index).count_ones() as usize)
            .sum()
    }

    fn select_from(self, start: usize, end_word: usize, mut ordinal: usize) -> Option<usize> {
        let start_word = start / WORD_BITS;
        for index in start_word..end_word {
            let mut word = self.word(index);
            if index == start_word {
                word &= !low_mask(start % WORD_BITS);
            }
            let count = word.count_ones() as usize;
            if ordinal < count {
                for _ in 0..ordinal {
                    word &= word - 1;
                }
                return Some(index * WORD_BITS + word.trailing_zeros() as usize);
            }
            ordinal -= count;
        }
        None
    }
}

fn low_mask(bits: usize) -> u64 {
    (1_u64 << bits) - 1
}

/// The metadata layout used for rank and select.
#[derive(Clone, Copy)]
pub enum Method {
    /// Scan directly from the start of the packed bitmap.
    Scan,
    /// Store a prefix count for each packed word.
    Dense,
    /// Store a prefix count for each block of eight words.
    Block,
    /// Use block rank and store the position of every 32nd one for select.
    Sampled,
}

/// A bitmap borrowed together with its owned query metadata.
pub struct Index<'a> {
    bitmap: Bitmap<'a>,
    words_per_block: usize,
    prefix: Vec<usize>,
    samples: Vec<usize>,
}

impl<'a> Index<'a> {
    /// Builds the selected directory over an immutable bitmap.
    #[must_use]
    pub fn new(bitmap: Bitmap<'a>, method: Method) -> Self {
        let words_per_block = match method {
            Method::Scan => 0,
            Method::Dense => 1,
            Method::Block | Method::Sampled => BLOCK_WORDS,
        };
        let mut prefix = Vec::new();
        let mut samples = Vec::new();
        if words_per_block != 0 {
            let word_count = bitmap.words.len();
            prefix.reserve_exact(word_count.div_ceil(words_per_block) + 1);
            prefix.push(0);
            let mut total = 0;
            for index in 0..word_count {
                let mut word = bitmap.word(index);
                let count = word.count_ones() as usize;
                if matches!(method, Method::Sampled) {
                    let mut next = (SAMPLE_ONES - total % SAMPLE_ONES) % SAMPLE_ONES;
                    let mut skipped = 0;
                    while next < count {
                        for _ in skipped..next {
                            word &= word - 1;
                        }
                        samples.push(index * WORD_BITS + word.trailing_zeros() as usize);
                        skipped = next;
                        next += SAMPLE_ONES;
                    }
                }
                total += count;
                if (index + 1) % words_per_block == 0 || index + 1 == word_count {
                    prefix.push(total);
                }
            }
        }
        Self {
            bitmap,
            words_per_block,
            prefix,
            samples,
        }
    }

    /// Counts ones in `[0, end)`. The logical bit length is a valid end.
    #[must_use]
    pub fn rank1(&self, end: usize) -> Option<usize> {
        if end > self.bitmap.len {
            return None;
        }
        let word = end / WORD_BITS;
        let tail = end % WORD_BITS;
        let (start, before) = if self.words_per_block == 0 {
            (0, 0)
        } else {
            let block = word / self.words_per_block;
            (block * self.words_per_block, self.prefix[block])
        };
        let complete = self.bitmap.count_words(start..word);
        let partial = if tail == 0 {
            0
        } else {
            (self.bitmap.word(word) & low_mask(tail)).count_ones() as usize
        };
        Some(before + complete + partial)
    }

    /// Counts zeros in `[0, end)`.
    #[must_use]
    pub fn rank0(&self, end: usize) -> Option<usize> {
        self.rank1(end).map(|ones| end - ones)
    }

    /// Returns the position of the zero-based `ordinal`-th one.
    #[must_use]
    pub fn select1(&self, ordinal: usize) -> Option<usize> {
        if self.prefix.is_empty() {
            return self.bitmap.select_from(0, self.bitmap.words.len(), ordinal);
        }
        if ordinal >= *self.prefix.last()? {
            return None;
        }
        if let Some(&start) = self.samples.get(ordinal / SAMPLE_ONES) {
            return self
                .bitmap
                .select_from(start, self.bitmap.words.len(), ordinal % SAMPLE_ONES);
        }
        let block = self.prefix.partition_point(|&before| before <= ordinal) - 1;
        let first_word = block * self.words_per_block;
        let end_word = (first_word + self.words_per_block).min(self.bitmap.words.len());
        self.bitmap.select_from(
            first_word * WORD_BITS,
            end_word,
            ordinal - self.prefix[block],
        )
    }

    /// Returns the ordinal and byte range containing `byte`.
    ///
    /// Interpret the bitmap as starts of nonempty records plus a terminal one.
    /// For a nonempty file the first start is at zero and the terminal one is at
    /// the payload length. The terminal position is outside the payload.
    #[must_use]
    pub fn record_at(&self, byte: usize) -> Option<(usize, Range<usize>)> {
        let payload_len = self.bitmap.len.checked_sub(1)?;
        if byte >= payload_len {
            return None;
        }
        let ordinal = self.rank1(byte + 1)?.checked_sub(1)?;
        Some((ordinal, self.select1(ordinal)?..self.select1(ordinal + 1)?))
    }

    /// Returns raw words, initialized directory and sample bytes, and their
    /// allocated element capacity in bytes. Excludes bookkeeping and headers.
    #[must_use]
    pub fn storage_bytes(&self) -> (usize, usize, usize, usize) {
        (
            size_of_val(self.bitmap.words),
            size_of_val(self.prefix.as_slice()),
            size_of_val(self.samples.as_slice()),
            (self.prefix.capacity() + self.samples.capacity()) * size_of::<usize>(),
        )
    }
}
