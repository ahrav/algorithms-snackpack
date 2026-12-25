//! Read the digits along both orientations, then change A.
use topic_089::{Map, Method, Paths};
fn main() {
    for method in [Method::Walk, Method::Blocks, Method::Tree] {
        let mut paths = Paths::new(
            &[0, 0, 0, 1, 1, 2, 2],
            &[1, 2, 3, 4, 5, 6, 7].map(|x| Map(10, x)),
            method,
        )
        .unwrap();
        let a = paths.query(3, 6).1;
        let b = paths.query(6, 3).1;
        paths.set(0, Map(10, 9));
        let c = paths.query(3, 6).1;
        assert_eq!((a, b, c), (42137, 73124, 42937));
        println!("{method:?} {a} {b} {c}");
    }
}
