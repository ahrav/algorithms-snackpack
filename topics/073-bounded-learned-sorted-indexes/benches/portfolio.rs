//! Process-level first-use and warm lower-bound benchmark.

use bounded_learned_sorted_indexes::{Fence, Model, binary};
use std::hint::black_box;
use std::time::Instant;

enum Index<'a> {
    Binary(&'a [u64]),
    Fence(Fence<'a>),
    Model(Model<'a>),
}

impl<'a> Index<'a> {
    fn build(method: &str, keys: &'a [u64]) -> Self {
        match method {
            "binary" => Self::Binary(keys),
            "fence" => Self::Fence(Fence::new(keys)),
            "model8" => Self::Model(Model::new(keys, 8)),
            "model64" => Self::Model(Model::new(keys, 64)),
            _ => panic!("unknown method: {method}"),
        }
    }

    fn layout(&self) -> (usize, usize) {
        match self {
            Self::Binary(_) => (0, 0),
            Self::Fence(index) => index.layout(),
            Self::Model(index) => index.layout(),
        }
    }

    fn verify(&self, queries: &[u64]) {
        for &key in queries {
            let (rank, width) = match self {
                Self::Binary(keys) => (binary(keys, key), keys.len()),
                Self::Fence(index) => {
                    let (lo, hi) = index.bounds(key);
                    (index.lower_bound(key), hi - lo)
                }
                Self::Model(index) => {
                    let (lo, hi) = index.bounds(key);
                    (index.lower_bound(key), hi - lo)
                }
            };
            println!("{rank} {width}");
        }
    }

    fn run(&self, queries: &[u64], repeats: usize) -> usize {
        match self {
            Self::Binary(keys) => run(queries, repeats, |key| binary(keys, key)),
            Self::Fence(index) => run(queries, repeats, |key| index.lower_bound(key)),
            Self::Model(index) => run(queries, repeats, |key| index.lower_bound(key)),
        }
    }
}

fn run(queries: &[u64], repeats: usize, rank: impl Fn(u64) -> usize) -> usize {
    let mut digest = 0_usize;
    for _ in 0..repeats {
        for &key in queries {
            digest = digest.rotate_left(7) ^ black_box(rank(black_box(key)));
        }
    }
    black_box(digest)
}

fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let Some(method) = args.first() else {
        // Cargo's all-targets checks launch harness-free benches without inputs.
        assert_eq!(binary(&[1, 2, 2], 2), 1);
        return;
    };
    if method == "--bench" {
        return;
    }
    let raw = std::fs::read(&args[1]).expect("read fixture");
    assert_eq!(raw.len() % size_of::<u64>(), 0);
    let data: Vec<_> = raw
        .chunks_exact(size_of::<u64>())
        .map(|bytes| u64::from_le_bytes(bytes.try_into().expect("word")))
        .collect();
    let (&len, payload) = data.split_first().expect("fixture header");
    let (keys, queries) = payload.split_at(usize::try_from(len).expect("key count"));
    let build_at = Instant::now();
    let index = Index::build(method, black_box(keys));
    let build = build_at.elapsed().as_nanos();
    if args[2] == "verify" {
        index.verify(queries);
        return;
    }
    assert_eq!(args[2], "measure");
    let first_at = Instant::now();
    let first_digest = index.run(black_box(queries), 1);
    let first = first_at.elapsed().as_nanos();
    black_box(index.run(queries, 2));
    let warm_at = Instant::now();
    let warm_digest = index.run(queries, 32);
    let warm = warm_at.elapsed().as_nanos();
    let (entries, bytes) = index.layout();
    let drop_at = Instant::now();
    drop(black_box(index));
    let drop_ns = drop_at.elapsed().as_nanos();
    println!("{build} {first} {warm} {drop_ns} {entries} {bytes} {first_digest} {warm_digest}");
}
