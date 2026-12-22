//! Check one flip, its inverse, an outside point and a tie.
use topic_085::incircle;

fn main() {
    let (a, b, c, d) = ((-3, 0), (0, -2), (3, 0), (0, 2));
    assert_eq!(incircle([a, b, c], d), 120);
    assert_eq!(incircle([a, c, b], d), -120);
    assert_eq!(incircle([a, b, d], c), -120);
    assert_eq!(incircle([b, c, d], a), -120);
    assert_eq!(incircle([a, b, c], (0, 5)), -42);
    assert_eq!(incircle([(-2, 0), b, (2, 0)], d), 0);
    println!("AC +120   BD -120,-120   square 0");
}
