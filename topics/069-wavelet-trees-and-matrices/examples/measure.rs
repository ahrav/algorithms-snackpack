//! One candidate and workload per process. Run through benches/run.py.

use std::hint::black_box;
use std::io::{self, Read};
use std::str::SplitWhitespace;
use std::time::Instant;

use wavelet_trees_and_matrices::{Index, Kind, reference};

#[derive(Clone, Copy)]
enum Query {
    Quantile(usize, usize, usize),
    Rank(u32, usize),
    Frequency(usize, usize, u32, u32),
}

fn number<T: std::str::FromStr>(tokens: &mut SplitWhitespace<'_>) -> T {
    tokens.next().unwrap().parse().ok().unwrap()
}

fn batch(
    queries: &[Query],
    values: &[u32],
    index: Option<&Index>,
    selection: bool,
    scratch: &mut Vec<u32>,
    answers: &mut [usize],
) {
    for (&query, answer) in queries.iter().zip(answers) {
        *answer = match (index, query) {
            (Some(index), Query::Quantile(left, right, k)) => {
                index.quantile(left, right, k).unwrap() as usize
            }
            (Some(index), Query::Rank(value, end)) => index.rank(value, end).unwrap(),
            (Some(index), Query::Frequency(left, right, low, high)) => {
                index.frequency(left, right, low, high).unwrap()
            }
            (None, Query::Quantile(left, right, k)) => {
                scratch.clear();
                scratch.extend_from_slice(&values[left..right]);
                if selection {
                    *scratch.select_nth_unstable(k).1 as usize
                } else {
                    scratch.sort_unstable();
                    scratch[k] as usize
                }
            }
            (None, Query::Rank(value, end)) => reference::rank(values, value, end).unwrap(),
            (None, Query::Frequency(left, right, low, high)) => {
                reference::frequency(values, left, right, low, high).unwrap()
            }
        };
    }
}

fn main() {
    let mut args = std::env::args().skip(1);
    let candidate = args.next().unwrap();
    let repeats: u128 = args.next().unwrap().parse().unwrap();
    assert!(repeats > 0);
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut tokens = input.split_whitespace();
    let (len, alphabet, query_count) = (
        number::<usize>(&mut tokens),
        number::<u32>(&mut tokens),
        number::<usize>(&mut tokens),
    );
    let values: Vec<u32> = (0..len).map(|_| number(&mut tokens)).collect();
    let queries: Vec<Query> = (0..query_count)
        .map(|_| match tokens.next().unwrap() {
            "q" => Query::Quantile(
                number(&mut tokens),
                number(&mut tokens),
                number(&mut tokens),
            ),
            "r" => Query::Rank(number(&mut tokens), number(&mut tokens)),
            "f" => Query::Frequency(
                number(&mut tokens),
                number(&mut tokens),
                number(&mut tokens),
                number(&mut tokens),
            ),
            other => panic!("unknown query {other}"),
        })
        .collect();
    assert!(tokens.next().is_none());

    let start = Instant::now();
    let index = match candidate.as_str() {
        "sort" | "select" => None,
        "tree" => Index::new(black_box(&values), alphabet, Kind::Tree),
        "matrix" => Index::new(black_box(&values), alphabet, Kind::Matrix),
        other => panic!("unknown candidate {other}"),
    };
    assert!(matches!(candidate.as_str(), "sort" | "select") || index.is_some());
    let mut scratch = Vec::new();
    let build = start.elapsed().as_nanos();
    let mut first = vec![0; query_count];
    let mut steady = vec![0; query_count];
    let start = Instant::now();
    batch(
        &queries,
        &values,
        index.as_ref(),
        candidate == "select",
        &mut scratch,
        &mut first,
    );
    let first_ns = start.elapsed().as_nanos();
    let start = Instant::now();
    for _ in 0..repeats {
        batch(
            black_box(&queries),
            &values,
            index.as_ref(),
            candidate == "select",
            &mut scratch,
            black_box(&mut steady),
        );
    }
    let steady_ns = start.elapsed().as_nanos();
    assert_eq!(first, steady);
    let bytes = index
        .as_ref()
        .map_or_else(|| scratch.capacity() * size_of::<u32>(), Index::heap_bytes);
    let start = Instant::now();
    drop(index);
    drop(scratch);
    let drop_ns = start.elapsed().as_nanos();
    println!("{build} {first_ns} {steady_ns} {drop_ns} {bytes}");
    for answer in first {
        println!("{answer}");
    }
}
