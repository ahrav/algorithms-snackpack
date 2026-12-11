//! Trace one backward search and locate the matching suffix rows.

use std::num::NonZeroUsize;
use topic_075_fm_index_and_backward_search::FmIndex;

fn main() {
    let four = NonZeroUsize::new(4).unwrap();
    let index = FmIndex::new(b"banana", four, four);
    for pattern in [b"a".as_slice(), b"na", b"ana"] {
        println!(
            "{} -> {:?}",
            String::from_utf8_lossy(pattern),
            index.interval(pattern)
        );
    }
    for row in index.interval(b"ana") {
        let (offset, steps) = index.resolve_row(row).unwrap();
        println!("row {row} -> offset {offset}, {steps} LF steps");
    }
}
