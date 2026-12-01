//! Candidate and exact IDs for the lesson example.

use spatial_indexes::{Index, Method, Rect, Segment};

fn main() {
    let routes = [
        Segment::new((0, 0), (4, 4)),
        Segment::new((0, 4), (4, 0)),
        Segment::new((6, 0), (10, 4)),
        Segment::new((2, 2), (2, 2)),
    ];
    for point in [(1, 1), (2, 2)] {
        for method in [Method::Scan, Method::Incremental, Method::Str] {
            let mut candidates = Vec::new();
            let mut hits = Vec::new();
            let index = Index::new(&routes, method);
            index.inspect(Rect::new(point, point), |id, hit| {
                candidates.push(id + 1);
                if hit {
                    hits.push(id + 1);
                }
            });
            candidates.sort_unstable();
            hits.sort_unstable();
            println!("{method:?} {point:?} candidates={candidates:?} exact={hits:?}");
        }
    }
}
