//! Reproduce the four requests and inspect their endpoint costs.
use topic_091::{Batch, Plan};
fn main() {
    let batch = Batch::new(
        &[0, 1, 0, 2, 1, 3, 3, 0],
        4,
        &[(5, 7), (0, 4), (4, 8), (2, 6)],
    )
    .unwrap();
    for plan in [
        Plan::Scan,
        Plan::Input,
        Plan::Classic,
        Plan::Alternate,
        Plan::Snake,
        Plan::Latest,
    ] {
        let (out, work) = batch.profile(plan);
        assert_eq!(out, batch.oracle());
        println!("{plan:?} {out:?} {work:?}");
    }
}
