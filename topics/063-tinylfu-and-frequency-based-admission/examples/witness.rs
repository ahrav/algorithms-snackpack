//! Show scan rejection, immediate window reuse, and integer aging.

use tinylfu_and_frequency_based_admission::{Cache, Policy};

fn main() {
    let trace = [0, 0, 1, 1, 2, 0, 3, 3];
    for policy in [Policy::Lru, Policy::Tiny, Policy::Window] {
        let mut cache = Cache::new(policy, 2, 64, 32);
        let outcomes: String = trace
            .iter()
            .map(|&key| if cache.access(key) { 'H' } else { 'M' })
            .collect();
        println!("{policy:?} {outcomes}");
    }
    let mut cache = Cache::new(Policy::Tiny, 2, 64, 4);
    for key in [0, 0, 0, 1] {
        cache.access(key);
    }
    println!(
        "age H(0)={} H(1)={}",
        cache.estimate(0).unwrap(),
        cache.estimate(1).unwrap()
    );
}
