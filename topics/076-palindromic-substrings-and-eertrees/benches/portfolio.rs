//! One process per treatment. The verifier runs separately.
use palindromic_substrings_and_eertrees::{
    Summary, Tree, enumerate, expand, manacher, suffix_set, tree_counts, tree_summary,
};
use std::{env, hint::black_box, time::Instant};

fn input(kind: &str, n: usize) -> Vec<u8> {
    let mut state = 76_u32;
    (0..n)
        .map(|i| {
            state ^= state << 13;
            state ^= state >> 17;
            state ^= state << 5;
            let byte = state.to_le_bytes()[3];
            match kind {
                "tiny" => b"ababaabbacb"[i],
                "wide" => byte,
                "binary" => byte & 1,
                "equal" => 0,
                "alternating" => u8::from(i % 2 != 0),
                _ => panic!("unknown shape"),
            }
        })
        .collect()
}

// For each end, mark each start iff endpoints match and the interior was
// marked at the preceding end. Ascending starts preserve the old interior.
fn intervals(s: &[u8]) -> Summary {
    let mut row = vec![false; s.len() + 1];
    let mut acc = Summary::default();
    for (end, &byte) in s.iter().enumerate() {
        for start in 0..=end {
            row[start] = s[start] == byte && (end - start < 2 || row[start + 1]);
            if row[start] {
                acc.occurrences += 1;
                if end + 1 - start > acc.longest.len() {
                    acc.longest = start..end + 1;
                }
            }
        }
    }
    acc
}

fn verify(s: &[u8], online: bool) {
    let want = intervals(s);
    for actual in [expand(s), manacher(s), tree_summary(s)] {
        assert_eq!(actual, want);
    }
    let mut t = Tree::with_capacity(s.len());
    let mut distinct = 0;
    for &b in s {
        distinct = t.push(b);
    }
    if online {
        let (expected, series) = enumerate(s);
        assert_eq!(want, expected);
        assert_eq!(suffix_set(s), series);
        assert_eq!(tree_counts(s), series);
    }
    println!(
        "{},{},{},{},{}",
        want.longest.start,
        want.longest.end,
        want.occurrences,
        distinct,
        t.heap_bytes()
    );
}

fn sample<R>(s: &[u8], f: fn(&[u8]) -> R, rounds: u32, fingerprint: impl Fn(&R) -> u128) {
    let clock = Instant::now();
    let first = black_box(f(black_box(s)));
    let first_ns = clock.elapsed().as_nanos();
    let digest = fingerprint(&first);
    drop(first);
    for _ in 0..3 {
        drop(black_box(f(black_box(s))));
    }
    let start = Instant::now();
    for _ in 0..rounds {
        drop(black_box(f(black_box(s))));
    }
    let elapsed = start.elapsed().as_nanos();
    println!("{first_ns},{elapsed},{rounds},{digest}");
}

fn main() {
    let args: Vec<_> = env::args().skip(1).collect();
    if args.len() != 5 {
        return;
    }
    let n = args[1].parse().unwrap();
    let s = input(&args[0], n);
    let online = args[2] == "prefix";
    let name = args[3].as_str();
    if name == "verify" {
        verify(&s, online);
        return;
    }
    let rounds = args[4].parse().unwrap();
    if online {
        let f = match name {
            "set" => suffix_set,
            "tree" | "control" => tree_counts,
            _ => panic!(),
        };
        sample(&s, f, rounds, |v| v[n - 1] as u128);
    } else {
        let f = match name {
            "expand" => expand,
            "radii" | "control" => manacher,
            "tree" => tree_summary,
            _ => panic!(),
        };
        sample(&s, f, rounds, |v| v.occurrences);
    }
}
