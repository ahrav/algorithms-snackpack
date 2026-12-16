//! Running parse example.
use topic_080_lempel_ziv::{Parser, decode, encode};
fn main() {
    for p in [
        Parser::Greedy,
        Parser::Lazy,
        Parser::Optimal,
        Parser::Chain4,
    ] {
        let e = encode(b"aaabaaaaaa", p);
        assert_eq!(decode(&e.bytes, 10).unwrap(), b"aaabaaaaaa");
        println!("{p:?}: {} bytes {:?}", e.bytes.len(), e.bytes);
    }
}
