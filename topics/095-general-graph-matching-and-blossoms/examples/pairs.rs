//! A second blossom absorbs the first before reaching vertex 5.
fn main() {
    let edges = [(1, 2), (3, 4), (0, 1), (0, 2), (1, 3), (1, 4), (3, 5)];
    let m = topic_095::blossom(6, &edges, true).unwrap();
    let pairs: Vec<_> = (0..6)
        .filter_map(|v| m.partner(v).filter(|&p| p > v).map(|p| (v, p)))
        .collect();
    assert_eq!(pairs, [(0, 2), (1, 4), (3, 5)]);
    assert_eq!((m.shrinks, m.nested), (2, 1));
    println!(
        "{pairs:?}   contractions {}   nested {}",
        m.shrinks, m.nested
    );
}
