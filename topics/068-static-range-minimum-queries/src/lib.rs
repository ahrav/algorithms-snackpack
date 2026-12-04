//! Leftmost range minima over immutable signed 32-bit values.

use std::collections::BTreeMap;
use std::ops::Range;

const BLOCK: usize = 8;
type Entry = (i32, usize);
type LocalTable = [u8; BLOCK * BLOCK];

/// Reference answer from a separate value reduction and first-position search.
#[must_use]
pub fn oracle(values: &[i32], range: Range<usize>) -> Option<usize> {
    let slice = values.get(range.clone())?;
    let minimum = slice.iter().min()?;
    slice
        .iter()
        .position(|value| value == minimum)
        .map(|i| range.start + i)
}

fn scan(values: &[i32], base: usize) -> Option<Entry> {
    let (&first, tail) = values.split_first()?;
    let mut best = (first, base);
    for (offset, &value) in tail.iter().enumerate() {
        if value < best.0 {
            best = (value, base + 1 + offset);
        }
    }
    Some(best)
}

/// Select the first minimum by scanning a half-open range.
#[must_use]
pub fn scan_min(values: &[i32], range: Range<usize>) -> Option<usize> {
    scan(values.get(range.clone())?, range.start).map(|entry| entry.1)
}

#[derive(Default)]
struct Rows(Vec<Vec<Entry>>);

impl Rows {
    fn new(base: Vec<Entry>) -> Self {
        let n = base.len();
        if n == 0 {
            return Self::default();
        }
        let mut rows = vec![base];
        let mut half = 1;
        while half <= n / 2 {
            let previous = rows.last().unwrap();
            rows.push(
                (0..=n - 2 * half)
                    .map(|i| previous[i].min(previous[i + half]))
                    .collect(),
            );
            half *= 2;
        }
        Self(rows)
    }

    fn query(&self, range: Range<usize>) -> Option<Entry> {
        let len = self.0.first()?.len();
        if range.start >= range.end || range.end > len {
            return None;
        }
        let level = (range.end - range.start).ilog2();
        let span = 1 << level;
        let row = &self.0[level as usize];
        Some(row[range.start].min(row[range.end - span]))
    }

    fn heap_bytes(&self) -> usize {
        self.0.capacity() * size_of::<Vec<Entry>>()
            + self
                .0
                .iter()
                .map(|row| row.capacity() * size_of::<Entry>())
                .sum::<usize>()
    }
}

/// Sparse table with one row per power-of-two window length.
pub struct Sparse(Rows);

impl Sparse {
    /// Build a table over the values, copying each base entry.
    #[must_use]
    pub fn new(values: &[i32]) -> Self {
        Self(Rows::new(
            values.iter().copied().zip(0..values.len()).collect(),
        ))
    }

    /// Return the first minimum in a half-open range, or `None` for an invalid range.
    #[must_use]
    pub fn query(&self, range: Range<usize>) -> Option<usize> {
        self.0.query(range).map(|entry| entry.1)
    }

    /// Return retained heap capacity in bytes, including row headers.
    #[must_use]
    pub fn heap_bytes(&self) -> usize {
        self.0.heap_bytes()
    }
}

fn shape(values: &[i32]) -> u32 {
    let mut code = 1;
    let mut stack = [0; BLOCK];
    let mut depth = 0;
    for &value in values {
        while depth > 0 && stack[depth - 1] > value {
            depth -= 1;
            code <<= 1;
        }
        stack[depth] = value;
        depth += 1;
        code = (code << 1) | 1;
    }
    // The leading sentinel preserves the length of a short terminal block.
    code << depth
}

fn local_answers(values: &[i32]) -> LocalTable {
    let mut answers = [0; BLOCK * BLOCK];
    for start in 0..values.len() {
        let mut best = start;
        for end in start..values.len() {
            if values[end] < values[best] {
                best = end;
            }
            answers[start * BLOCK + end] = u8::try_from(best).unwrap();
        }
    }
    answers
}

struct Shapes {
    tables: Vec<LocalTable>,
    block_ids: Vec<usize>,
}

impl Shapes {
    fn new(values: &[i32]) -> Self {
        let mut tables = Vec::new();
        let mut block_ids = Vec::with_capacity(values.len().div_ceil(BLOCK));
        let mut ids = BTreeMap::new();
        for block in values.chunks(BLOCK) {
            let id = *ids.entry(shape(block)).or_insert_with(|| {
                tables.push(local_answers(block));
                tables.len() - 1
            });
            block_ids.push(id);
        }
        Self { tables, block_ids }
    }

    fn query(&self, block: usize, range: Range<usize>) -> usize {
        let start = range.start % BLOCK;
        let last = (range.end - 1) % BLOCK;
        let offset = self.tables[self.block_ids[block]][start * BLOCK + last];
        block * BLOCK + usize::from(offset)
    }
}

/// Boundary handling for the blocked range minimum index.
#[derive(Clone, Copy)]
pub enum Edges {
    /// Scan partial blocks directly.
    Scan,
    /// Share microtables between blocks with the same Cartesian tree shape.
    ShapeTable,
}

/// Sparse table over block winners with two choices for partial blocks.
pub struct Blocked<'a> {
    values: &'a [i32],
    rows: Rows,
    shapes: Option<Shapes>,
}

impl<'a> Blocked<'a> {
    /// Build the index over an immutable borrowed array.
    #[must_use]
    pub fn new(values: &'a [i32], edges: Edges) -> Self {
        let rows = Rows::new(
            values
                .chunks(BLOCK)
                .enumerate()
                .filter_map(|(block, data)| scan(data, block * BLOCK))
                .collect(),
        );
        let shapes = match edges {
            Edges::Scan => None,
            Edges::ShapeTable => Some(Shapes::new(values)),
        };
        Self {
            values,
            rows,
            shapes,
        }
    }

    fn edge(&self, block: usize, range: Range<usize>) -> Entry {
        match &self.shapes {
            Some(shapes) => {
                let index = shapes.query(block, range);
                (self.values[index], index)
            }
            None => scan(&self.values[range.clone()], range.start).unwrap(),
        }
    }

    /// Return the first minimum in a half-open range, or `None` for an invalid range.
    #[must_use]
    pub fn query(&self, range: Range<usize>) -> Option<usize> {
        if range.start >= range.end || range.end > self.values.len() {
            return None;
        }
        let left = range.start / BLOCK;
        let right = (range.end - 1) / BLOCK;
        if left == right {
            return Some(self.edge(left, range).1);
        }
        let mut best = self
            .edge(left, range.start..(left + 1) * BLOCK)
            .min(self.edge(right, right * BLOCK..range.end));
        if let Some(middle) = self.rows.query(left + 1..right) {
            best = best.min(middle);
        }
        Some(best.1)
    }

    /// Return retained heap capacity in bytes, excluding the shared input.
    #[must_use]
    pub fn heap_bytes(&self) -> usize {
        self.rows.heap_bytes()
            + self.shapes.as_ref().map_or(0, |shapes| {
                shapes.tables.capacity() * size_of::<LocalTable>()
                    + shapes.block_ids.capacity() * size_of::<usize>()
            })
    }

    /// Return the number of local answer tables stored by this index.
    #[must_use]
    pub fn distinct_shapes(&self) -> usize {
        self.shapes.as_ref().map_or(0, |shapes| shapes.tables.len())
    }
}
