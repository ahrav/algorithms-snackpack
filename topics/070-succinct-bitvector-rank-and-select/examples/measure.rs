//! One process measures a single layout and emits its answers for verification.

use std::hint::black_box;
use std::io::{self, BufRead, Write};
use std::time::{Duration, Instant};

use succinct_bitvector_rank_and_select::{Bitmap, Index, Method};

const REPEATS: u32 = 16;

#[derive(Clone, Copy)]
enum Query {
    Rank(usize),
    Select(usize),
    Record(usize),
}

impl Query {
    fn answer(self, index: &Index<'_>) -> [usize; 3] {
        match self {
            Self::Rank(end) => [index.rank1(end).unwrap(), 0, 0],
            Self::Select(ordinal) => [index.select1(ordinal).unwrap(), 0, 0],
            Self::Record(byte) => {
                let (ordinal, range) = index.record_at(byte).unwrap();
                [ordinal, range.start, range.end]
            }
        }
    }
}

fn batch(index: &Index<'_>, queries: &[Query]) -> Duration {
    let start = Instant::now();
    for _ in 0..REPEATS {
        for &query in black_box(queries) {
            black_box(query.answer(black_box(index)));
        }
    }
    start.elapsed() / REPEATS
}

fn main() -> io::Result<()> {
    let method = match std::env::args().nth(1).as_deref() {
        Some("scan") => Method::Scan,
        Some("dense") => Method::Dense,
        Some("block") => Method::Block,
        Some("sampled") => Method::Sampled,
        _ => panic!("expected scan, dense, block, or sampled"),
    };
    let mut lines = io::stdin().lock().lines();
    let len = lines.next().unwrap()?.parse().unwrap();
    let words: Vec<_> = lines
        .next()
        .unwrap()?
        .split_whitespace()
        .map(|word| u64::from_str_radix(word, 16).unwrap())
        .collect();
    let queries: Vec<_> = lines
        .map(|line| {
            let line = line?;
            let (kind, value) = line.split_once(' ').unwrap();
            let value = value.parse().unwrap();
            Ok(match kind {
                "R" => Query::Rank(value),
                "S" => Query::Select(value),
                "B" => Query::Record(value),
                _ => panic!("unknown query"),
            })
        })
        .collect::<io::Result<_>>()?;
    let bitmap = Bitmap::new(&words, len).unwrap();

    let start = Instant::now();
    let index = black_box(Index::new(black_box(bitmap), method));
    let build = start.elapsed();
    let bytes = index.storage_bytes();
    for &query in &queries {
        black_box(query.answer(&index));
    }
    let query = batch(&index, &queries);
    let answers: Vec<_> = queries.iter().map(|query| query.answer(&index)).collect();
    let start = Instant::now();
    drop(black_box(index));
    let teardown = start.elapsed();

    let mut output = io::BufWriter::new(io::stdout().lock());
    writeln!(
        output,
        "{} {} {} {} {} {} {}",
        build.as_nanos(),
        query.as_nanos(),
        teardown.as_nanos(),
        bytes.0,
        bytes.1,
        bytes.2,
        bytes.3
    )?;
    for [first, second, third] in answers {
        writeln!(output, "{first} {second} {third}")?;
    }
    output.flush()
}
