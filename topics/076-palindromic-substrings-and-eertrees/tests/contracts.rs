//! Independent checks of online state and individual radius entries.
use palindromic_substrings_and_eertrees::{
    Summary, Tree, enumerate, expand, manacher, radii, suffix_set, tree_counts, tree_summary,
};

fn compare(s: &[u8]) {
    let (want, prefixes) = enumerate(s);
    assert_eq!(expand(s), want, "{s:?}");
    assert_eq!(manacher(s), want, "{s:?}");
    assert_eq!(tree_summary(s), want, "{s:?}");
    assert_eq!(suffix_set(s), prefixes, "{s:?}");
    assert_eq!(tree_counts(s), prefixes, "{s:?}");
    let mut tree = Tree::with_capacity(0);
    assert_eq!(*tree.summary(), Summary::default());
    for (i, &b) in s.iter().enumerate() {
        assert_eq!(tree.push(b), prefixes[i], "{s:?} at {i}");
        assert_eq!(*tree.summary(), enumerate(&s[..=i]).0);
    }
    let mut odd = vec![0; s.len()];
    let mut even = odd.clone();
    for a in 0..s.len() {
        for b in a + 1..=s.len() {
            let part = &s[a..b];
            if part.iter().eq(part.iter().rev()) {
                let center = usize::midpoint(a, b);
                if part.len().is_multiple_of(2) {
                    even[center] += 1;
                } else {
                    odd[center] += 1;
                }
            }
        }
    }
    assert_eq!(radii(s, true), odd, "{s:?}");
    assert_eq!(radii(s, false), even, "{s:?}");
}

#[test]
fn exhaustive_binary_through_ten() {
    for length in 0..=10 {
        for mask in 0..1_u32 << length {
            let s: Vec<_> = (0..length)
                .map(|i| if mask & (1 << i) == 0 { 0 } else { 255 })
                .collect();
            compare(&s);
        }
    }
}

#[test]
fn ties_clipping_and_reused_nodes() {
    for s in [
        b"".as_slice(),
        b"a",
        b"aa",
        b"ab",
        b"abba",
        b"babad",
        b"ababaabbacb",
        b"aabacb",
        b"aaabaaaa",
        b"abacabadabacaba",
        b"\0\xff\0$#$",
    ] {
        compare(s);
    }
    assert_eq!(manacher(b"babad").longest, 0..3);
    assert_eq!(tree_counts(b"aabacb"), [1, 2, 3, 4, 5, 5]);
    assert_eq!(
        tree_summary(b"ababaabbacb"),
        Summary {
            longest: 0..5,
            occurrences: 19
        }
    );
}

#[test]
fn all_byte_values_share_one_virtual_root() {
    let text: Vec<u8> = (0..=255).chain(0..=255).collect();
    let counts = tree_counts(&text);
    assert_eq!(&counts[..256], (1..=256).collect::<Vec<_>>());
    assert_eq!(&counts[256..], &[256; 256]);
    assert_eq!(manacher(&text), tree_summary(&text));
}

#[test]
fn repeated_input_counts_beyond_u32_and_long_fallback() {
    let n = 100_000;
    let mut s = vec![b'a'; n];
    let expected = Summary {
        longest: 0..n,
        occurrences: 5_000_050_000,
    };
    assert_eq!(manacher(&s), expected);
    assert_eq!(tree_summary(&s), expected);
    s.push(b'b');
    assert_eq!(
        tree_summary(&s),
        Summary {
            longest: 0..n,
            occurrences: 5_000_050_001
        }
    );
}
