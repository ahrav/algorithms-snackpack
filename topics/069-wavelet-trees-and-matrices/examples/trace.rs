//! Prints one quantile, rank and frequency answer for each layout.

use wavelet_trees_and_matrices::{Index, Kind};

fn main() {
    let sequence = [2, 0, 3, 1, 2, 0, 1, 3];
    for kind in [Kind::Tree, Kind::Matrix] {
        let index = Index::new(&sequence, 4, kind).unwrap();
        println!(
            "{kind:?}: quantile={:?}, rank={:?}, frequency={:?}",
            index.quantile(1, 7, 3),
            index.rank(2, 7),
            index.frequency(1, 7, 1, 3)
        );
    }
}
