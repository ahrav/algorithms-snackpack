//! Report closed segment contacts once per unordered pair of input positions.
use std::{cmp::Ordering, collections::BTreeMap};

type Point = (i16, i16);
/// Endpoints stored in increasing horizontal order.
#[derive(Clone, Copy, Debug)]
pub struct Segment(Point, Point);

impl Segment {
    /// Accept either endpoint order. Vertical and zero-length inputs return None.
    #[must_use]
    pub fn new(a: Point, b: Point) -> Option<Self> {
        match a.0.cmp(&b.0) {
            Ordering::Less => Some(Self(a, b)),
            Ordering::Greater => Some(Self(b, a)),
            Ordering::Equal => None,
        }
    }
}

/// Unsorted pairs with smaller ID first. Counts include only algorithm work.
#[derive(Debug, Default)]
pub struct Report {
    /// Materialized result, with multiplicity visible.
    pub pairs: Vec<(usize, usize)>,
    /// Pair tests, including unsuccessful neighbor probes.
    pub probes: usize,
    /// Distinct point events consumed by the ordered sweep.
    pub events: usize,
    /// Maximum number of simultaneous entries observed in the status vector.
    pub peak: usize,
    /// Number of pairs visited inside incident blocks, including repeated overlaps.
    pub visits: usize,
}

impl Report {
    fn emit(&mut self, i: usize, j: usize) {
        self.pairs.push((i.min(j), i.max(j)));
    }
}

/// Independent model. Two closed bounding boxes must overlap and neither
/// supporting line may put both opposite endpoints strictly on one side.
#[must_use]
pub fn all_pairs(input: &[Segment]) -> Report {
    fn turn(Segment(a, b): Segment, left: Point) -> i64 {
        let delta = |a: i16, b: i16| i64::from(a) - i64::from(b);
        (delta(b.0, a.0) * delta(left.1, a.1) - delta(b.1, a.1) * delta(left.0, a.0)).signum()
    }
    let mut report = Report::default();
    for (i, &a) in input.iter().enumerate() {
        for (j, &b) in input.iter().enumerate().skip(i + 1) {
            report.probes += 1;
            let Segment(left, right) = a;
            let Segment(other_left, other_right) = b;
            if right.0 >= other_left.0
                && other_right.0 >= left.0
                && left.1.max(right.1) >= other_left.1.min(other_right.1)
                && other_left.1.max(other_right.1) >= left.1.min(right.1)
                && turn(a, other_left) * turn(a, other_right) <= 0
                && turn(b, left) * turn(b, right) <= 0
            {
                report.emit(i, j);
            }
        }
    }
    report
}

/// Sort by left endpoint. At both ends of the shared interval compare
/// line heights by interpolation. An affine difference crosses zero iff
/// its endpoint signs differ or one is zero.
#[must_use]
pub fn spans(input: &[Segment]) -> Report {
    fn height(Segment(a, b): Segment, x: i16) -> (i64, i64) {
        let x = i64::from(x);
        let left = i64::from(a.0);
        let right = i64::from(b.0);
        (
            (right - x) * i64::from(a.1) + (x - left) * i64::from(b.1),
            right - left,
        )
    }
    let mut ids: Vec<_> = (0..input.len()).collect();
    ids.sort_unstable_by_key(|&i| input[i].0.0);
    let mut report = Report::default();
    for (pos, &i) in ids.iter().enumerate() {
        let a = input[i];
        for &j in &ids[pos + 1..] {
            let b = input[j];
            if b.0.0 > a.1.0 {
                break;
            }
            report.probes += 1;
            let sign = |x| {
                let (first, width) = height(a, x);
                let (second, other_width) = height(b, x);
                (first * other_width - second * width).signum()
            };
            if sign(b.0.0) * sign(a.1.0.min(b.1.0)) <= 0 {
                report.emit(i, j);
            }
        }
    }
    report
}

// Positive common denominator. Equivalent fractions share a queue entry.
#[derive(Copy, Clone)]
struct Event {
    x: i128,
    y: i128,
    d: i128,
}
impl From<Point> for Event {
    fn from((x, y): Point) -> Self {
        Self {
            x: x.into(),
            y: y.into(),
            d: 1,
        }
    }
}
impl Ord for Event {
    fn cmp(&self, b: &Self) -> Ordering {
        (self.x * b.d)
            .cmp(&(b.x * self.d))
            .then_with(|| (self.y * b.d).cmp(&(b.y * self.d)))
    }
}
impl PartialOrd for Event {
    fn partial_cmp(&self, b: &Self) -> Option<Ordering> {
        Some(self.cmp(b))
    }
}
impl PartialEq for Event {
    fn eq(&self, b: &Self) -> bool {
        self.cmp(b).is_eq()
    }
}
impl Eq for Event {}

// y * width = rise * x + offset
#[derive(Clone, Copy)]
struct Line {
    width: i128,
    rise: i128,
    offset: i128,
    end: i128,
}
impl Line {
    fn new(Segment(a, b): Segment) -> Self {
        let width = i128::from(b.0) - i128::from(a.0);
        let rise = i128::from(b.1) - i128::from(a.1);
        Self {
            width,
            rise,
            offset: i128::from(a.1) * width - i128::from(a.0) * rise,
            end: b.0.into(),
        }
    }
    fn slope(self, b: Self) -> Ordering {
        (self.rise * b.width).cmp(&(b.rise * self.width))
    }
    fn side(self, p: Event) -> Ordering {
        (self.rise * p.x + self.offset * p.d).cmp(&(p.y * self.width))
    }
    fn next(self, other: Self, current: Event) -> Option<Event> {
        let mut d = self.rise * other.width - other.rise * self.width;
        if d == 0 {
            return None;
        }
        let mut x = other.offset * self.width - self.offset * other.width;
        let mut y = self.rise * other.offset - other.rise * self.offset;
        if d < 0 {
            d = -d;
            x = -x;
            y = -y;
        }
        let hit = Event { x, y, d };
        // Both neighbors already started. A straight pair meets at most once.
        (hit > current && x <= self.end.min(other.end) * d).then_some(hit)
    }
}

/// Bentley-Ottmann event discovery with vector status. Moving suffixes can
/// cost linear time. Every point collects all incident segments together.
#[must_use]
pub fn sweep(input: &[Segment]) -> Report {
    let mut queue = BTreeMap::<Event, Vec<usize>>::new();
    let mut lines = Vec::with_capacity(input.len());
    for (i, &s) in input.iter().enumerate() {
        lines.push(Line::new(s));
        queue.entry(s.0.into()).or_default().push(i);
        queue.entry(s.1.into()).or_default();
    }
    let mut status: Vec<usize> = Vec::with_capacity(input.len());
    let mut r = Report::default();
    while let Some((p, mut group)) = queue.pop_first() {
        r.events += 1;
        let lo = status.partition_point(|&i| lines[i].side(p).is_lt());
        let hi = lo + status[lo..].partition_point(|&i| !lines[i].side(p).is_gt());
        let starts = group.len();
        group.extend_from_slice(&status[lo..hi]);
        for (pos, &i) in group.iter().enumerate() {
            for &j in &group[pos + 1..] {
                r.visits += 1;
                // Old collinear pairs met when the second one arrived.
                if pos < starts || !lines[i].slope(lines[j]).is_eq() {
                    r.emit(i, j);
                }
            }
        }
        group.retain(|&i| lines[i].end * p.d > p.x);
        group.sort_unstable_by(|&i, &j| lines[i].slope(lines[j]).then(i.cmp(&j)));
        let right = lo + group.len();
        status.splice(lo..hi, group);
        r.peak = r.peak.max(status.len());
        let mut check = |k: usize| {
            if k > 0 && k < status.len() {
                r.probes += 1;
                if let Some(hit) = lines[status[k - 1]].next(lines[status[k]], p) {
                    queue.entry(hit).or_default();
                }
            }
        };
        check(lo);
        if right != lo {
            check(right);
        }
    }
    r
}
