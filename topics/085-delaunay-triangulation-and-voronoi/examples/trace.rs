#![allow(
    clippy::many_single_char_names,
    reason = "Point labels and vectors match the geometric derivation"
)]
//! Check one flip, its inverse, an outside point and a tie.
type Point = (i128, i128);
fn incircle(a: Point, b: Point, c: Point, d: Point) -> i128 {
    let [u, v, w] = [a, b, c].map(|(x, y)| (x - d.0, y - d.1));
    let norm = |(x, y): Point| x * x + y * y;
    let cross = |(x, y): Point, (s, t): Point| x * t - y * s;
    norm(u) * cross(v, w) + norm(v) * cross(w, u) + norm(w) * cross(u, v)
}
fn main() {
    let (a, b, c, d) = ((-3, 0), (0, -2), (3, 0), (0, 2));
    assert_eq!(incircle(a, b, c, d), 120);
    assert_eq!(incircle(a, c, b, d), -120);
    assert_eq!(incircle(a, b, d, c), -120);
    assert_eq!(incircle(b, c, d, a), -120);
    assert_eq!(incircle(a, b, c, (0, 5)), -42);
    assert_eq!(incircle((-2, 0), b, (2, 0), d), 0);
    println!("AC +120   BD -120,-120   square 0");
}
