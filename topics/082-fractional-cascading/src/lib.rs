//! Lower bounds of one cutoff in a chain of immutable sorted lists.
//!
//! Every result is an original insertion position before equal keys.
//! All entry points take ascending (nondecreasing) inputs. Check that
//! precondition once when admitting a snapshot.

/// Count all strictly smaller original keys, independently of order.
#[must_use]
pub fn oracle(rows: &[Vec<u32>], q: u32) -> Vec<usize> {
    rows.iter()
        .map(|row| row.iter().filter(|&&x| x < q).count())
        .collect()
}

/// Scan each sorted row until the first qualifying key.
///
/// # Panics
/// The destination must have one slot per row.
pub fn scan(rows: &[Vec<u32>], q: u32, out: &mut [usize]) {
    assert_eq!(rows.len(), out.len());
    for (row, rank) in rows.iter().zip(out) {
        *rank = row.iter().position(|&x| x >= q).unwrap_or(row.len());
    }
}

/// Search each sorted row independently.
///
/// # Panics
/// The destination must have one slot per row.
pub fn binary(rows: &[Vec<u32>], q: u32, out: &mut [usize]) {
    assert_eq!(rows.len(), out.len());
    for (row, rank) in rows.iter().zip(out) {
        *rank = row.partition_point(|&x| x < q);
    }
}

struct Level {
    keys: Vec<u32>,
    // Each key has a boundary before it. Include the end even on empty rows.
    links: Vec<(usize, usize)>,
}

impl Level {
    fn merge(row: &[u32], next: &[u32]) -> Self {
        let len = row.len() + next.len() / 2;
        let mut keys = Vec::with_capacity(len);
        let mut links = Vec::with_capacity(len + 1);
        let mut local = 0;
        let mut sample = 1;
        loop {
            links.push((local, sample.min(next.len())));
            if local < row.len() && (sample >= next.len() || row[local] <= next[sample]) {
                keys.push(row[local]);
                local += 1;
            } else if sample < next.len() {
                keys.push(next[sample]);
                sample += 2;
            } else {
                break;
            }
        }
        Self { keys, links }
    }
}

/// A self-contained index. Rebuild when replacing a snapshot.
pub struct Cascade(Vec<Level>);

impl Cascade {
    /// Merge odd positions of each expanded successor into its predecessor.
    #[must_use]
    pub fn build(rows: &[Vec<u32>]) -> Self {
        let mut levels: Vec<Level> = Vec::with_capacity(rows.len());
        for row in rows.iter().rev() {
            let next = levels.last().map_or(&[][..], |l| l.keys.as_slice());
            levels.push(Level::merge(row, next));
        }
        levels.reverse();
        Self(levels)
    }

    /// Write one original lower bound per row.
    ///
    /// # Panics
    /// The destination must have one slot per row.
    ///
    /// ```
    /// use topic_082::Cascade;
    /// let c = Cascade::build(&[vec![1,9],vec![2,5,5,8],vec![0,4,5,5,7,10]]);
    /// let mut ranks = [0;3];
    /// c.query(5,&mut ranks);
    /// assert_eq!(ranks,[1,1,2]);
    /// ```
    pub fn query(&self, q: u32, out: &mut [usize]) {
        assert_eq!(out.len(), self.0.len());
        let Some((first, tail)) = self.0.split_first() else {
            return;
        };
        let p = first.keys.partition_point(|&x| x < q);
        let (rank, mut b) = first.links[p];
        out[0] = rank;
        for (level, slot) in tail.iter().zip(&mut out[1..]) {
            let pos = if b > 0 && level.keys[b - 1] >= q {
                b - 1
            } else {
                b
            };
            (*slot, b) = level.links[pos];
        }
    }

    /// Total copied and original keys in the expanded levels.
    #[must_use]
    pub fn entries(&self) -> usize {
        self.0.iter().map(|l| l.keys.len()).sum()
    }

    /// Allocated vector capacities in bytes, excluding allocator overhead.
    #[must_use]
    pub fn bytes(&self) -> usize {
        self.0.capacity() * size_of::<Level>()
            + self
                .0
                .iter()
                .map(|l| {
                    l.keys.capacity() * size_of::<u32>()
                        + l.links.capacity() * size_of::<(usize, usize)>()
                })
                .sum::<usize>()
    }
}
