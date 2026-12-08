//! Process benchmark for static exact dictionaries.

use minimal_perfect_hashing::{Index, Method};
use std::fmt::Write as _;
use std::hint::black_box;
use std::time::Instant;

fn query(index: &Index, queries: &[u64], answers: &mut [Option<u64>]) {
    for (&key, target) in queries.iter().zip(answers.iter_mut()) {
        *target = index.get(key);
    }
    black_box(answers);
}

fn main() {
    let mut args = std::env::args().skip(1);
    let Some(method) = args.next() else { return };
    let method = match method.as_str() {
        "sorted" => Method::Sorted,
        "peeling" => Method::Peeling,
        "splitting" => Method::Splitting,
        _ => panic!("unknown method"),
    };
    let path = args.next().expect("fixture path");
    let len: usize = args.next().expect("entry count").parse().unwrap();
    let bytes = std::fs::read(path).expect("load fixture");
    assert_eq!(bytes.len() % 8, 0);
    let mut words = bytes
        .chunks_exact(8)
        .map(|word| u64::from_le_bytes(word.try_into().unwrap()));
    let entries: Vec<_> = (0..len)
        .map(|_| (words.next().unwrap(), words.next().unwrap()))
        .collect();
    let queries: Vec<_> = words.collect();
    assert!(!queries.is_empty());

    let mut first = vec![None; queries.len()];
    let mut warm = first.clone();
    let start = Instant::now();
    let index = Index::build(method, &entries).expect("benchmark fixture builds");
    let build = start.elapsed().as_nanos();
    let heap = index.heap_bytes();
    let trials = index.seed_trials();
    let start = Instant::now();
    query(&index, &queries, &mut first);
    let first_query = start.elapsed().as_nanos();
    let repeats = u32::try_from(24_576_usize.div_ceil(queries.len()))
        .unwrap()
        .max(8);
    for _ in 0..3 {
        query(&index, &queries, &mut warm);
    }
    let start = Instant::now();
    for _ in 0..repeats {
        query(&index, &queries, &mut warm);
    }
    let warm_query = start.elapsed().as_nanos();
    let start = Instant::now();
    drop(black_box(index));
    let destroy = start.elapsed().as_nanos();

    assert_eq!(first, warm);
    println!("{build} {first_query} {warm_query} {destroy} {heap} {trials} {repeats}");
    let mut output = String::new();
    for value in warm {
        match value {
            Some(value) => writeln!(output, "{value}").unwrap(),
            None => writeln!(output, "-").unwrap(),
        }
    }
    print!("{output}");
}
