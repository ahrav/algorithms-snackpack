//! Full pair checks. Sorting preserves duplicates.
use topic_084::{Segment, all_pairs, spans, sweep};
fn compare(s: &[Segment]) -> Vec<(usize, usize)> {
    let want = all_pairs(s).pairs;
    for mut got in [spans(s), sweep(s)] {
        got.pairs.sort_unstable();
        assert_eq!(got.pairs, want, "{s:?}");
    }
    want
}
fn seg(a: i16, b: i16, c: i16, d: i16) -> Segment {
    Segment::new((a, b), (c, d)).unwrap()
}

#[test]
fn group_and_new_neighbor() {
    let s = [
        seg(0, 0, 6, 6),
        seg(0, 3, 6, 3),
        seg(6, 0, 0, 6),
        seg(0, 5, 6, 5),
    ];
    assert_eq!(compare(&s), [(0, 1), (0, 2), (0, 3), (1, 2), (2, 3)]);
    assert_eq!(sweep(&s).events, 11);
}
#[test]
fn same_x_distinct_points() {
    let s = [
        seg(0, 0, 4, 4),
        seg(0, 4, 4, 0),
        seg(0, 8, 4, 12),
        seg(0, 12, 4, 8),
    ];
    assert_eq!(compare(&s), [(0, 1), (2, 3)]);
    assert_eq!(sweep(&s).events, 10);
}
#[test]
fn boundaries() {
    assert!(Segment::new((1, 1), (1, 2)).is_none());
    assert!(Segment::new((1, 1), (1, 1)).is_none());
    assert!(compare(&[]).is_empty());
    let (l, h) = (i16::MIN, i16::MAX);
    let a = seg(l, l, h, h);
    assert!(compare(&[a]).is_empty());
    assert_eq!(
        compare(&[a, a, seg(l, h, h, l), seg(0, 0, 1, 1), seg(1, 1, 2, 1)]).len(),
        8
    );
    let lines = [seg(0, 0, 3, 1), seg(0, 1, 3, 0), seg(0, 2, 3, -1)];
    assert_eq!(compare(&lines).len(), 3);
    assert_eq!(sweep(&lines).events, 7);
}
#[test]
fn exhaustive_small_and_sampled() {
    let mut pool = Vec::new();
    for x in -1..1 {
        for y in -1..=1 {
            for u in x + 1..=1 {
                for v in -1..=1 {
                    pool.push(seg(x, y, u, v));
                }
            }
        }
    }
    for &a in &pool {
        for &b in &pool {
            for &c in &pool {
                compare(&[a, b, c]);
            }
        }
    }
    let mut state = 84_u64;
    let mut next = || {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1);
        i16::from_be_bytes(state.to_be_bytes()[..2].try_into().unwrap())
    };
    for limit in [5, 19, i16::MAX] {
        for _ in 0..500 {
            let mut xy = || (next() % limit, next() % limit);
            let mut s: Vec<_> = (0..25).filter_map(|_| Segment::new(xy(), xy())).collect();
            let expected = compare(&s);
            s.reverse();
            let mut renumbered: Vec<_> = compare(&s)
                .into_iter()
                .map(|(a, b)| (s.len() - 1 - b, s.len() - 1 - a))
                .collect();
            renumbered.sort_unstable();
            assert_eq!(renumbered, expected);
        }
    }
}
