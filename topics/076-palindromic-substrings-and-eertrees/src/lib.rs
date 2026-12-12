//! Exact palindrome summaries and online distinct counts for byte strings.
use std::{collections::BTreeSet, ops::Range};

/// All nonempty intervals, including overlaps. Empty input gives zero and 0..0.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Summary {
    /// Earliest longest half-open byte interval.
    pub longest: Range<usize>,
    /// Number of matching intervals. A byte slice's triangular count fits u128.
    pub occurrences: u128,
}

impl Summary {
    fn add(&mut self, span: Range<usize>, count: usize) {
        self.occurrences += count as u128;
        if span.len() > self.longest.len()
            || (span.len() == self.longest.len() && span.start < self.longest.start)
        {
            self.longest = span;
        }
    }
}

/// Independent small oracle. Reverse every interval and retain its contents once.
#[must_use]
pub fn enumerate(s: &[u8]) -> (Summary, Vec<usize>) {
    let mut found = BTreeSet::new();
    let mut counts = Vec::new();
    let mut best = 0..0;
    let mut occurrences = 0;
    for end in 1..=s.len() {
        for start in 0..end {
            let part = &s[start..end];
            if part.iter().eq(part.iter().rev()) {
                found.insert(part);
                occurrences += 1;
                if part.len() > best.len() {
                    best = start..end;
                }
            }
        }
        counts.push(found.len());
    }
    (
        Summary {
            longest: best,
            occurrences,
        },
        counts,
    )
}

/// Expand each byte and gap independently, using constant extra space.
#[must_use]
pub fn expand(s: &[u8]) -> Summary {
    let mut out = Summary::default();
    for i in 0..s.len() {
        for odd in [false, true] {
            let (mut left, mut right) = (i, i + usize::from(odd));
            while left > 0 && right < s.len() && s[left - 1] == s[right] {
                left -= 1;
                right += 1;
            }
            out.add(left..right, right - i);
        }
    }
    out
}

/// Manacher's odd (true, center included) or even (false, gap before i) radii.
/// Each entry counts all nonempty palindromes at that center.
#[must_use]
pub fn radii(s: &[u8], odd: bool) -> Vec<usize> {
    let middle = usize::from(odd);
    let mut result = vec![0; s.len()];
    let (mut left, mut right) = (0, 0);
    for i in 0..s.len() {
        let mut r = if i < right {
            let reflected = left + (right - i) - middle;
            result[reflected].min(right - i)
        } else {
            middle
        };
        while r < i + middle && i + r < s.len() && s[i + middle - 1 - r] == s[i + r] {
            r += 1;
        }
        result[i] = r;
        if i + r > right {
            left = i + middle - r;
            right = i + r;
        }
    }
    result
}

/// Reduce one parity at a time. Each pass reuses the rightmost verified interval.
#[must_use]
pub fn manacher(s: &[u8]) -> Summary {
    let mut out = Summary::default();
    for odd in [false, true] {
        for (i, r) in radii(s, odd).into_iter().enumerate() {
            out.add(i + usize::from(odd) - r..i + r, r);
        }
    }
    out
}

/// Baseline for online counts. Test each suffix and copy matching values into a set.
#[must_use]
pub fn suffix_set(s: &[u8]) -> Vec<usize> {
    let mut set = BTreeSet::new();
    let mut out = Vec::with_capacity(s.len());
    for end in 1..=s.len() {
        for start in 0..end {
            let bytes = &s[start..end];
            if (0..bytes.len() / 2).all(|i| bytes[i] == bytes[bytes.len() - 1 - i]) {
                set.insert(bytes.to_vec());
            }
        }
        out.push(set.len());
    }
    out
}

// Index zero doubles as the virtual -1 root and the end of an edge list.
// Only positive-length nodes appear as edge destinations. Index one is empty.
#[derive(Default)]
struct Node {
    len: usize,
    link: usize,
    depth: usize,
    first: usize,
    sibling: usize,
    label: u8,
}

/// Append-only palindromic tree. Edges share one arena with the nodes.
pub struct Tree {
    text: Vec<u8>,
    nodes: Vec<Node>,
    last: usize,
    summary: Summary,
}

impl Tree {
    /// Reserve for an expected stream length. A larger stream grows normally.
    ///
    /// # Panics
    /// Panics if the requested capacity exceeds the vector limit.
    #[must_use]
    pub fn with_capacity(n: usize) -> Self {
        let mut nodes = Vec::with_capacity(n.saturating_add(2));
        nodes.push(Node::default());
        nodes.push(Node::default());
        Self {
            text: Vec::with_capacity(n),
            nodes,
            last: 1,
            summary: Summary::default(),
        }
    }

    fn extendible(&self, mut id: usize, b: u8) -> usize {
        while id != 0 {
            let len = self.nodes[id].len;
            if len < self.text.len() && self.text[self.text.len() - 1 - len] == b {
                break;
            }
            id = self.nodes[id].link;
        }
        id
    }

    fn edge(&self, id: usize, b: u8) -> usize {
        let mut child = self.nodes[id].first;
        while child != 0 && self.nodes[child].label != b {
            child = self.nodes[child].sibling;
        }
        child
    }

    /// Append one byte and return the distinct count so far.
    pub fn push(&mut self, b: u8) -> usize {
        let parent = self.extendible(self.last, b);
        let mut id = self.edge(parent, b);
        if id == 0 {
            let (len, link) = if parent == 0 {
                (1, 1)
            } else {
                let shorter = self.extendible(self.nodes[parent].link, b);
                let target = self.edge(shorter, b);
                // This proper suffix already appeared as a prefix.
                debug_assert!(target > 1);
                (self.nodes[parent].len + 2, target)
            };
            id = self.nodes.len();
            self.nodes.push(Node {
                len,
                link,
                depth: self.nodes[link].depth + 1,
                first: 0,
                sibling: self.nodes[parent].first,
                label: b,
            });
            self.nodes[parent].first = id;
        }
        self.last = id;
        self.text.push(b);
        let end = self.text.len();
        self.summary
            .add(end - self.nodes[id].len..end, self.nodes[id].depth);
        self.nodes.len() - 2
    }

    /// Current summary, including earlier matches outside the longest suffix.
    #[must_use]
    pub fn summary(&self) -> &Summary {
        &self.summary
    }

    /// Retained vector capacity in bytes, excluding allocator metadata and input.
    #[must_use]
    pub fn heap_bytes(&self) -> usize {
        self.nodes.capacity() * size_of::<Node>() + self.text.capacity()
    }
}

/// Return a summary without materializing the per-prefix outputs.
#[must_use]
pub fn tree_summary(s: &[u8]) -> Summary {
    let mut tree = Tree::with_capacity(s.len());
    for &byte in s {
        tree.push(byte);
    }
    tree.summary
}

/// Emit a distinct count after each byte using the append-only tree.
#[must_use]
pub fn tree_counts(s: &[u8]) -> Vec<usize> {
    let mut tree = Tree::with_capacity(s.len());
    s.iter().map(|&b| tree.push(b)).collect()
}
