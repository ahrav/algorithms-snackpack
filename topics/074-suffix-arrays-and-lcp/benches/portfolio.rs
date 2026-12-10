//! One process for exact verification or a selected timing boundary.

use std::{hint::black_box, time::Instant};
use suffix_arrays_and_lcp::{
    adjacent_direct, adjacent_kasai, direct, doubling, induced, match_range,
};

fn random_byte(state: &mut u64) -> u8 {
    *state ^= *state << 13;
    *state ^= *state >> 7;
    *state ^= *state << 17;
    state.to_le_bytes()[3]
}

fn corpus(shape: &str) -> Vec<u8> {
    let mut state = 0xdb4f_0b91_75ae_2165;
    let length = match shape {
        "tiny" => 32,
        "large" => 262_144,
        "wide" | "small-alpha" | "periodic" | "equal" => 16_384,
        _ => panic!("unknown workload {shape}"),
    };
    (0..length)
        .map(|i| match shape {
            "small-alpha" => random_byte(&mut state) & 3,
            "periodic" => b"mmiissiissiippii"[i % 16],
            "equal" => b'a',
            _ => random_byte(&mut state),
        })
        .collect()
}

fn patterns(text: &[u8]) -> Vec<Vec<u8>> {
    (0..128)
        .map(|i| {
            let len = [1, 4, 16, 24][i % 4];
            let start = (i * 983) % (text.len() + 1 - len);
            let mut p = text[start..start + len].to_vec();
            if i % 3 == 0 {
                p[len - 1] ^= 128;
            }
            p
        })
        .collect()
}

// Every rank is unique. The rank of the shorter tail resolves equal first bytes.
fn verify_order(text: &[u8], offsets: &[usize]) {
    assert_eq!(text.len(), offsets.len());
    let mut rank = vec![0; text.len() + 1];
    for (r, &i) in offsets.iter().enumerate() {
        assert!(i < text.len());
        assert_eq!(rank[i], 0);
        rank[i] = r + 1;
    }
    for pair in offsets.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        assert!((text[a], rank[a + 1]) < (text[b], rank[b + 1]));
    }
}

fn scan_count(text: &[u8], pattern: &[u8]) -> usize {
    text.windows(pattern.len())
        .filter(|s| *s == pattern)
        .count()
}

fn verify(text: &[u8], queries: &[Vec<u8>]) {
    let baseline = direct(text);
    for candidate in [&baseline, &doubling(text), &induced(text)] {
        verify_order(text, candidate);
        assert_eq!(*candidate, baseline);
    }

    let direct_lcp = adjacent_direct(text, &baseline);
    assert_eq!(adjacent_kasai(text, &baseline), direct_lcp);
    let mut matches = 0;
    for query in queries {
        let expected: Vec<_> = text
            .windows(query.len())
            .enumerate()
            .filter_map(|(i, bytes)| (bytes == query).then_some(i))
            .collect();
        let mut actual = baseline[match_range(text, &baseline, query)].to_vec();
        actual.sort_unstable();
        assert_eq!(actual, expected);
        assert_eq!(scan_count(text, query), expected.len());
        matches += actual.len();
    }

    let mut comparisons = 0;
    let mut equal_byte_pairs = 0;
    let mut diagnostic: Vec<_> = (0..text.len()).collect();
    diagnostic.sort_unstable_by(|&a, &b| {
        comparisons += 1;
        let common = text[a..]
            .iter()
            .zip(&text[b..])
            .take_while(|(x, y)| x == y)
            .count();
        equal_byte_pairs += common;
        text.get(a + common).cmp(&text.get(b + common))
    });
    assert_eq!(diagnostic, baseline);
    println!(
        "{{\"text_len\":{},\"patterns\":{},\"match_offsets\":{matches},\"sort_comparisons\":{comparisons},\"sort_equal_pairs\":{equal_byte_pairs},\"lcp_equal_pairs\":{}}}",
        text.len(),
        queries.len(),
        direct_lcp.iter().sum::<usize>()
    );
}

fn run_build(text: &[u8], method: &str, repeats: usize) {
    let build = match method {
        "direct" => direct,
        "doubling" => doubling,
        "induced" => induced,
        _ => panic!("unknown constructor {method}"),
    };
    let start = Instant::now();
    for _ in 0..repeats {
        black_box(build(black_box(text)));
    }
    println!("{}", start.elapsed().as_nanos());
}

fn run_lcp(text: &[u8], method: &str, repeats: usize) {
    let offsets = induced(text);
    let lcp = match method {
        "adjacent" => adjacent_direct,
        "kasai" => adjacent_kasai,
        _ => panic!("unknown LCP method {method}"),
    };
    let start = Instant::now();
    for _ in 0..repeats {
        black_box(lcp(black_box(text), black_box(&offsets)));
    }
    println!("{}", start.elapsed().as_nanos());
}

fn run_query(text: &[u8], queries: &[Vec<u8>], method: &str, repeats: usize) {
    let offsets = if method == "array" {
        induced(text)
    } else {
        Vec::new()
    };
    let start = Instant::now();
    let mut digest = 0;
    for _ in 0..repeats {
        for query in black_box(queries) {
            digest += match method {
                "array" => match_range(black_box(text), black_box(&offsets), query).len(),
                "scan" => scan_count(black_box(text), query),
                _ => panic!("unknown query method {method}"),
            };
        }
    }
    black_box(digest);
    println!("{}", start.elapsed().as_nanos());
}

fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let [group, shape, method, repeats] = args.as_slice() else {
        // Cargo runs harness-free benches as part of --all-targets.
        let text = corpus("tiny");
        verify(&text, &patterns(&text));
        return;
    };
    let text = corpus(shape);
    let repeats = repeats.parse().unwrap();
    match group.as_str() {
        "verify" => verify(&text, &patterns(&text)),
        "build" => run_build(&text, method, repeats),
        "lcp" => run_lcp(&text, method, repeats),
        "query" => run_query(&text, &patterns(&text), method, repeats),
        _ => panic!("unknown benchmark group {group}"),
    }
}
