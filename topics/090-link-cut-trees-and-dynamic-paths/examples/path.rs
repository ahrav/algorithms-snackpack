//! Change one edge and read both orders.
use topic_090::{
    Forest, Map, Method,
    Op::{Cut, Link, Path},
    Reply,
};
fn main() {
    let mut tree = Forest::new(
        &[Map(1, 1), Map(2, 0), Map(1, 3), Map(4, 0)],
        Method::LinkCut,
    );
    for op in [Link(0, 1), Link(1, 2), Link(1, 3)] {
        assert_eq!(tree.step(op), Reply::Edited(true));
    }
    for (op, expected) in [
        (Cut(0, 2), [Some(7), Some(9)]),
        (Cut(1, 2), [None, None]),
        (Link(3, 2), [Some(19), Some(33)]),
    ] {
        assert_eq!(tree.step(op), Reply::Edited(!matches!(op, Cut(0, 2))));
        let results = [Path(0, 2), Path(2, 0)].map(|q| match tree.step(q) {
            Reply::Value(m) => m.map(|f| f.apply(1)),
            Reply::Edited(_) => unreachable!(),
        });
        assert_eq!(results, expected);
        println!("{op:?} {results:?}");
    }
}
