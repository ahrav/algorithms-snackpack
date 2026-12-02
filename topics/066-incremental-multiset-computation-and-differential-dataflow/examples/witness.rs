//! Replay the lesson's two-sided batch and its subsequent retraction.

use incremental_multiset::{JoinCount, Method, Update};

fn main() {
    let mut join = JoinCount::new(vec![[2, 3], [1, 0]], 0);
    let before = join.total();
    let after = join.apply(
        Method::Raw,
        &[Update {
            key: 0,
            left: 2,
            right: -1,
        }],
    );
    let retracted = join.apply(
        Method::Raw,
        &[Update {
            key: 0,
            left: 0,
            right: -2,
        }],
    );
    assert_eq!([before, after, retracted], [6, 8, 0]);
    println!("{before}, {after}, {retracted}");
}
