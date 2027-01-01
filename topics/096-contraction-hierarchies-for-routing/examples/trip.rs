//! Rebuild when a single road changes cost.
use topic_096::{Network, oracle, verify};

fn main() {
    for ch in [4, 7] {
        let roads = [
            (0, 1, 2),
            (1, 2, 3),
            (2, 3, ch),
            (3, 4, 1),
            (0, 5, 5),
            (1, 5, 3),
            (5, 4, 7),
        ];
        let order = [1, 2, 0, 4, 5, 3];
        for mode in [None, Some(&order[..])] {
            let g = Network::new(6, &roads, mode);
            let r = g.route(0, 4);
            verify(&roads, 0, 4, oracle(6, &roads, 0)[4], r.as_ref());
            println!("C to H {ch}, shortcuts {}, {r:?}", g.shortcuts);
        }
    }
}
