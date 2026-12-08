//! Show the difference between a slot and proof of membership.

use minimal_perfect_hashing::{Index, Method};

fn main() {
    let entries = [(7, 70), (21, 210), (44, 440), (90, 900)];
    for method in [Method::Sorted, Method::Peeling, Method::Splitting] {
        let index = Index::build(method, &entries).expect("fixture builds");
        for (key, value) in entries {
            let slot = index.candidate_slot(key).expect("member has a slot");
            assert_eq!(index.get(key), Some(value));
            println!("{method:?} key={key} slot={slot} value={value}");
        }
        let absent = (100..1000)
            .find(|&key| index.candidate_slot(key).is_some())
            .unwrap_or(100);
        assert_eq!(index.get(absent), None);
        println!(
            "{method:?} absent={absent} candidate={:?} exact=None",
            index.candidate_slot(absent)
        );
    }
}
