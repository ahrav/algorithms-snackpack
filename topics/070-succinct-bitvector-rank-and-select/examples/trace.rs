//! Trace a byte lookup through a record-boundary bitmap.

use succinct_bitvector_rank_and_select::{Bitmap, Index, Method};

fn main() {
    let words = [(1 << 0) | (1 << 3) | (1 << 6) | (1 << 10)];
    let index = Index::new(Bitmap::new(&words, 11).unwrap(), Method::Sampled);
    let rank = index.rank1(8).unwrap();
    let select = index.select1(1).unwrap();
    let (record, range) = index.record_at(7).unwrap();
    assert_eq!((rank, select, record, range.clone()), (3, 3, 2, 6..10));
    println!("rank1(8)={rank} select1(1)={select} byte7_record={record} range={range:?}");
}
