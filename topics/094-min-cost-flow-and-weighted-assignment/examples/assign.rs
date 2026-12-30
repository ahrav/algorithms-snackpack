//! Compare both assignments and test the unused price.
use topic_094::{enumerate, hungarian, valid_assignment, via_flow};
fn main() {
    let mut c = vec![vec![Some(1), Some(3)], vec![Some(2), Some(10)]];
    let original = hungarian(&c).unwrap();
    for price in [10, 4, 3] {
        c[1][1] = Some(price);
        let best = enumerate(&c).unwrap().cost;
        assert_eq!(hungarian(&c).unwrap().cost, best);
        assert_eq!(via_flow(&c).unwrap().cost, best);
        println!(
            "BY={price} best={best} original_proof={}",
            valid_assignment(&c, &original)
        );
    }
}
