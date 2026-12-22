#![allow(
    clippy::many_single_char_names,
    reason = "Point labels and vectors match the geometric derivation"
)]
//! Exact planar triangulation inside four fixed, real sites.
//! All triangles wind counterclockwise. Tied diagonals may depend on insertion order.

use std::collections::BTreeSet;

/// Integer Cartesian coordinates, with y increasing upward.
pub type Point = (i16, i16);
/// Indices into the four outer sites followed by the supplied input.
pub type Face = [usize; 3];
/// These four sites remain in the output. They fix its convex hull.
pub const OUTER: [Point; 4] = [(-3000, 0), (0, -2000), (3000, 0), (0, 2000)];

/// Strategies for the same empty open disk contract.
#[derive(Clone, Copy, Debug)]
pub enum Method {
    /// Translate each triangle to the query point. Insert in coordinate order.
    Direct,
    /// Cache an exact circle equation per face. Insert in coordinate order.
    Cached,
    /// Cache equations and insert in a reproducible permutation.
    Shuffled,
}

/// Input rejection before building faces.
#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    /// An interior coordinate lies outside the closed box from -900 to 900.
    Range,
    /// Two interior sites coincide.
    Duplicate,
}

/// Materialized faces and counts of circle tests and removed triangles.
#[derive(Debug, PartialEq, Eq)]
pub struct Mesh {
    /// Includes triangles touching outer sites.
    pub faces: Vec<Face>,
    /// Interior insertion scans only.
    pub tests: u64,
    /// Number of faces removed across all insertions.
    pub removed: u64,
}

type Vec2 = (i128, i128);
fn sub(p: Point, q: Point) -> Vec2 {
    (
        i128::from(p.0) - i128::from(q.0),
        i128::from(p.1) - i128::from(q.1),
    )
}
fn det((x, y): Vec2, (s, t): Vec2) -> i128 {
    x * t - y * s
}
fn sq((x, y): Vec2) -> i128 {
    x * x + y * y
}

/// Signed incircle determinant. Positive means inside for counterclockwise abc.
/// Reverse the sign for clockwise input. Require a noncollinear defining triple.
#[must_use]
pub fn incircle([a, b, c]: [Point; 3], d: Point) -> i128 {
    let [u, v, w] = [a, b, c].map(|p| sub(p, d));
    sq(u) * det(v, w) + sq(v) * det(w, u) + sq(w) * det(u, v)
}

struct Circle {
    origin: Point,
    area: i128,
    x: i128,
    y: i128,
}
impl Circle {
    fn new([a, b, c]: [Point; 3]) -> Self {
        let (u, v) = (sub(b, a), sub(c, a));
        Self {
            origin: a,
            area: det(u, v),
            x: sq(u) * v.1 - sq(v) * u.1,
            y: sq(v) * u.0 - sq(u) * v.0,
        }
    }
    fn contains(&self, p: Point) -> bool {
        let (x, y) = sub(p, self.origin);
        self.x * x + self.y * y > self.area * sq((x, y))
    }
}

fn insert<C>(
    sites: &[Point],
    order: &[usize],
    make: impl Fn([Point; 3]) -> C,
    inside: impl Fn(&C, Point) -> bool,
) -> Mesh {
    let record = |f: Face| (f, make(f.map(|i| sites[i])));
    // Legalize the outer quadrilateral. Only this fixed hull uses the flip.
    let seed = if incircle([sites[0], sites[1], sites[2]], sites[3]) > 0 {
        [[0, 1, 3], [1, 2, 3]]
    } else {
        [[0, 1, 2], [0, 2, 3]]
    };
    let mut live = Vec::with_capacity(2 + 2 * order.len());
    live.extend(seed.map(record));
    let mut rim = BTreeSet::new();
    let (mut tests, mut removed) = (0, 0);
    for &i in order {
        tests += live.len() as u64;
        live.retain(|&([a, b, c], ref circle)| {
            if !inside(circle, sites[i]) {
                return true;
            }
            removed += 1;
            for (p, q) in [(a, b), (b, c), (c, a)] {
                if !rim.remove(&(q, p)) {
                    rim.insert((p, q));
                }
            }
            false
        });
        for &(p, q) in &rim {
            debug_assert!(det(sub(sites[q], sites[p]), sub(sites[i], sites[p])) > 0);
            live.push(record([p, q, i]));
        }
        rim.clear();
    }
    Mesh {
        faces: live.into_iter().map(|(f, _)| f).collect(),
        tests,
        removed,
    }
}

/// Construct the mesh with input identities preserved.
///
/// # Errors
/// Returns [`Error::Range`] first, then [`Error::Duplicate`] for repeated sites.
///
/// ```
/// use topic_085::{build, Method};
/// let m = build(&[(0,0)], Method::Direct).unwrap();
/// assert_eq!((m.tests, m.removed, m.faces.len()), (2,2,4));
/// ```
pub fn build(points: &[Point], method: Method) -> Result<Mesh, Error> {
    if points
        .iter()
        .any(|&(x, y)| x.unsigned_abs() > 900 || y.unsigned_abs() > 900)
    {
        return Err(Error::Range);
    }
    let sites = [&OUTER[..], points].concat();
    let mut order: Vec<_> = (4..sites.len()).collect();
    order.sort_unstable_by_key(|&i| sites[i]);
    if order.windows(2).any(|p| sites[p[0]] == sites[p[1]]) {
        return Err(Error::Duplicate);
    }
    if matches!(method, Method::Shuffled) {
        let mut state = 853_u32;
        for i in (1..order.len()).rev() {
            state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            order.swap(i, state as usize % (i + 1));
        }
    }
    Ok(match method {
        Method::Direct => insert(&sites, &order, |p| p, |t, p| incircle(*t, p) > 0),
        _ => insert(&sites, &order, Circle::new, Circle::contains),
    })
}

/// Exact circumcenter as two numerators and a positive common denominator.
/// Returns `None` for collinear points. This independent construction uses
/// absolute coordinates and a cyclic sum over the three perpendicular bisectors.
#[must_use]
pub fn center(triangle: [Point; 3]) -> Option<[i128; 3]> {
    let [a, b, c] = triangle.map(|(x, y)| (i128::from(x), i128::from(y)));
    let (mut x, mut y, mut d) = (0, 0, 0);
    for (p, q, r) in [(a, b, c), (b, c, a), (c, a, b)] {
        let z = p.0 * p.0 + p.1 * p.1;
        x += z * (q.1 - r.1);
        y += z * (r.0 - q.0);
        d += 2 * p.0 * (q.1 - r.1);
    }
    match d.cmp(&0) {
        std::cmp::Ordering::Equal => None,
        std::cmp::Ordering::Less => Some([-x, -y, -d]),
        std::cmp::Ordering::Greater => Some([x, y, d]),
    }
}

/// Independent certificate for a legal input to [build]. Check exact squared
/// distances, orientation, identity coverage and the oriented boundary.
/// Interior edges must cancel. Positive faces then cover each interior point
/// off the edges once by winding number.
#[must_use]
pub fn valid(points: &[Point], faces: &[Face]) -> bool {
    let sites = [&OUTER[..], points].concat();
    if faces.len() != 2 + 2 * points.len()
        || sites.iter().collect::<BTreeSet<_>>().len() != sites.len()
        || points
            .iter()
            .any(|p| !(-900..=900).contains(&p.0) || !(-900..=900).contains(&p.1))
    {
        return false;
    }
    let mut edges = BTreeSet::new();
    let mut seen = vec![false; sites.len()];
    for &f in faces {
        if f.iter().any(|&i| i >= sites.len()) {
            return false;
        }
        let tri = f.map(|i| sites[i]);
        let [a, b, c] = tri.map(|(x, y)| (i128::from(x), i128::from(y)));
        if a.0 * b.1 + b.0 * c.1 + c.0 * a.1 <= a.1 * b.0 + b.1 * c.0 + c.1 * a.0 {
            return false;
        }
        let Some([x, y, d]) = center(tri) else {
            return false;
        };
        let distance =
            |(u, v): Point| (d * i128::from(u) - x).pow(2) + (d * i128::from(v) - y).pow(2);
        let radius = distance(tri[0]);
        if tri.into_iter().any(|p| distance(p) != radius)
            || sites.iter().any(|&p| distance(p) < radius)
        {
            return false;
        }
        for j in 0..3 {
            seen[f[j]] = true;
            if !edges.insert((f[j], f[(j + 1) % 3])) {
                return false;
            }
        }
    }
    seen.into_iter().all(std::convert::identity)
        && edges
            .iter()
            .filter(|&&(i, j)| !edges.contains(&(j, i)))
            .copied()
            .eq([(0, 1), (1, 2), (2, 3), (3, 0)])
}
