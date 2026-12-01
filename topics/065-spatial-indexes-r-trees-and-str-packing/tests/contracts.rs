//! Closed spatial search and independent geometry contracts.

use spatial_indexes::{Index, Method, Rect, Segment, reference};

const METHODS: [Method; 3] = [Method::Scan, Method::Incremental, Method::Str];

fn assert_query(index: &Index<'_>, rect: Rect, candidates: &[usize], hits: &[usize]) {
    let mut inspected = Vec::new();
    let counts = index.inspect(rect, |id, hit| inspected.push((id, hit)));
    inspected.sort_unstable();
    assert_eq!(
        inspected.iter().map(|&(id, _)| id).collect::<Vec<_>>(),
        candidates
    );
    assert_eq!(
        inspected
            .iter()
            .filter_map(|&(id, hit)| hit.then_some(id))
            .collect::<Vec<_>>(),
        hits
    );
    assert_eq!(counts.candidates, candidates.len());
    assert_eq!(counts.hits, hits.len());
    let mut actual = Vec::new();
    index.query(rect, |id| actual.push(id));
    actual.sort_unstable();
    assert_eq!(actual, hits);
}

#[test]
fn closed_boxes_distinguish_candidates_from_hits_and_preserve_ids() {
    let routes = [
        Segment::new((0, 0), (4, 4)),
        Segment::new((4, 0), (0, 4)),
        Segment::new((6, 0), (10, 4)),
        Segment::new((2, 2), (2, 2)),
        Segment::new((4, 4), (0, 0)),
    ];
    for method in METHODS {
        let index = Index::new(&routes, method);
        assert_query(&index, Rect::new((1, 1), (1, 1)), &[0, 1, 4], &[0, 4]);
        assert_query(
            &index,
            Rect::new((2, 2), (2, 2)),
            &[0, 1, 3, 4],
            &[0, 1, 3, 4],
        );
        assert_query(&index, Rect::new((4, 4), (5, 5)), &[0, 1, 4], &[0, 4]);
        assert_query(&index, Rect::new((12, 12), (11, 11)), &[], &[]);
        assert_query(
            &Index::new(&[], method),
            Rect::new((0, 0), (1, 1)),
            &[],
            &[],
        );
    }
}

#[test]
fn exact_geometry_handles_extremes_vertical_lines_and_fractional_crossings() {
    let routes = [
        Segment::new((i32::MIN, i32::MIN), (i32::MAX, i32::MAX)),
        Segment::new((i32::MIN, i32::MAX), (i32::MAX, i32::MIN)),
        Segment::new((0, -9), (0, 9)),
        Segment::new((0, 0), (3, 2)),
        Segment::new((1, -1), (4, -1)),
    ];
    for method in METHODS {
        let index = Index::new(&routes, method);
        assert_query(
            &index,
            Rect::new((i32::MAX, i32::MAX), (i32::MAX, i32::MAX)),
            &[0, 1],
            &[0],
        );
        assert_query(&index, Rect::new((0, 0), (0, 0)), &[0, 1, 2, 3], &[0, 2, 3]);
        assert_query(&index, Rect::new((2, 0), (2, 1)), &[0, 1, 3], &[]);
        assert_query(&index, Rect::new((2, 1), (2, 2)), &[0, 1, 3], &[0, 3]);
        assert_query(&index, Rect::new((2, -1), (2, -1)), &[0, 1, 4], &[4]);
    }
}

#[test]
fn repeated_root_and_child_splits_match_exhaustive_geometry() {
    let rows = (0..337)
        .map(|i| {
            let x = (i * 37) % 43 - 21;
            let y = (i * 89) % 71 - 35;
            Segment::new((x, y), (x + i % 14, y + (i % 25) - 12))
        })
        .collect::<Vec<_>>();
    for method in METHODS {
        for len in [7, 8, 9, 63, 64, 65, 337] {
            let index = Index::new(&rows[..len], method);
            for i in 0..97 {
                let x = (i * 7) % 45 - 22;
                let y = (i * 13) % 73 - 36;
                let rect = Rect::new((x, y), (x + i % 8, y + i % 7));
                let ids = |f: fn(Segment, Rect) -> bool| {
                    rows[..len]
                        .iter()
                        .enumerate()
                        .filter_map(|(id, &seg)| f(seg, rect).then_some(id))
                        .collect::<Vec<_>>()
                };
                assert_query(
                    &index,
                    rect,
                    &ids(reference::candidate),
                    &ids(reference::intersects),
                );
            }
        }
    }
}

#[test]
fn full_overlap_visits_every_object_but_pruning_can_skip_every_object() {
    let rows = vec![Segment::new((0, 0), (40, 40)); 64];
    for method in [Method::Incremental, Method::Str] {
        let index = Index::new(&rows, method);
        let full = index.inspect(Rect::new((10, 10), (10, 10)), |_, _| {});
        assert_eq!(
            (full.object_boxes, full.candidates, full.hits),
            (64, 64, 64)
        );
        assert!(full.node_boxes > 1);
        let outside = index.inspect(Rect::new((-2, -2), (-1, -1)), |_, _| {});
        assert_eq!(
            (outside.node_boxes, outside.object_boxes, outside.candidates),
            (1, 0, 0)
        );
    }
}
