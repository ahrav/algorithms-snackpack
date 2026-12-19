//! Exact orientation and corner-only hulls for signed 32-bit Cartesian points.
use std::cmp::Ordering::{self, Equal, Greater, Less};

/// Cartesian coordinates, positive y upward.
pub type Point = (i32, i32);
/// Ordered points A, B, C.
pub type Triple = [Point; 3];

/// Positive (greater) means a counterclockwise turn. Widen before subtraction.
///
/// ```
/// use topic_083::wide;
/// assert!(wide([(0,0), (1,0), (1,1)]).is_gt());
/// ```
#[must_use]
pub fn wide([a, b, c]: Triple) -> Ordering {
    let dx = i128::from(b.0) - i128::from(a.0);
    let dy = i128::from(b.1) - i128::from(a.1);
    let ex = i128::from(c.0) - i128::from(a.0);
    let ey = i128::from(c.1) - i128::from(a.1);
    (dx * ey).cmp(&(dy * ex))
}

/// Strict order survives rounding. Equal products require a fresh exact test.
/// The four differences are exact for this input type.
#[must_use]
pub fn screen([a, b, c]: Triple) -> Option<Ordering> {
    let left = (f64::from(b.0) - f64::from(a.0)) * (f64::from(c.1) - f64::from(a.1));
    let right = (f64::from(b.1) - f64::from(a.1)) * (f64::from(c.0) - f64::from(a.0));
    if left > right {
        Some(Greater)
    } else if left < right {
        Some(Less)
    } else {
        None
    }
}

/// Resolve rounded ties using the original inputs.
#[must_use]
pub fn filtered(t: Triple) -> Ordering {
    screen(t).unwrap_or_else(|| wide(t))
}

/// Independent signed area expansion. Each product of two i32 values fits i64.
#[must_use]
pub fn area([a, b, c]: Triple) -> Ordering {
    let product = |x, y| i128::from(i64::from(x) * i64::from(y));
    let forward = product(a.0, b.1) + product(b.0, c.1) + product(c.0, a.1);
    let reverse = product(a.1, b.0) + product(b.1, c.0) + product(c.1, a.0);
    forward.cmp(&reverse)
}

/// Return the distinct extreme vertices counterclockwise from the least point.
/// Supply a signed turn test with the convention of [wide].
#[must_use]
pub fn hull(input: &[Point], mut turn: impl FnMut(Triple) -> Ordering) -> Vec<Point> {
    let mut points = input.to_vec();
    points.sort_unstable();
    points.dedup();
    if points.len() <= 2 {
        return points;
    }
    let mut result = Vec::with_capacity(points.len() + 1);
    for reverse in [false, true] {
        let start = result.len();
        for i in 0..points.len() {
            let p = points[if reverse { points.len() - 1 - i } else { i }];
            while result.len() >= start + 2 {
                let n = result.len();
                if turn([result[n - 2], result[n - 1], p]) == Greater {
                    break;
                }
                result.pop();
            }
            result.push(p);
        }
        result.pop();
    }
    result
}

/// Reference boundary walk. Select a supporting edge by scanning every point.
/// Prefer the far endpoint along a straight edge. Takes O(n h) for h corners.
#[must_use]
pub fn walk(input: &[Point]) -> Vec<Point> {
    let Some(&first) = input.iter().min() else {
        return vec![];
    };
    let mut result = vec![first];
    let mut from = first;
    loop {
        let distance = |p: Point| {
            let x = i128::from(p.0) - i128::from(from.0);
            let y = i128::from(p.1) - i128::from(from.1);
            x * x + y * y
        };
        let mut to = from;
        for &p in input {
            let sign = area([from, to, p]);
            if sign == Less || (sign == Equal && distance(p) > distance(to)) {
                to = p;
            }
        }
        if to == first {
            return result;
        }
        result.push(to);
        from = to;
    }
}
