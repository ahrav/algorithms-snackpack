//! Walk through lower bounds for a duplicate run, a miss and the terminal rank.

use bounded_learned_sorted_indexes::{Model, reference};

fn main() {
    let keys = [10, 10, 20, 30, 30, 30, 100, 110];
    let model = Model::new(&keys, 1);
    for query in [10, 30, 31, 110, 111] {
        let rank = model.lower_bound(query);
        let bounds = model.bounds(query);
        assert_eq!(rank, reference(&keys, query));
        assert!((bounds.0..=bounds.1).contains(&rank));
        println!("{query}: rank={rank}, inclusive bounds={bounds:?}");
    }
}
