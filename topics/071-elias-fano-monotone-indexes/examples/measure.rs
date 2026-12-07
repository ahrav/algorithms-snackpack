//! Separate stored-answer and timing processes over a fixed plain-text fixture.
use elias_fano_monotone_indexes::{Index, Layout};
use std::hint::black_box;
use std::time::Instant;

#[derive(Clone, Copy)]
enum Query {
    Access(usize),
    Predecessor(u64),
}

fn answer(index: &Index, query: Query) -> Option<u64> {
    match query {
        Query::Access(i) => index.access(i),
        Query::Predecessor(q) => index.predecessor(q).map(|i| i as u64),
    }
}

fn query_batch(index: &Index, queries: &[Query], rounds: usize) -> u64 {
    let mut digest = 0u64;
    for _ in 0..rounds {
        for &query in queries {
            let output = black_box(answer(black_box(index), black_box(query)));
            digest = digest.rotate_left(7) ^ output.unwrap_or(u64::MAX);
        }
    }
    black_box(digest)
}

fn time_build_drop(values: &[u64], layout: Layout, rounds: usize) -> (u128, u128) {
    let mut build_ns = 0;
    let mut drop_ns = 0;
    for _ in 0..rounds {
        let start = Instant::now();
        let index = Index::new(black_box(values), black_box(layout)).unwrap();
        black_box(&index);
        build_ns += start.elapsed().as_nanos();
        let start = Instant::now();
        drop(index);
        drop_ns += start.elapsed().as_nanos();
    }
    (build_ns, drop_ns)
}

fn main() {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    let [mode, name, path] = args.as_slice() else {
        // Cargo's all-targets smoke invocation has no fixture.
        assert!(
            args.is_empty(),
            "usage: measure <answers|time> <layout> <fixture>"
        );
        return;
    };
    let layout = match name.as_str() {
        "plain" => Layout::Plain,
        "delta" => Layout::Delta,
        "global" => Layout::Global,
        "partitioned" => Layout::Partitioned,
        _ => panic!("unknown layout {name}"),
    };
    let input = std::fs::read_to_string(path).unwrap();
    let mut tokens = input.split_ascii_whitespace();
    let len = tokens.next().unwrap().parse::<usize>().unwrap();
    let values = tokens
        .by_ref()
        .take(len)
        .map(|token| token.parse::<u64>().unwrap())
        .collect::<Vec<_>>();
    assert_eq!(values.len(), len);
    let mut queries = Vec::new();
    while let Some(kind) = tokens.next() {
        let number = tokens.next().unwrap();
        queries.push(match kind {
            "a" => Query::Access(number.parse().unwrap()),
            "p" => Query::Predecessor(number.parse().unwrap()),
            _ => panic!("bad fixture query {kind}"),
        });
    }
    let index = Index::new(&values, layout).unwrap();
    if mode == "answers" {
        for query in queries {
            if let Some(value) = answer(&index, query) {
                println!("{value}");
            } else {
                println!("none");
            }
        }
        return;
    }
    assert_eq!(mode, "time");
    assert!(!queries.is_empty());
    let start = Instant::now();
    let first_digest = query_batch(&index, &queries, 1);
    let first_ns = start.elapsed().as_nanos();
    black_box(query_batch(&index, &queries, 4));
    let rounds = if len <= 24 { 128 } else { 32 };
    let start = Instant::now();
    let digest = query_batch(&index, &queries, rounds);
    let query_ns = start.elapsed().as_nanos();
    let storage = index.storage();
    drop(index);
    let builds = if len <= 24 {
        96
    } else if len > 65_536 {
        4
    } else {
        12
    };
    let (build_ns, drop_ns) = time_build_drop(&values, layout, builds);
    println!(
        "{first_ns},{query_ns},{rounds},{build_ns},{drop_ns},{builds},{},{},{},{first_digest},{digest}",
        queries.len(),
        storage.bytes,
        storage.allocations,
    );
}
