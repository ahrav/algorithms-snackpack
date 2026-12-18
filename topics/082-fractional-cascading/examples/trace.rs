//! Reproduce the two boundary cases.
use topic_082::{Cascade, oracle};
fn main() {
    let rows = [vec![1, 9], vec![2, 5, 5, 8], vec![0, 4, 5, 5, 7, 10]];
    let index = Cascade::build(&rows);
    for q in [5, 6] {
        let mut out = [0; 3];
        index.query(q, &mut out);
        assert_eq!(out.as_slice(), oracle(&rows, q));
        println!("q={q} {out:?}");
    }
}
