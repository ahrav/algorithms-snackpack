//! Running example with complete frame sizes.
use topic_081::{Codec, canonical, decode, encode, normalize};

fn main() {
    let input: Vec<_> = b"ABACABADABACABAD".iter().map(|s| s - b'A').collect();
    let f = normalize(&input).unwrap();
    println!("model={f:?} codes={:?}", canonical(f).unwrap());
    for codec in [
        Codec::Raw,
        Codec::Packed,
        Codec::Huffman,
        Codec::Range,
        Codec::Rans,
    ] {
        let frame = encode(&input, codec, false).unwrap();
        assert_eq!(decode(&frame, input.len()).unwrap(), input);
        println!("{codec:?}: {} frame bytes {frame:02x?}", frame.len());
    }
}
