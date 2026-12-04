//! One candidate and workload per process. Run through benches/run.py.

use std::hint::black_box;
use std::ops::Range;
use std::time::Instant;

use static_range_minimum_queries::{Blocked, Edges, Sparse, oracle, scan_min};

fn batch<T>(
    index: &T,
    ranges: &[Range<usize>],
    query: impl Fn(&T, Range<usize>) -> Option<usize>,
) -> usize {
    ranges.iter().fold(0usize, |sum, range| {
        sum.wrapping_add(query(index, black_box(range.clone())).unwrap())
    })
}

fn measure<T>(
    ranges: &[Range<usize>],
    answers: &[usize],
    repeats: usize,
    build: impl Fn() -> T,
    query: impl Fn(&T, Range<usize>) -> Option<usize>,
    bytes_and_shapes: impl Fn(&T) -> (usize, usize),
) {
    let expected = answers.iter().copied().fold(0usize, usize::wrapping_add);
    let warm = build();
    assert_eq!(batch(&warm, ranges, &query), expected);
    let (bytes, shapes) = bytes_and_shapes(&warm);
    drop(warm);

    let mut build_ns = 0;
    let mut query_ns = 0;
    let start = Instant::now();
    for _ in 0..repeats {
        let build_start = Instant::now();
        let index = black_box(build());
        build_ns += build_start.elapsed().as_nanos();
        let query_start = Instant::now();
        let sum = black_box(batch(&index, ranges, &query));
        query_ns += query_start.elapsed().as_nanos();
        assert_eq!(sum, expected);
        drop(index);
    }
    let total_ns = start.elapsed().as_nanos();

    let index = build();
    let start = Instant::now();
    for _ in 0..repeats {
        assert_eq!(black_box(batch(&index, ranges, &query)), expected);
    }
    let reused_ns = start.elapsed().as_nanos();
    for (range, &answer) in ranges.iter().zip(answers) {
        assert_eq!(query(&index, range.clone()), Some(answer), "{range:?}");
    }
    println!("{repeats},{build_ns},{query_ns},{total_ns},{reused_ns},{bytes},{shapes},{expected}");
}

fn next(seed: &mut u32) -> u32 {
    *seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
    *seed ^ (*seed >> 16)
}

fn main() {
    let mut args = std::env::args().skip(1);
    let name = args.next().expect("candidate");
    let workload = args.next().expect("workload");
    let (n, q, width, alphabet, repeats) = match workload.as_str() {
        "tiny" => (32, 8, 8, 4, 4096),
        "narrow" => (32_768, 16_384, 4, 1 << 30, 16),
        "few-wide" => (32_768, 8, 8192, 1 << 30, 16),
        "many-wide" => (32_768, 4096, 8192, 1 << 30, 8),
        "ties-wide" => (32_768, 4096, 8192, 4, 8),
        "equal-wide" => (32_768, 4096, 8192, 1, 8),
        "larger" => (262_147, 4096, 512, 1 << 30, 4),
        _ => panic!("unknown workload {workload}"),
    };
    let mut seed = 0x6f91_a34b;
    let values = (0..n)
        .map(|_| i32::try_from(next(&mut seed) % alphabet).unwrap())
        .collect::<Vec<_>>();
    let ranges = (0..q)
        .map(|_| {
            let start = next(&mut seed) as usize % (n - width + 1);
            start..start + width
        })
        .collect::<Vec<_>>();
    let answers = ranges
        .iter()
        .map(|range| oracle(&values, range.clone()).unwrap())
        .collect::<Vec<_>>();

    let values = black_box(values.as_slice());
    let ranges = black_box(ranges.as_slice());
    match name.as_str() {
        "scan" => measure(
            ranges,
            &answers,
            repeats,
            || values,
            |a, range| scan_min(a, range),
            |_| (0, 0),
        ),
        "sparse" => measure(
            ranges,
            &answers,
            repeats,
            || Sparse::new(values),
            Sparse::query,
            |i| (i.heap_bytes(), 0),
        ),
        "blocked" | "shape" => {
            let mode = if name == "blocked" {
                Edges::Scan
            } else {
                Edges::ShapeTable
            };
            measure(
                ranges,
                &answers,
                repeats,
                || Blocked::new(values, mode),
                Blocked::query,
                |i| (i.heap_bytes(), i.distinct_shapes()),
            );
        }
        _ => panic!("unknown candidate {name}"),
    }
}
