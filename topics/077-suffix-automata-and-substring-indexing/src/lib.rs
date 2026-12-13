//! Exact overlapping byte counts, with separate append and snapshot interfaces.

/// Scan every start in a borrowed slice. Empty patterns match every boundary.
#[must_use]
pub fn scan(text: &[u8], pattern: &[u8]) -> usize {
    if pattern.is_empty() {
        return text.len() + 1;
    }
    text.windows(pattern.len())
        .filter(|w| *w == pattern)
        .count()
}

/// Independent model. Check each possible end backwards, including the empty prefix.
#[must_use]
pub fn enumerate(text: &[u8], pattern: &[u8]) -> usize {
    (pattern.len()..=text.len())
        .filter(|&end| {
            pattern
                .iter()
                .rev()
                .enumerate()
                .all(|(i, &c)| text[end - 1 - i] == c)
        })
        .count()
}

const NONE: u32 = u32::MAX;

/// Storage operations on a single state's outgoing byte transitions.
pub trait Edges: Clone + Default {
    /// Return the destination, or `u32::MAX` for a missing transition.
    fn get(&self, c: u8) -> u32;
    /// Add or redirect a transition.
    fn set(&mut self, c: u8, to: u32);
    /// Number of transitions, reserved heap bytes, and occupied heap buffers.
    fn usage(&self) -> (usize, usize, usize);
}

/// One direct slot per possible byte.
#[derive(Clone)]
pub struct Dense([u32; 256]);
impl Default for Dense {
    fn default() -> Self {
        Self([NONE; 256])
    }
}
impl Edges for Dense {
    fn get(&self, c: u8) -> u32 {
        self.0[c as usize]
    }
    fn set(&mut self, c: u8, to: u32) {
        self.0[c as usize] = to;
    }
    fn usage(&self) -> (usize, usize, usize) {
        (self.0.iter().filter(|&&v| v != NONE).count(), 0, 0)
    }
}

/// Linear search over present byte transitions only.
#[derive(Clone, Default)]
pub struct Sparse(Vec<(u8, u32)>);
impl Edges for Sparse {
    fn get(&self, c: u8) -> u32 {
        self.0.iter().find(|p| p.0 == c).map_or(NONE, |p| p.1)
    }
    fn set(&mut self, c: u8, to: u32) {
        if let Some(pair) = self.0.iter_mut().find(|p| p.0 == c) {
            pair.1 = to;
        } else {
            self.0.push((c, to));
        }
    }
    fn usage(&self) -> (usize, usize, usize) {
        (
            self.0.len(),
            self.0.capacity() * size_of::<(u8, u32)>(),
            usize::from(self.0.capacity() > 0),
        )
    }
}

#[derive(Clone, Default)]
struct State<E> {
    max: usize,
    link: u32,
    hits: usize,
    edges: E,
}

/// Append-only membership index. Consume it to finalize counts once.
pub struct Builder<E> {
    nodes: Vec<State<E>>,
    last: u32,
}
/// A frozen count index. All queries refer to the same prefix.
pub struct Counts<E>(Builder<E>);

impl<E: Edges> Default for Builder<E> {
    fn default() -> Self {
        Self {
            nodes: vec![State {
                link: NONE,
                ..State::default()
            }],
            last: 0,
        }
    }
}
impl<E: Edges> Builder<E> {
    fn add(&mut self, state: State<E>) -> u32 {
        assert!(
            self.nodes.len() < NONE as usize,
            "state identifier exhausted"
        );
        let id = u32::try_from(self.nodes.len()).expect("bounded state count");
        self.nodes.push(state);
        id
    }
    /// Append one byte and maintain the end-position classes.
    ///
    /// # Panics
    /// Panics on exhausting the 32-bit state space.
    pub fn push(&mut self, c: u8) {
        let mut p = self.last;
        let cur = self.add(State {
            max: self.nodes[p as usize].max + 1,
            hits: 1,
            ..State::default()
        });
        self.last = cur;
        while p != NONE && self.nodes[p as usize].edges.get(c) == NONE {
            self.nodes[p as usize].edges.set(c, cur);
            p = self.nodes[p as usize].link;
        }
        if p == NONE {
            return;
        } // The new state's default suffix link is the root.
        let q = self.nodes[p as usize].edges.get(c);
        let split = self.nodes[p as usize].max + 1;
        if self.nodes[q as usize].max == split {
            self.nodes[cur as usize].link = q;
            return;
        }
        // Share all prior continuations. Only cur supplies a new endpoint.
        let clone = self.add(State {
            max: split,
            hits: 0,
            ..self.nodes[q as usize].clone()
        });
        while p != NONE && self.nodes[p as usize].edges.get(c) == q {
            self.nodes[p as usize].edges.set(c, clone);
            p = self.nodes[p as usize].link;
        }
        self.nodes[q as usize].link = clone;
        self.nodes[cur as usize].link = clone;
    }
    fn walk(&self, pattern: &[u8]) -> Option<usize> {
        let mut v = 0;
        for &c in pattern {
            let next = self.nodes[v].edges.get(c);
            if next == NONE {
                return None;
            }
            v = next as usize;
        }
        Some(v)
    }
    /// Whether the current prefix contains this contiguous byte pattern.
    #[must_use]
    pub fn contains(&self, pattern: &[u8]) -> bool {
        self.walk(pattern).is_some()
    }

    /// Bucket by maximum length and propagate each count to its suffix parent once.
    #[must_use]
    pub fn finish(mut self) -> Counts<E> {
        let n = self.nodes[self.last as usize].max;
        let mut ends = vec![0usize; n + 1];
        for state in &self.nodes {
            ends[state.max] += 1;
        }
        for i in 1..=n {
            ends[i] += ends[i - 1];
        }
        let mut order = vec![0; self.nodes.len()];
        for (i, node) in self.nodes.iter().enumerate() {
            ends[node.max] -= 1;
            order[ends[node.max]] = i;
        }
        for &v in order[1..].iter().rev() {
            let parent = self.nodes[v].link as usize;
            self.nodes[parent].hits += self.nodes[v].hits;
        }
        // Include the boundary preceding byte zero.
        self.nodes[0].hits += 1;
        Counts(self)
    }
}

impl<E: Edges> Counts<E> {
    /// Build and finalize one text in input order.
    #[must_use]
    pub fn build(text: &[u8]) -> Self {
        let mut builder = Builder::default();
        for &c in text {
            builder.push(c);
        }
        builder.finish()
    }
    /// Count overlapping occurrences. The empty pattern matches at all boundaries.
    #[must_use]
    pub fn count(&self, pattern: &[u8]) -> usize {
        self.0.walk(pattern).map_or(0, |v| self.0.nodes[v].hits)
    }
    /// Return states including root, clones, edges, reserved payload bytes and live buffers.
    #[must_use]
    pub fn stats(&self) -> [usize; 5] {
        let nodes = &self.0.nodes;
        let mut total = [
            nodes.len(),
            nodes.len() - 1 - nodes[self.0.last as usize].max,
            0,
            nodes.capacity() * size_of::<State<E>>(),
            1,
        ];
        for node in nodes {
            let (edges, bytes, buffers) = node.edges.usage();
            total[2] += edges;
            total[3] += bytes;
            total[4] += buffers;
        }
        total
    }
}
