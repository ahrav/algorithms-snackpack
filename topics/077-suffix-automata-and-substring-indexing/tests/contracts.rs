//! Endpoint, overlap and append regressions.
use suffix_automata_and_substring_indexing::{
    Builder, Counts, Dense, Edges, Sparse, enumerate, scan,
};

fn words(n: usize) -> Vec<Vec<u8>> {
    (1..(2usize << n))
        .map(|mut x| {
            let mut v = Vec::new();
            while x > 1 {
                v.push(if x & 1 == 1 { 255 } else { 0 });
                x >>= 1;
            }
            v
        })
        .collect()
}

fn check<E: Edges>(text: &[u8], patterns: &[Vec<u8>]) {
    let mut b = Builder::<E>::default();
    for &c in text {
        b.push(c);
    }
    let want: Vec<_> = patterns.iter().map(|p| enumerate(text, p)).collect();
    for (p, &count) in patterns.iter().zip(&want) {
        assert_eq!(b.contains(p), count != 0);
        assert_eq!(scan(text, p), count);
    }
    let snapshot = b.finish();
    for (p, &count) in patterns.iter().zip(&want) {
        assert_eq!(snapshot.count(p), count, "{text:?} {p:?}");
    }
    let [states, clones, _, _, _] = snapshot.stats();
    assert!(clones <= text.len());
    assert_eq!(states, 1 + text.len() + clones);
}
#[test]
fn exhaustive_binary_bytes() {
    let queries = words(6);
    for text in words(8) {
        check::<Sparse>(&text, &queries);
        check::<Dense>(&text, &queries);
    }
}
#[test]
fn split_preserves_continuation_and_credits() {
    let s = Counts::<Sparse>::build(b"abb");
    assert_eq!(s.count(b"b"), 2);
    assert_eq!(s.count(b"ab"), 1);
    assert_eq!(s.count(b"bb"), 1);
    assert_eq!(s.count(b"ba"), 0);
    assert_eq!(&s.stats()[..3], &[5, 1, 5]);
}
#[test]
fn overlapping_and_empty() {
    let d = Counts::<Dense>::build(b"aaaa");
    assert_eq!(d.count(b"aa"), 3);
    assert_eq!(d.count(b""), 5);
    assert_eq!(d.count(b"aaaaa"), 0);
    assert_eq!(Counts::<Sparse>::build(b"").count(b""), 1);
}
#[test]
fn membership_after_every_append() {
    let mut text = Vec::new();
    let mut b = Builder::<Sparse>::default();
    for &c in b"abbbababa\x00\xffababa" {
        text.push(c);
        b.push(c);
        for p in [b"ab".as_slice(), b"ba", b"bbb", b"\x00\xff", b"aba", b""] {
            assert_eq!(b.contains(p), enumerate(&text, p) > 0);
        }
    }
}
#[test]
fn all_bytes_and_long_suffix_chain() {
    let text: Vec<_> = (0..=255).chain(0..=255).collect();
    let patterns: Vec<_> = text.windows(3).map(<[u8]>::to_vec).collect();
    check::<Sparse>(&text, &patterns);
    check::<Dense>(&text, &patterns);
    let mut repeated = vec![b'b'; 4096];
    repeated[0] = b'a';
    let s = Counts::<Sparse>::build(&repeated);
    assert_eq!(s.count(b"bb"), 4094);
    assert_eq!(s.stats()[1], 4094);
}
