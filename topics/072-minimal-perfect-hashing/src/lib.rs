//! Compare three static exact dictionaries over distinct u64 keys.

use std::collections::VecDeque;
use std::mem::size_of;

/// A canonical key and its payload.
pub type Entry = (u64, u64);

/// Candidate construction failed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BuildError {
    /// An input key occurred twice.
    DuplicateKey,
    /// The configured seed search ended without a valid assignment.
    SeedLimit,
    /// Two keys mapped to the same position or a member had no valid slot.
    InvalidAssignment,
}

/// The sorted exact baseline and two minimal perfect hash constructions.
#[derive(Debug, Clone, Copy)]
pub enum Method {
    /// Binary search in a sorted vector.
    Sorted,
    /// Three-vertex peeling with rank over assigned vertices.
    Peeling,
    /// Binary splits and explicit leaf bijections.
    Splitting,
}

/// An immutable dictionary. Slot IDs apply to this generation alone.
pub struct Index {
    layout: Layout,
    entries: Vec<Entry>,
}

enum Layout {
    Sorted,
    Peeling(Peel),
    Splitting(Split),
}

impl Index {
    /// Build an exact dictionary with a bounded seed search.
    ///
    /// # Errors
    ///
    /// Returns an error when keys repeat or the selected builder fails.
    pub fn build(method: Method, input: &[Entry]) -> Result<Self, BuildError> {
        let mut sorted = input.to_vec();
        sorted.sort_unstable_by_key(|entry| entry.0);
        if sorted.windows(2).any(|pair| pair[0].0 == pair[1].0) {
            return Err(BuildError::DuplicateKey);
        }
        let layout = match method {
            Method::Sorted => Layout::Sorted,
            Method::Peeling => Layout::Peeling(Peel::build(&sorted, 64)?),
            Method::Splitting => Layout::Splitting(Split::build(&sorted, 4096)?),
        };
        let mut index = Self {
            layout,
            entries: sorted,
        };
        if !matches!(method, Method::Sorted) {
            index.entries = place(&index.entries, |key| index.candidate_slot(key))?;
        }
        Ok(index)
    }

    /// Return a candidate slot. For an unknown key a hash layout can yield a slot.
    #[must_use]
    pub fn candidate_slot(&self, key: u64) -> Option<usize> {
        match &self.layout {
            Layout::Sorted => self
                .entries
                .binary_search_by_key(&key, |entry| entry.0)
                .ok(),
            Layout::Peeling(layout) => layout.slot(key),
            Layout::Splitting(layout) => layout.slot(key),
        }
    }

    /// Check the full key before returning the payload.
    #[must_use]
    pub fn get(&self, key: u64) -> Option<u64> {
        let &(stored_key, value) = self.entries.get(self.candidate_slot(key)?)?;
        (stored_key == key).then_some(value)
    }

    /// Return heap capacity in bytes, including the full key and payload arrays.
    #[must_use]
    pub fn heap_bytes(&self) -> usize {
        self.entries.capacity() * size_of::<Entry>()
            + match &self.layout {
                Layout::Sorted => 0,
                Layout::Peeling(layout) => {
                    layout.labels.capacity() + layout.rank.capacity() * size_of::<RankWord>()
                }
                Layout::Splitting(layout) => {
                    layout.buckets.capacity() * size_of::<Option<Bucket>>()
                        + layout.nodes.capacity() * size_of::<Node>()
                }
            }
    }

    /// Return successful and failed seed trials performed during construction.
    #[must_use]
    pub fn seed_trials(&self) -> usize {
        match &self.layout {
            Layout::Sorted => 0,
            Layout::Peeling(layout) => layout.tries,
            Layout::Splitting(layout) => layout.tries,
        }
    }
}

fn place(input: &[Entry], slot: impl Fn(u64) -> Option<usize>) -> Result<Vec<Entry>, BuildError> {
    let mut entries = vec![(0, 0); input.len()];
    let mut used = vec![false; input.len()];
    for &(key, value) in input {
        let i = slot(key)
            .filter(|&i| i < input.len())
            .ok_or(BuildError::InvalidAssignment)?;
        if std::mem::replace(&mut used[i], true) {
            return Err(BuildError::InvalidAssignment);
        }
        entries[i] = (key, value);
    }
    Ok(entries)
}

fn mix(mut word: u64) -> u64 {
    word = (word ^ (word >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    word = (word ^ (word >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    word ^ (word >> 31)
}

fn reduce(hash: u64, len: usize) -> usize {
    usize::try_from(hash % (len as u64)).expect("remainder fits usize")
}

struct RankWord {
    used: u64,
    before: usize,
}

struct Peel {
    labels: Vec<u8>,
    rank: Vec<RankWord>,
    seed: u64,
    tries: usize,
}

fn edge(key: u64, seed: u64, lane: usize) -> [usize; 3] {
    std::array::from_fn(|part| {
        let salt = seed * 3 + part as u64 + 1;
        part * lane + reduce(mix(key ^ mix(salt)), lane)
    })
}

impl Peel {
    fn build(input: &[Entry], limit: u64) -> Result<Self, BuildError> {
        if input.is_empty() {
            return Ok(Self {
                labels: Vec::new(),
                rank: Vec::new(),
                seed: 0,
                tries: 0,
            });
        }
        let lane = input.len().div_ceil(2) + 1;
        for seed in 0..limit {
            let edges: Vec<_> = input
                .iter()
                .map(|&(key, _)| edge(key, seed, lane))
                .collect();
            if let Some(labels) = peel_labels(&edges, 3 * lane) {
                let mut before = 0;
                let rank = labels
                    .chunks(64)
                    .map(|chunk| {
                        let mut used = 0_u64;
                        for (bit, &label) in chunk.iter().enumerate() {
                            if label != 3 {
                                used |= 1 << bit;
                            }
                        }
                        let word = RankWord { used, before };
                        before += used.count_ones() as usize;
                        word
                    })
                    .collect();
                return Ok(Self {
                    labels,
                    rank,
                    seed,
                    tries: usize::try_from(seed + 1).expect("bounded seed count"),
                });
            }
        }
        Err(BuildError::SeedLimit)
    }

    fn slot(&self, key: u64) -> Option<usize> {
        if self.labels.is_empty() {
            return None;
        }
        let vertices = edge(key, self.seed, self.labels.len() / 3);
        let pick = vertices
            .iter()
            .map(|&v| usize::from(self.labels[v]))
            .sum::<usize>()
            % 3;
        let pivot = vertices[pick];
        let word = &self.rank[pivot / 64];
        let bit = 1_u64 << (pivot % 64);
        (word.used & bit != 0).then(|| word.before + (word.used & (bit - 1)).count_ones() as usize)
    }
}

fn peel_labels(edges: &[[usize; 3]], vertices: usize) -> Option<Vec<u8>> {
    let mut degrees = vec![0; vertices];
    let mut incident_xor = vec![0; vertices];
    for (i, edge) in edges.iter().enumerate() {
        for &v in edge {
            degrees[v] += 1;
            incident_xor[v] ^= i;
        }
    }
    let mut queue: VecDeque<_> = (0..vertices).filter(|&v| degrees[v] == 1).collect();
    let mut removed = Vec::with_capacity(edges.len());
    while let Some(pivot) = queue.pop_front() {
        if degrees[pivot] != 1 {
            continue;
        }
        let i = incident_xor[pivot];
        removed.push((i, pivot));
        for &v in &edges[i] {
            degrees[v] -= 1;
            incident_xor[v] ^= i;
            if degrees[v] == 1 {
                queue.push_back(v);
            }
        }
    }
    if removed.len() != edges.len() {
        return None;
    }
    let mut labels = vec![3_u8; vertices];
    for (i, pivot) in removed.into_iter().rev() {
        let edge = edges[i];
        let choice = edge
            .iter()
            .position(|&v| v == pivot)
            .expect("incident pivot");
        let sum = edge.iter().map(|&v| usize::from(labels[v])).sum::<usize>();
        labels[pivot] = u8::try_from((choice + 3 - sum % 3) % 3).expect("modulo three");
    }
    Some(labels)
}

#[derive(Clone, Copy)]
struct Bucket {
    root: usize,
    first_slot: usize,
    len: usize,
}

enum Node {
    Leaf { salt: u64 },
    Branch { salt: u64, right: usize },
}

struct Split {
    buckets: Vec<Option<Bucket>>,
    nodes: Vec<Node>,
    tries: usize,
}

const BUCKET_SALT: u64 = 0x517c_c1b7_2722_0a95;

impl Split {
    fn build(input: &[Entry], limit: u64) -> Result<Self, BuildError> {
        let buckets = input.len().div_ceil(32);
        let mut groups = vec![Vec::new(); buckets];
        for &(key, _) in input {
            groups[reduce(mix(key ^ BUCKET_SALT), buckets)].push(key);
        }
        let mut layout = Self {
            buckets: Vec::with_capacity(buckets),
            nodes: Vec::new(),
            tries: 0,
        };
        let mut first_slot = 0;
        for keys in groups {
            let bucket = if keys.is_empty() {
                None
            } else {
                let root = layout.build_node(&keys, limit)?;
                Some(Bucket {
                    root,
                    first_slot,
                    len: keys.len(),
                })
            };
            layout.buckets.push(bucket);
            first_slot += keys.len();
        }
        Ok(layout)
    }

    fn build_node(&mut self, keys: &[u64], limit: u64) -> Result<usize, BuildError> {
        let root = self.nodes.len();
        if keys.len() <= 4 {
            let salt = self.find_salt(limit, |salt| {
                let mask = keys.iter().fold(0_u8, |mask, &key| {
                    mask | (1 << reduce(mix(key ^ salt), keys.len()))
                });
                mask.count_ones() as usize == keys.len()
            })?;
            self.nodes.push(Node::Leaf { salt });
            return Ok(root);
        }
        let half = keys.len() / 2;
        let goes_left = |key, salt| reduce(mix(key ^ salt), keys.len()) < half;
        let salt = self.find_salt(limit, |salt| {
            keys.iter().filter(|&&key| goes_left(key, salt)).count() == half
        })?;
        let (left, right): (Vec<_>, Vec<_>) =
            keys.iter().copied().partition(|&key| goes_left(key, salt));
        self.nodes.push(Node::Leaf { salt });
        self.build_node(&left, limit)?;
        let right = self.build_node(&right, limit)?;
        self.nodes[root] = Node::Branch { salt, right };
        Ok(root)
    }

    fn find_salt(
        &mut self,
        limit: u64,
        mut accept: impl FnMut(u64) -> bool,
    ) -> Result<u64, BuildError> {
        for trial in 1..=limit {
            self.tries += 1;
            let salt = mix(trial);
            if accept(salt) {
                return Ok(salt);
            }
        }
        Err(BuildError::SeedLimit)
    }

    fn slot(&self, key: u64) -> Option<usize> {
        if self.buckets.is_empty() {
            return None;
        }
        let bucket = self.buckets[reduce(mix(key ^ BUCKET_SALT), self.buckets.len())]?;
        let (mut node, mut base, mut len) = (bucket.root, bucket.first_slot, bucket.len);
        loop {
            match self.nodes[node] {
                Node::Leaf { salt } => return Some(base + reduce(mix(key ^ salt), len)),
                Node::Branch { salt, right } => {
                    let half = len / 2;
                    if reduce(mix(key ^ salt), len) < half {
                        node += 1;
                        len = half;
                    } else {
                        node = right;
                        base += half;
                        len -= half;
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod invariant_tests {
    use super::*;

    #[test]
    fn builders_stop_and_placement_rejects_incomplete_assignments() {
        assert!(peel_labels(&[[0, 1, 2], [0, 1, 2]], 3).is_none());
        assert!(matches!(
            Peel::build(&[(0, 9)], 0),
            Err(BuildError::SeedLimit)
        ));
        assert!(matches!(
            Split::build(&[(0, 9)], 0),
            Err(BuildError::SeedLimit)
        ));
        assert_eq!(
            place(&[(1, 4), (2, 5)], |_| Some(0)),
            Err(BuildError::InvalidAssignment)
        );
        assert_eq!(
            place(&[(1, 4)], |_| Some(1)),
            Err(BuildError::InvalidAssignment)
        );
    }
}
