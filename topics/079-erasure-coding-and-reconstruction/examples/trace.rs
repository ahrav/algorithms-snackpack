//! Recover two missing data shards.
use erasure_coding_and_reconstruction::Codec;
fn main() {
    let codec = Codec::new(3, 2).unwrap();
    let data = vec![vec![5], vec![7], vec![9]];
    let encoded = codec.encode(&data, true).unwrap();
    println!("encoded={encoded:?}");
    let mut damaged: Vec<_> = encoded.into_iter().map(Some).collect();
    damaged[0] = None;
    damaged[2] = None;
    println!("recovered={:?}", codec.recover(&damaged, true).unwrap());
}
