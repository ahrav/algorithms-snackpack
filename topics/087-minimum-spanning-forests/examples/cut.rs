//! A tied triangle, a forced crossing and an isolate.
use topic_087::{METHODS, certify, exhaustive, forest};
fn main() {
    let e = [(0, 1, 1), (0, 2, 1), (1, 2, 1), (2, 3, 2), (1, 3, 4)];
    let expected = exhaustive(5, &e);
    assert_eq!(expected, Some(4));
    for method in METHODS {
        let ids = forest(5, &e, method).unwrap();
        let cost = certify(5, &e, &ids);
        assert_eq!(cost, expected);
        println!("{method:?} {ids:?} cost {}", cost.unwrap());
    }
}
