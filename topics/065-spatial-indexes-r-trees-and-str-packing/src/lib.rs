//! Closed rectangle queries over integer segments.
#![forbid(unsafe_code)]

const CAPACITY: usize = 8;
const MIN_FILL: usize = CAPACITY / 2;

/// A closed axis-aligned integer rectangle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rect {
    x0: i32,
    y0: i32,
    x1: i32,
    y1: i32,
}

impl Rect {
    /// Normalize the two given corners. Points and lines are valid rectangles.
    #[must_use]
    pub fn new(a: (i32, i32), b: (i32, i32)) -> Self {
        Self {
            x0: a.0.min(b.0),
            y0: a.1.min(b.1),
            x1: a.0.max(b.0),
            y1: a.1.max(b.1),
        }
    }

    fn overlaps(self, other: Self) -> bool {
        self.x0 <= other.x1 && other.x0 <= self.x1 && self.y0 <= other.y1 && other.y0 <= self.y1
    }

    fn union(self, other: Self) -> Self {
        Self {
            x0: self.x0.min(other.x0),
            y0: self.y0.min(other.y0),
            x1: self.x1.max(other.x1),
            y1: self.y1.max(other.y1),
        }
    }

    fn area(self) -> i128 {
        (i128::from(self.x1) - i128::from(self.x0)) * (i128::from(self.y1) - i128::from(self.y0))
    }

    fn enlargement(self, other: Self) -> i128 {
        self.union(other).area() - self.area()
    }

    fn center_key(self, horizontal: bool) -> i64 {
        let (lo, hi) = if horizontal {
            (self.x0, self.x1)
        } else {
            (self.y0, self.y1)
        };
        i64::from(lo) + i64::from(hi)
    }
}

/// A closed integer line segment. Identical endpoints form a point.
#[derive(Clone, Copy, Debug)]
pub struct Segment {
    start: (i32, i32),
    end: (i32, i32),
    bounds: Rect,
}

impl Segment {
    /// Build a segment from two endpoints, with either endpoint order.
    #[must_use]
    pub fn new(a: (i32, i32), b: (i32, i32)) -> Self {
        let (start, end) = if a.0 <= b.0 { (a, b) } else { (b, a) };
        Self {
            start,
            end,
            bounds: Rect::new(start, end),
        }
    }

    // The segment has already passed the bounding-box test.
    fn intersects(self, window: Rect) -> bool {
        let (x, y) = self.start;
        let dx = i128::from(self.end.0) - i128::from(x);
        if dx == 0 {
            return true;
        }
        let dy = i128::from(self.end.1) - i128::from(y);
        let lo = x.max(window.x0);
        let hi = self.end.0.min(window.x1);
        let scaled_y = |edge| i128::from(y) * dx + dy * (i128::from(edge) - i128::from(x));
        let a = scaled_y(lo);
        let b = scaled_y(hi);
        a.min(b) <= i128::from(window.y1) * dx && a.max(b) >= i128::from(window.y0) * dx
    }
}

struct Entry<T> {
    bounds: Rect,
    value: T,
}

enum Node {
    Leaf(Vec<Entry<usize>>),
    Branch(Vec<Entry<Node>>),
}

fn enclosing<T>(entries: &[Entry<T>]) -> Rect {
    entries[1..]
        .iter()
        .fold(entries[0].bounds, |bounds, entry| {
            bounds.union(entry.bounds)
        })
}

fn split<T>(entries: &mut Vec<Entry<T>>) -> Vec<Entry<T>> {
    let mut seeds = (0, 1);
    let mut most_waste = i128::MIN;
    for i in 0..entries.len() - 1 {
        for j in i + 1..entries.len() {
            let a = entries[i].bounds;
            let b = entries[j].bounds;
            let waste = a.union(b).area() - a.area() - b.area();
            if waste > most_waste {
                (seeds, most_waste) = ((i, j), waste);
            }
        }
    }
    let mut pending = std::mem::replace(entries, Vec::with_capacity(CAPACITY + 1));
    let seed_b = pending.swap_remove(seeds.1);
    let seed_a = pending.swap_remove(seeds.0);
    let (mut a, mut b) = (seed_a.bounds, seed_b.bounds);
    entries.push(seed_a);
    let mut other = Vec::with_capacity(CAPACITY + 1);
    other.push(seed_b);
    while !pending.is_empty() {
        if entries.len() + pending.len() == MIN_FILL {
            entries.append(&mut pending);
            break;
        }
        if other.len() + pending.len() == MIN_FILL {
            other.append(&mut pending);
            break;
        }
        let (i, entry) = pending
            .iter()
            .enumerate()
            .max_by_key(|(_, entry)| {
                (a.enlargement(entry.bounds) - b.enlargement(entry.bounds)).abs()
            })
            .expect("pending entries");
        let left = (a.enlargement(entry.bounds), a.area(), entries.len());
        let right = (b.enlargement(entry.bounds), b.area(), other.len());
        let entry = pending.swap_remove(i);
        if left <= right {
            a = a.union(entry.bounds);
            entries.push(entry);
        } else {
            b = b.union(entry.bounds);
            other.push(entry);
        }
    }
    other
}

impl Node {
    fn bounds(&self) -> Rect {
        match self {
            Self::Leaf(entries) => enclosing(entries),
            Self::Branch(entries) => enclosing(entries),
        }
    }

    fn insert(&mut self, entry: Entry<usize>) -> Option<Self> {
        match self {
            Self::Leaf(entries) => {
                entries.push(entry);
                (entries.len() > CAPACITY).then(|| Self::Leaf(split(entries)))
            }
            Self::Branch(children) => {
                let next = children
                    .iter_mut()
                    .min_by_key(|child| {
                        (child.bounds.enlargement(entry.bounds), child.bounds.area())
                    })
                    .expect("nonempty branch");
                let sibling = next.value.insert(entry);
                next.bounds = next.value.bounds();
                if let Some(sibling) = sibling {
                    children.push(sibling.into_entry());
                }
                (children.len() > CAPACITY).then(|| Self::Branch(split(children)))
            }
        }
    }

    fn into_entry(self) -> Entry<Self> {
        Entry {
            bounds: self.bounds(),
            value: self,
        }
    }

    fn visit<const COUNT: bool>(
        &self,
        window: Rect,
        counts: &mut Counts,
        candidate: &mut impl FnMut(usize),
    ) {
        match self {
            Self::Leaf(entries) => {
                for entry in entries {
                    if COUNT {
                        counts.object_boxes += 1;
                    }
                    if entry.bounds.overlaps(window) {
                        candidate(entry.value);
                    }
                }
            }
            Self::Branch(children) => {
                for child in children {
                    if COUNT {
                        counts.node_boxes += 1;
                    }
                    if child.bounds.overlaps(window) {
                        child.value.visit::<COUNT>(window, counts, candidate);
                    }
                }
            }
        }
    }
}

fn pack_level<T>(
    mut entries: Vec<Entry<T>>,
    make_node: impl Fn(Vec<Entry<T>>) -> Node,
) -> Vec<Entry<Node>> {
    let groups = entries.len().div_ceil(CAPACITY);
    let root = groups.isqrt();
    let slices = root + usize::from(root * root < groups);
    entries.sort_by_key(|entry| entry.bounds.center_key(true));
    for slab in entries.chunks_mut(slices * CAPACITY) {
        slab.sort_by_key(|entry| entry.bounds.center_key(false));
    }
    let mut remaining = entries.into_iter();
    (0..groups)
        .map(|_| make_node(remaining.by_ref().take(CAPACITY).collect()).into_entry())
        .collect()
}

/// How an immutable collection is searched.
#[derive(Clone, Copy, Debug)]
pub enum Method {
    /// A contiguous scan of object boxes.
    Scan,
    /// An R-tree built by appending records individually.
    Incremental,
    /// An R-tree packed from a batch by Sort-Tile-Recursive.
    Str,
}

/// Work counters for one query, excluding output allocation.
#[derive(Default, Debug, PartialEq, Eq)]
pub struct Counts {
    /// Node box tests, including the root if present.
    pub node_boxes: usize,
    /// Stored object box tests.
    pub object_boxes: usize,
    /// Object boxes that overlap the query.
    pub candidates: usize,
    /// Candidate geometries that intersect the query.
    pub hits: usize,
}

/// A search index over a fixed slice. Slice positions are stable row IDs.
pub struct Index<'a> {
    segments: &'a [Segment],
    root: Option<Entry<Node>>,
}

impl<'a> Index<'a> {
    /// Build the chosen representation. Incremental construction preserves input order.
    #[must_use]
    pub fn new(segments: &'a [Segment], method: Method) -> Self {
        let entries = || {
            segments.iter().enumerate().map(|(id, segment)| Entry {
                bounds: segment.bounds,
                value: id,
            })
        };
        let root = match method {
            Method::Incremental if !segments.is_empty() => {
                let mut root = Node::Leaf(Vec::with_capacity(CAPACITY + 1));
                for entry in entries() {
                    if let Some(sibling) = root.insert(entry) {
                        root = Node::Branch(vec![root.into_entry(), sibling.into_entry()]);
                    }
                }
                Some(root.into_entry())
            }
            Method::Str if !segments.is_empty() => {
                let mut level = pack_level(entries().collect(), Node::Leaf);
                while level.len() > 1 {
                    level = pack_level(level, Node::Branch);
                }
                level.pop()
            }
            _ => None,
        };
        Self { segments, root }
    }

    fn visit<const COUNT: bool>(&self, window: Rect, mut emit: impl FnMut(usize, bool)) -> Counts {
        let mut counts = Counts::default();
        let mut work = Counts::default();
        let mut candidate = |id: usize| {
            let hit = self.segments[id].intersects(window);
            if COUNT {
                counts.candidates += 1;
                counts.hits += usize::from(hit);
            }
            emit(id, hit);
        };
        if let Some(root) = &self.root {
            work.node_boxes = usize::from(COUNT);
            if root.bounds.overlaps(window) {
                root.value.visit::<COUNT>(window, &mut work, &mut candidate);
            }
        } else {
            work.object_boxes = if COUNT { self.segments.len() } else { 0 };
            for (id, segment) in self.segments.iter().enumerate() {
                if segment.bounds.overlaps(window) {
                    candidate(id);
                }
            }
        }
        work.candidates = counts.candidates;
        work.hits = counts.hits;
        work
    }

    /// Visit each intersecting row ID once. Order depends on the representation.
    pub fn query(&self, window: Rect, mut hit: impl FnMut(usize)) {
        self.visit::<false>(window, |id, matches| {
            if matches {
                hit(id);
            }
        });
    }

    /// Visit candidate row IDs with their exact match flags, and count the search work.
    pub fn inspect(&self, window: Rect, candidate: impl FnMut(usize, bool)) -> Counts {
        self.visit::<true>(window, candidate)
    }
}

/// Independent rectangle candidate and segment geometry reference functions.
pub mod reference {
    use super::{Rect, Segment};

    /// Recompute the box from endpoints and test the two interval intersections.
    #[must_use]
    pub fn candidate(segment: Segment, rect: Rect) -> bool {
        let (a, b) = (segment.start, segment.end);
        a.0.max(b.0).min(rect.x1) >= a.0.min(b.0).max(rect.x0)
            && a.1.max(b.1).min(rect.y1) >= a.1.min(b.1).max(rect.y0)
    }

    /// Test endpoints and the intersection of the segment with each rectangle edge.
    #[must_use]
    pub fn intersects(segment: Segment, rect: Rect) -> bool {
        type Point = (i32, i32);
        fn orientation(a: Point, b: Point, c: Point) -> i128 {
            let delta = |x, y| i128::from(x) - i128::from(y);
            delta(b.0, a.0) * delta(c.1, a.1) - delta(b.1, a.1) * delta(c.0, a.0)
        }
        fn between(a: Point, b: Point, p: Point) -> bool {
            p.0 >= a.0.min(b.0) && p.0 <= a.0.max(b.0) && p.1 >= a.1.min(b.1) && p.1 <= a.1.max(b.1)
        }
        fn meets(start: Point, end: Point, edge_start: Point, edge_end: Point) -> bool {
            let turn_start = orientation(start, end, edge_start);
            let turn_end = orientation(start, end, edge_end);
            let edge_turn_start = orientation(edge_start, edge_end, start);
            let edge_turn_end = orientation(edge_start, edge_end, end);
            let opposite =
                |left: i128, right: i128| (left < 0 && right > 0) || (left > 0 && right < 0);
            (opposite(turn_start, turn_end) && opposite(edge_turn_start, edge_turn_end))
                || (turn_start == 0 && between(start, end, edge_start))
                || (turn_end == 0 && between(start, end, edge_end))
                || (edge_turn_start == 0 && between(edge_start, edge_end, start))
                || (edge_turn_end == 0 && between(edge_start, edge_end, end))
        }
        let lower = (rect.x0, rect.y0);
        let upper = (rect.x1, rect.y1);
        let (a, b) = (segment.start, segment.end);
        if between(lower, upper, a) || between(lower, upper, b) {
            return true;
        }
        let corners = [lower, (rect.x0, rect.y1), upper, (rect.x1, rect.y0), lower];
        corners.windows(2).any(|edge| meets(a, b, edge[0], edge[1]))
    }
}
