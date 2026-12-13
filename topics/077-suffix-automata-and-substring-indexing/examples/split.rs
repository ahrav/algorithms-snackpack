//! Trace a split for two transition layouts.
use suffix_automata_and_substring_indexing::{Builder, Dense, Edges, Sparse, enumerate, scan};

fn demo<E: Edges>() {
    let mut index = Builder::<E>::default();
    for &c in b"ab" {
        index.push(c);
    }
    assert!(index.contains(b"ab") && index.contains(b"b") && !index.contains(b"bb"));
    index.push(b'b');
    assert!(index.contains(b"bb"));
    let frozen = index.finish();
    for (p, want) in [("b", 2), ("ab", 1), ("bb", 1), ("ba", 0), ("", 4)] {
        assert_eq!(frozen.count(p.as_bytes()), want);
        assert_eq!(enumerate(b"abb", p.as_bytes()), want);
        assert_eq!(scan(b"abb", p.as_bytes()), want);
        println!("{p:?} {want}");
    }
    assert_eq!(&frozen.stats()[..3], &[5, 1, 5]);
    println!(
        "states, clones, edges, bytes, buffers = {:?}",
        frozen.stats()
    );
}
fn main() {
    demo::<Sparse>();
    demo::<Dense>();
}
