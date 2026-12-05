//! Static range queries over an ordered integer alphabet.
#![forbid(unsafe_code)]

use std::mem::size_of;

#[derive(Debug)]
struct Bits {
    words: Vec<u64>,
    ones_before_word: Vec<usize>,
}

impl Bits {
    fn new(values: &[u32], shift: u32) -> Self {
        let mut words = vec![0; values.len().div_ceil(64)];
        for (pos, value) in values.iter().enumerate() {
            words[pos / 64] |= u64::from((value >> shift) & 1) << (pos % 64);
        }
        let mut ones_before_word = Vec::with_capacity(words.len() + 1);
        ones_before_word.push(0);
        for word in &words {
            ones_before_word.push(ones_before_word.last().unwrap() + word.count_ones() as usize);
        }
        Self {
            words,
            ones_before_word,
        }
    }

    fn rank1(&self, pos: usize) -> usize {
        let (word, tail) = (pos / 64, pos % 64);
        let base = self.ones_before_word[word];
        if tail == 0 {
            // Also handles a terminal boundary at an exact word multiple.
            return base;
        }
        let mask = (1u64 << tail) - 1;
        base + (self.words[word] & mask).count_ones() as usize
    }

    fn payload_bytes(&self) -> usize {
        self.words.capacity() * size_of::<u64>()
            + self.ones_before_word.capacity() * size_of::<usize>()
    }
}

#[derive(Clone, Copy)]
struct Span {
    slot: usize,
    left: usize,
    right: usize,
}

impl Span {
    fn len(self) -> usize {
        self.right - self.left
    }
}

trait Layout {
    fn split(&self, span: Span) -> (Span, Span);
}

#[derive(Debug)]
struct Node {
    bits: Bits,
    zero_child: usize,
    one_child: usize,
}

/// A balanced binary wavelet tree with node-local ranks and child offsets.
#[derive(Debug, Default)]
pub struct Tree(Vec<Node>);

impl Tree {
    fn ingest(&mut self, values: &[u32], depth: u32) -> usize {
        let slot = self.0.len();
        let shift = depth - 1;
        let bits = Bits::new(values, shift);
        self.0.push(Node {
            bits,
            zero_child: 0,
            one_child: 0,
        });
        if depth > 1 {
            let (zero, one): (Vec<_>, Vec<_>) = values
                .iter()
                .copied()
                .partition(|value| (value >> shift) & 1 == 0);
            if !zero.is_empty() {
                let child = self.ingest(&zero, shift);
                self.0[slot].zero_child = child;
            }
            if !one.is_empty() {
                let child = self.ingest(&one, shift);
                self.0[slot].one_child = child;
            }
        }
        slot
    }

    fn heap_bytes(&self) -> usize {
        self.0.capacity() * size_of::<Node>()
            + self
                .0
                .iter()
                .map(|node| node.bits.payload_bytes())
                .sum::<usize>()
    }
}

impl Layout for Tree {
    fn split(&self, span: Span) -> (Span, Span) {
        let node = &self.0[span.slot];
        let left_ones = node.bits.rank1(span.left);
        let right_ones = node.bits.rank1(span.right);
        (
            Span {
                slot: node.zero_child,
                left: span.left - left_ones,
                right: span.right - right_ones,
            },
            Span {
                slot: node.one_child,
                left: left_ones,
                right: right_ones,
            },
        )
    }
}

#[derive(Debug)]
struct Plane {
    bits: Bits,
    zeros: usize,
}

/// A wavelet matrix with one global stable partition and zero offset per level.
#[derive(Debug, Default)]
pub struct Matrix(Vec<Plane>);

impl Matrix {
    fn new(values: &[u32], depth: u32) -> Self {
        if depth == 0 || values.is_empty() {
            return Self::default();
        }
        let mut data = values.to_vec();
        let mut next = vec![0; data.len()];
        let mut planes = Vec::with_capacity(depth as usize);
        for shift in (0..depth).rev() {
            let bits = Bits::new(&data, shift);
            let zeros = data.len() - bits.rank1(data.len());
            let (mut zero_pos, mut one_pos) = (0, zeros);
            for &value in &data {
                let pos = if (value >> shift) & 1 == 0 {
                    &mut zero_pos
                } else {
                    &mut one_pos
                };
                next[*pos] = value;
                *pos += 1;
            }
            planes.push(Plane { bits, zeros });
            std::mem::swap(&mut data, &mut next);
        }
        Self(planes)
    }

    fn heap_bytes(&self) -> usize {
        self.0.capacity() * size_of::<Plane>()
            + self
                .0
                .iter()
                .map(|plane| plane.bits.payload_bytes())
                .sum::<usize>()
    }
}

impl Layout for Matrix {
    fn split(&self, span: Span) -> (Span, Span) {
        let plane = &self.0[span.slot];
        let left_ones = plane.bits.rank1(span.left);
        let right_ones = plane.bits.rank1(span.right);
        (
            Span {
                slot: span.slot + 1,
                left: span.left - left_ones,
                right: span.right - right_ones,
            },
            Span {
                slot: span.slot + 1,
                left: plane.zeros + left_ones,
                right: plane.zeros + right_ones,
            },
        )
    }
}

/// Selects the layout for an immutable index.
#[derive(Clone, Copy, Debug)]
pub enum Kind {
    /// Node-local wavelet tree.
    Tree,
    /// Level-wise wavelet matrix.
    Matrix,
}

#[derive(Debug)]
enum Storage {
    Tree(Tree),
    Matrix(Matrix),
}

/// Static index retaining the sequence length, exclusive alphabet bound and routes.
#[derive(Debug)]
pub struct Index {
    storage: Storage,
    len: usize,
    alphabet: u32,
    depth: u32,
}

impl Index {
    /// Builds an index over ordered codes in `[0, alphabet)`.
    ///
    /// Returns `None` if any input code is outside the alphabet. An empty
    /// sequence accepts any alphabet bound, including zero.
    #[must_use]
    pub fn new(values: &[u32], alphabet: u32, kind: Kind) -> Option<Self> {
        if values.iter().any(|&value| value >= alphabet) {
            return None;
        }
        let depth = u32::BITS - alphabet.saturating_sub(1).leading_zeros();
        let storage = match kind {
            Kind::Tree => {
                let mut tree = Tree::default();
                if depth > 0 && !values.is_empty() {
                    tree.ingest(values, depth);
                }
                Storage::Tree(tree)
            }
            Kind::Matrix => Storage::Matrix(Matrix::new(values, depth)),
        };
        Some(Self {
            storage,
            len: values.len(),
            alphabet,
            depth,
        })
    }

    fn span(&self, left: usize, right: usize) -> Option<Span> {
        (left <= right && right <= self.len).then_some(Span {
            slot: 0,
            left,
            right,
        })
    }

    /// Returns the zero-based `k`-th smallest code in `[left, right)`.
    /// Returns `None` for an invalid range or rank.
    #[must_use]
    pub fn quantile(&self, left: usize, right: usize, k: usize) -> Option<u32> {
        let span = self.span(left, right)?;
        if k >= span.len() {
            return None;
        }
        Some(match &self.storage {
            Storage::Tree(tree) => quantile(tree, span, self.depth, k),
            Storage::Matrix(matrix) => quantile(matrix, span, self.depth, k),
        })
    }

    /// Counts occurrences of `value` in `[0, end)`.
    /// An absent code counts as zero. An out-of-bounds `end` returns `None`.
    #[must_use]
    pub fn rank(&self, value: u32, end: usize) -> Option<usize> {
        let span = self.span(0, end)?;
        if value >= self.alphabet {
            return Some(0);
        }
        Some(match &self.storage {
            Storage::Tree(tree) => rank(tree, span, self.depth, value),
            Storage::Matrix(matrix) => rank(matrix, span, self.depth, value),
        })
    }

    /// Counts codes in `[low, high)` across positions `[left, right)`.
    /// Reversed value bounds or invalid index bounds return `None`.
    #[must_use]
    pub fn frequency(&self, left: usize, right: usize, low: u32, high: u32) -> Option<usize> {
        let span = self.span(left, right)?;
        if low > high {
            return None;
        }
        Some(match &self.storage {
            Storage::Tree(tree) => {
                below(tree, span, self.depth, self.alphabet, high)
                    - below(tree, span, self.depth, self.alphabet, low)
            }
            Storage::Matrix(matrix) => {
                below(matrix, span, self.depth, self.alphabet, high)
                    - below(matrix, span, self.depth, self.alphabet, low)
            }
        })
    }

    /// Returns heap capacity in bytes, excluding allocator overhead and the inline index header.
    #[must_use]
    pub fn heap_bytes(&self) -> usize {
        match &self.storage {
            Storage::Tree(tree) => tree.heap_bytes(),
            Storage::Matrix(matrix) => matrix.heap_bytes(),
        }
    }
}

fn quantile(layout: &impl Layout, mut span: Span, depth: u32, mut k: usize) -> u32 {
    let mut value = 0;
    for shift in (0..depth).rev() {
        let (zero, one) = layout.split(span);
        if k < zero.len() {
            span = zero;
        } else {
            k -= zero.len();
            value |= 1 << shift;
            span = one;
        }
    }
    value
}

fn rank(layout: &impl Layout, mut span: Span, depth: u32, value: u32) -> usize {
    for shift in (0..depth).rev() {
        if span.len() == 0 {
            break;
        }
        let (zero, one) = layout.split(span);
        span = if (value >> shift) & 1 == 0 { zero } else { one };
    }
    span.len()
}

fn below(layout: &impl Layout, mut span: Span, depth: u32, alphabet: u32, bound: u32) -> usize {
    if bound >= alphabet {
        return span.len();
    }
    let mut count = 0;
    for shift in (0..depth).rev() {
        if span.len() == 0 {
            break;
        }
        let (zero, one) = layout.split(span);
        span = if (bound >> shift) & 1 == 0 {
            zero
        } else {
            count += zero.len();
            one
        };
    }
    count
}

/// Independent direct models using only the original sequence.
pub mod reference {
    /// Sorts a copied subrange and returns the requested value.
    #[must_use]
    pub fn quantile(values: &[u32], left: usize, right: usize, k: usize) -> Option<u32> {
        let mut ordered = values.get(left..right)?.to_vec();
        ordered.sort_unstable();
        ordered.get(k).copied()
    }

    /// Counts a symbol in the supplied prefix.
    #[must_use]
    pub fn rank(values: &[u32], value: u32, end: usize) -> Option<usize> {
        Some(
            values
                .get(..end)?
                .iter()
                .filter(|&&item| item == value)
                .count(),
        )
    }

    /// Counts elements within the supplied index and value ranges.
    #[must_use]
    pub fn frequency(
        values: &[u32],
        left: usize,
        right: usize,
        low: u32,
        high: u32,
    ) -> Option<usize> {
        if low > high {
            return None;
        }
        Some(
            values
                .get(left..right)?
                .iter()
                .filter(|&&value| (low..high).contains(&value))
                .count(),
        )
    }
}
