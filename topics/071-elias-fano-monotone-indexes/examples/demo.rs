//! Check the running offset example with all four layouts.
use elias_fano_monotone_indexes::{Index, Layout};

fn main() {
    let values = [3, 5, 5, 9, 26, 30];
    for layout in [
        Layout::Plain,
        Layout::Delta,
        Layout::Global,
        Layout::Partitioned,
    ] {
        let index = Index::new(&values, layout).expect("ordered example");
        let access = index.access(2);
        let predecessors = [2, 5, 8, 9].map(|target| index.predecessor(target));
        assert_eq!(access, Some(5));
        assert_eq!(predecessors, [None, Some(2), Some(2), Some(3)]);
        println!("{layout:?}: access(2)={access:?}, pred(2,5,8,9)={predecessors:?}");
    }
}
