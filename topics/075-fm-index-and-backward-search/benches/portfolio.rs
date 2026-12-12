//! Deterministic count and locate workloads with one candidate per process.

use std::hint::black_box;
use std::num::NonZeroUsize;
use std::time::Instant;
use topic_075_fm_index_and_backward_search::{FmIndex, SuffixArray, scan};

const CANDIDATES: [&str; 5] = ["scan", "sa", "fm16-8", "fm64-8", "fm64-64"];

fn fixture(name: &str) -> (Vec<u8>, Vec<Vec<u8>>, usize) {
    let (n, sigma, width, queries, cycles) = match name {
        "tiny" => (48, 4, 3, 24, 200),
        "wide" => (32_768, 256, 12, 32, 5),
        "narrow" => (32_768, 4, 32, 32, 5),
        "periodic" => (8192, 4, 8, 12, 2),
        _ => panic!("unknown workload {name}"),
    };
    let mut state = 0xc38a_8dd4_14b9_5fe1_u64;
    let mut next = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        usize::from(state.to_le_bytes()[7])
    };
    let text: Vec<_> = (0..n)
        .map(|i| {
            if name == "periodic" {
                b"abcd"[i % 4]
            } else {
                u8::try_from(next() % sigma).unwrap()
            }
        })
        .collect();
    let patterns = (0..queries)
        .map(|i| {
            let offset = (next() * 256 + next()) % (n - width + 1);
            let mut pattern = text[offset..offset + width].to_vec();
            if i % 4 == 0 {
                pattern[width - 1] ^= 1;
            }
            pattern
        })
        .collect();
    (text, patterns, cycles)
}

// Keep candidates inline so the harness adds no candidate-specific build allocation.
#[allow(clippy::large_enum_variant)]
enum Index<'a> {
    Scan(&'a [u8]),
    Sa(SuffixArray),
    Fm(FmIndex),
}

impl<'a> Index<'a> {
    fn build(name: &str, text: &'a [u8]) -> Self {
        let (block, stride) = match name {
            "scan" => return Self::Scan(text),
            "sa" => return Self::Sa(SuffixArray::new(text)),
            "fm16-8" => (16, 8),
            "fm64-8" => (64, 8),
            "fm64-64" => (64, 64),
            _ => panic!("unknown candidate {name}"),
        };
        Self::Fm(FmIndex::new(
            text,
            NonZeroUsize::new(block).unwrap(),
            NonZeroUsize::new(stride).unwrap(),
        ))
    }

    fn bytes(&self) -> usize {
        match self {
            Self::Scan(text) => text.len(),
            Self::Sa(index) => index.allocated_bytes(),
            Self::Fm(index) => index.allocated_bytes(),
        }
    }

    fn count(&self, pattern: &[u8]) -> usize {
        match self {
            Self::Scan(text) => scan(text, pattern).count(),
            Self::Sa(index) => index.positions(pattern).len(),
            Self::Fm(index) => index.interval(pattern).len(),
        }
    }

    fn visit(&self, pattern: &[u8], mut write: impl FnMut(usize)) {
        match self {
            Self::Scan(text) => scan(text, pattern).for_each(write),
            Self::Sa(index) => index.positions(pattern).iter().copied().for_each(write),
            Self::Fm(index) => index.positions(pattern).for_each(&mut write),
        }
    }

    fn lf_steps(&self, patterns: &[Vec<u8>]) -> usize {
        let Self::Fm(index) = self else { return 0 };
        patterns
            .iter()
            .flat_map(|p| index.interval(p))
            .map(|row| index.resolve_row(row).unwrap().1)
            .sum()
    }
}

fn batch(index: &Index<'_>, mode: &str, patterns: &[Vec<u8>], output: &mut Vec<usize>) -> usize {
    patterns
        .iter()
        .map(|pattern| {
            let pattern = black_box(pattern.as_slice());
            if mode == "count" {
                index.count(pattern)
            } else {
                output.clear();
                index.visit(pattern, |offset| output.push(offset));
                black_box(output.as_slice()).iter().copied().sum::<usize>() + output.len()
            }
        })
        .sum()
}

fn verify(text: &[u8], patterns: &[Vec<u8>]) {
    let truth: Vec<Vec<usize>> = patterns
        .iter()
        .map(|p| {
            (0..text.len())
                .filter(|&i| text[i..].starts_with(p))
                .collect()
        })
        .collect();
    let matches: usize = truth.iter().map(Vec::len).sum();
    let locate_digest: usize = truth.iter().flatten().copied().sum::<usize>() + matches;
    let mut output = Vec::with_capacity(text.len());
    for name in CANDIDATES {
        let index = Index::build(name, text);
        for (pattern, expected) in patterns.iter().zip(&truth) {
            let mut actual = Vec::new();
            index.visit(pattern, |offset| actual.push(offset));
            actual.sort_unstable();
            assert_eq!(&actual, expected, "{name}, {pattern:?}");
            assert_eq!(index.count(pattern), expected.len(), "{name}, {pattern:?}");
        }
        assert_eq!(batch(&index, "count", patterns, &mut output), matches);
        assert_eq!(
            batch(&index, "locate", patterns, &mut output),
            locate_digest
        );
        println!(
            "{name},{},{},{}",
            index.bytes(),
            matches,
            index.lf_steps(patterns)
        );
    }
    println!("digests,{matches},{locate_digest},{}", patterns.len());
}

fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args.is_empty() {
        return; // cargo test --all-targets
    }
    let (text, patterns, cycles) = fixture(&args[0]);
    let mode = args[1].as_str();
    if mode == "verify" {
        verify(&text, &patterns);
        return;
    }
    let name = &args[2];
    if mode == "build" {
        let start = Instant::now();
        let index = black_box(Index::build(name, black_box(&text)));
        let ns = start.elapsed().as_nanos();
        println!("{ns},1,{}", index.bytes());
    } else {
        assert!(matches!(mode, "count" | "locate"));
        let index = Index::build(name, &text);
        let mut output = Vec::with_capacity(text.len());
        black_box(batch(&index, mode, &patterns, &mut output));
        let start = Instant::now();
        let digest: usize = (0..cycles)
            .map(|_| black_box(batch(&index, mode, black_box(&patterns), &mut output)))
            .sum();
        let ns = start.elapsed().as_nanos();
        println!("{ns},{},{digest}", cycles * patterns.len());
    }
}
