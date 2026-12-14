//! Show prefix and capture semantics, then repeat with a populated cache.
use regular_expression_automata::{Engine, Pattern, Plan, capture};
fn main() {
    let mut engine = Engine::new(Pattern::Choice, Plan::Large);
    for _ in 0..2 {
        let (ends, work) = engine.profile(b"aa");
        println!("ends={ends:?} hits={} misses={}", work.hits, work.misses);
    }
    println!(
        "short first {:?}, long first {:?}",
        capture(b"aa", false),
        capture(b"aa", true)
    );
}
