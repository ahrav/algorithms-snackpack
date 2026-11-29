//! Replay one policy in one process. The timed segment consumes preloaded keys.

use std::fs;
use std::hint::black_box;
use std::time::Instant;
use tinylfu_and_frequency_based_admission::{Cache, Policy};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let policy = match args[1].as_str() {
        "lru" => Policy::Lru,
        "tiny" => Policy::Tiny,
        "unaged" => Policy::Unaged,
        "window" => Policy::Window,
        _ => panic!("unknown policy"),
    };
    let capacity = args[2].parse().unwrap();
    let width = args[3].parse().unwrap();
    let period = args[4].parse().unwrap();
    let warm_count: usize = args[5].parse().unwrap();
    let keys: Vec<u32> = fs::read_to_string(&args[6])
        .unwrap()
        .split_whitespace()
        .map(|key| key.parse().unwrap())
        .collect();
    let start = Instant::now();
    let mut cache = Cache::new(policy, capacity, width, period);
    let setup = start.elapsed().as_nanos();
    if args.get(7).is_some_and(|mode| mode == "--audit") {
        let outcomes: String = keys
            .iter()
            .map(|&key| if cache.access(key) { '1' } else { '0' })
            .collect();
        println!("{outcomes}");
        return;
    }

    let (warm, timed) = keys.split_at(warm_count);
    let start = Instant::now();
    let warm_hits = count_hits(&mut cache, warm);
    let warm_ns = start.elapsed().as_nanos();
    let start = Instant::now();
    let hits = count_hits(&mut cache, timed);
    let ns = start.elapsed().as_nanos();
    let start = Instant::now();
    drop(black_box(cache));
    let teardown = start.elapsed().as_nanos();
    println!("{hits} {ns} {setup} {warm_hits} {warm_ns} {teardown}");
}

fn count_hits(cache: &mut Cache, keys: &[u32]) -> usize {
    black_box(keys)
        .iter()
        .map(|&key| usize::from(cache.access(key)))
        .sum()
}
