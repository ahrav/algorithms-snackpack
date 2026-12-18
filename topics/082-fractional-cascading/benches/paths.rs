//! One invocation measures one method on a fixed snapshot.
use std::hint::black_box;
use std::time::Instant;
use topic_082::{Cascade, binary, oracle, scan};

fn data(n: usize, k: usize, shape: &str) -> (Vec<Vec<u32>>, Vec<u32>) {
    let mut state = 82u32;
    let width = if shape == "hot" {
        8
    } else {
        u32::try_from(n).unwrap() * 4
    };
    let mut draw = || {
        state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        u32::try_from((u64::from(state) * u64::from(width)) >> 32).unwrap()
    };
    let rows = (0..k)
        .map(|_| {
            let mut row: Vec<_> = (0..n).map(|_| draw()).collect();
            row.sort_unstable();
            row
        })
        .collect();
    let mut queries: Vec<_> = (0..512).map(|_| draw()).collect();
    if shape == "tail" {
        queries.fill(u32::MAX);
    }
    if shape == "ordered" {
        queries.sort_unstable();
    }
    (rows, queries)
}

fn verify(rows: &[Vec<u32>], queries: &[u32]) {
    let c = Cascade::build(rows);
    let mut out = vec![0; rows.len()];
    let mut scan_tests = 0usize;
    let mut binary_tests = 0usize;
    for &q in queries {
        let expected = oracle(rows, q);
        scan(rows, q, &mut out);
        assert_eq!(expected, out);
        binary(rows, q, &mut out);
        assert_eq!(expected, out);
        c.query(q, &mut out);
        assert_eq!(expected, out);
        for (row, &pos) in rows.iter().zip(&expected) {
            scan_tests += (pos + 1).min(row.len());
            let _ = row.partition_point(|&x| {
                binary_tests += 1;
                x < q
            });
        }
    }
    println!(
        "{} {} {} {}",
        c.entries(),
        c.bytes(),
        scan_tests,
        binary_tests
    );
}

fn batch(
    method: &str,
    rows: &[Vec<u32>],
    queries: &[u32],
    index: Option<&Cascade>,
    out: &mut [usize],
) {
    for (&q, dst) in queries.iter().zip(out.chunks_exact_mut(rows.len())) {
        match method {
            "scan" => scan(rows, q, dst),
            "binary" => binary(rows, q, dst),
            "linked" => index.unwrap().query(q, dst),
            _ => unreachable!(),
        }
    }
    black_box(out);
}

fn main() {
    let args: Vec<_> = std::env::args().collect();
    if args.len() < 6 {
        return;
    }
    let n = args[1].parse().unwrap();
    let k = args[2].parse().unwrap();
    let (rows, queries) = data(n, k, &args[3]);
    let method = args[4].as_str();
    if method == "verify" {
        return verify(&rows, &queries);
    }
    let warm = args[5] == "warm";
    let qs = if warm { &queries[..] } else { &queries[..1] };
    let rounds = if warm {
        (131_072 / (n * k)).clamp(1, 128)
    } else {
        1
    };
    let index = (warm && method == "linked").then(|| Cascade::build(&rows));
    let mut out = vec![0; qs.len() * k];
    if warm {
        for _ in 0..2 {
            batch(method, &rows, qs, index.as_ref(), &mut out);
        }
    }
    let start = Instant::now();
    if warm {
        for _ in 0..rounds {
            batch(
                method,
                black_box(&rows),
                black_box(qs),
                index.as_ref(),
                &mut out,
            );
        }
    } else {
        let first = (method == "linked").then(|| Cascade::build(black_box(&rows)));
        batch(method, &rows, qs, first.as_ref(), &mut out);
        drop(first);
    }
    let elapsed = start.elapsed().as_nanos();
    for (&q, dst) in qs.iter().zip(out.chunks_exact(k)) {
        assert_eq!(oracle(&rows, q), dst);
    }
    let checksum = out
        .iter()
        .fold(0usize, |a, &v| a.wrapping_mul(31).wrapping_add(v));
    println!("{elapsed} {} {checksum}", rounds * qs.len());
}
