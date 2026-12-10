//! Exact lower bounds over an immutable sorted slice of unsigned 64-bit keys.

const BLOCK: usize = 256;
const SCALE: u128 = 1 << 32;

/// Return the number of keys strictly below the query by a full linear count.
#[must_use]
pub fn reference(keys: &[u64], key: u64) -> usize {
    keys.iter().filter(|&&value| value < key).count()
}

/// Return the first position whose key is at least the query, or the slice length.
///
/// The keys must be sorted in nondecreasing order.
#[must_use]
pub fn binary(keys: &[u64], key: u64) -> usize {
    keys.partition_point(|&value| value < key)
}

fn correct(keys: &[u64], key: u64, lo: usize, hi: usize) -> usize {
    lo + keys[lo..hi].partition_point(|&value| value < key)
}

/// An exact directory with a sampled fence at every 256th row.
pub struct Fence<'a> {
    keys: &'a [u64],
    samples: Vec<u64>,
}

impl<'a> Fence<'a> {
    /// Sample an immutable slice sorted in nondecreasing order.
    #[must_use]
    pub fn new(keys: &'a [u64]) -> Self {
        Self {
            keys,
            samples: keys.iter().step_by(BLOCK).copied().collect(),
        }
    }

    /// Return inclusive insertion ranks from the first sample at or above the key.
    #[must_use]
    pub fn bounds(&self, key: u64) -> (usize, usize) {
        let slot = self.samples.partition_point(|&value| value < key);
        let lo = slot.saturating_sub(1) * BLOCK;
        let hi = slot.saturating_mul(BLOCK).min(self.keys.len());
        (lo, hi)
    }

    /// Find the exact lower bound, including the first row of a duplicate run.
    #[must_use]
    pub fn lower_bound(&self, key: u64) -> usize {
        let (lo, hi) = self.bounds(key);
        correct(self.keys, key, lo, hi)
    }

    /// Report used fence entries and vector capacity in heap bytes.
    #[must_use]
    pub fn layout(&self) -> (usize, usize) {
        (
            self.samples.len(),
            self.samples.capacity() * size_of::<u64>(),
        )
    }
}

#[derive(Clone, Copy)]
struct Segment {
    start: u64,
    end: u64,
    rank: usize,
    slope: u128,
}

struct Fit {
    segment: Segment,
    min_slope: u128,
    max_slope: u128,
}

impl Fit {
    fn new(key: u64, rank: usize) -> Self {
        Self {
            segment: Segment {
                start: key,
                end: key,
                rank,
                slope: 0,
            },
            min_slope: 0,
            max_slope: u128::MAX,
        }
    }

    fn extend(&mut self, key: u64, rank: usize, epsilon: usize) -> bool {
        let dx = u128::from(key - self.segment.start);
        let dy = rank - self.segment.rank;
        let lower = ((dy.saturating_sub(epsilon) as u128) * SCALE).div_ceil(dx);
        let upper = ((dy as u128 + epsilon as u128) * SCALE) / dx;
        let min_slope = self.min_slope.max(lower);
        let max_slope = self.max_slope.min(upper);
        if min_slope > max_slope {
            return false;
        }
        self.min_slope = min_slope;
        self.max_slope = max_slope;
        self.segment.end = key;
        self.segment.slope = u128::midpoint(min_slope, max_slope);
        true
    }
}

/// A one-level, fixed-point piecewise linear model with exact bounded correction.
pub struct Model<'a> {
    keys: &'a [u64],
    segments: Vec<Segment>,
    epsilon: usize,
}

impl<'a> Model<'a> {
    /// Fit a model to keys sorted in nondecreasing order.
    ///
    /// The error parameter is measured in original row positions. Gaps and
    /// duplicate runs contribute exact knots for their lower-bound staircase.
    #[must_use]
    pub fn new(keys: &'a [u64], epsilon: usize) -> Self {
        let mut segments = Vec::new();
        if let Some(&first) = keys.first() {
            let mut fit = Fit::new(first, 0);
            let mut emit = |key, rank| {
                if !fit.extend(key, rank, epsilon) {
                    segments.push(fit.segment);
                    fit = Fit::new(key, rank);
                }
            };
            let mut previous = first;
            for (rank, &key) in keys.iter().enumerate().skip(1) {
                if key != previous {
                    let after = previous + 1;
                    emit(after, rank);
                    if after != key {
                        emit(key, rank);
                    }
                    previous = key;
                }
            }
            segments.push(fit.segment);
        }
        Self {
            keys,
            segments,
            epsilon,
        }
    }

    /// Return inclusive lower and upper insertion ranks for the exact answer.
    #[must_use]
    pub fn bounds(&self, key: u64) -> (usize, usize) {
        let len = self.keys.len();
        let Some(&first) = self.keys.first() else {
            return (0, 0);
        };
        if key <= first {
            return (0, 0);
        }
        if key > self.keys[len - 1] {
            return (len, len);
        }

        let slot = self
            .segments
            .partition_point(|segment| segment.start <= key);
        let segment = &self.segments[slot - 1];
        // A gap between two segments is constant in rank and can use its left end.
        let dx = u128::from(key.min(segment.end) - segment.start);
        let predicted = segment.rank as u128 + (dx * segment.slope) / SCALE;
        let position = usize::try_from(predicted).unwrap_or(usize::MAX).min(len);
        (
            position.saturating_sub(self.epsilon),
            position.saturating_add(self.epsilon).min(len),
        )
    }

    /// Find the exact lower bound inside the certified interval.
    #[must_use]
    pub fn lower_bound(&self, key: u64) -> usize {
        let (lo, hi) = self.bounds(key);
        correct(self.keys, key, lo, hi)
    }

    /// Report used segments and vector capacity in heap bytes.
    #[must_use]
    pub fn layout(&self) -> (usize, usize) {
        (
            self.segments.len(),
            self.segments.capacity() * size_of::<Segment>(),
        )
    }
}
