//! A single backward step restores a second feasible route.
use topic_092::{Method, minimum_cut, profile, verify};

fn main() {
    // Vertex order: s, A, B, X, Y, t.
    for capacity in [1, 0] {
        let edges = [
            (0, 1, 1),
            (0, 2, 1),
            (1, 3, 1),
            (1, 4, capacity),
            (2, 3, 1),
            (3, 5, 1),
            (4, 5, 1),
        ];
        for method in [Method::EdmondsKarp, Method::Dinic] {
            let (s, w) = profile(6, &edges, method).unwrap();
            assert!(verify(6, &edges, &s));
            assert_eq!(minimum_cut(6, &edges), Some(s.value));
            println!(
                "{method:?} A->Y={capacity} value={} flow={:?} side={:?} reversals={}",
                s.value, s.flow, s.side, w.reversals
            );
        }
    }
}
