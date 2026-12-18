//! Compare all three candidates with independent counts on original rows.
use topic_082::{Cascade, binary, oracle, scan};

fn check(rows: &[Vec<u32>], queries: &[u32]) {
    let index = Cascade::build(rows);
    let total = rows.iter().map(Vec::len).sum::<usize>();
    assert!(index.entries() < 2 * total || index.entries() == 0 && total == 0);
    for &q in queries {
        let expected = oracle(rows, q);
        let mut got = vec![usize::MAX; rows.len()];
        for f in [scan, binary] {
            got.fill(usize::MAX);
            f(rows, q, &mut got);
            assert_eq!(got, expected);
        }
        got.fill(usize::MAX);
        index.query(q, &mut got);
        assert_eq!(got, expected, "q={q} rows={rows:?}");
    }
}
#[test]
fn copied_keys_and_equal_predecessors() {
    let rows = [vec![1, 9], vec![2, 5, 5, 8], vec![0, 4, 5, 5, 7, 10]];
    assert_eq!(Cascade::build(&rows).entries(), 18);
    assert_eq!(oracle(&rows, 5), [1, 1, 2]);
    assert_eq!(oracle(&rows, 6), [1, 3, 4]);
    check(&rows, &[0, 4, 5, 6, 7, 9, 10, 11, u32::MAX]);
}
#[test]
fn empty_odd_tail_and_limits() {
    check(&[], &[0, 1]);
    check(
        &[
            vec![],
            vec![0],
            vec![],
            vec![1, 3, 6, 6, 9],
            vec![u32::MAX; 9],
        ],
        &[0, 1, 5, 6, 9, 10, u32::MAX],
    );
    check(&[vec![], vec![1, 3, 6, 6, 9]], &[6, 9, 10]);
}
#[test]
fn all_short_chains() {
    let mut lists = vec![vec![]];
    for n in 1..=3 {
        for mut bits in 0..3u32.pow(n) {
            let mut row = Vec::new();
            for _ in 0..n {
                row.push(bits % 3);
                bits /= 3;
            }
            if row.is_sorted() {
                lists.push(row);
            }
        }
    }
    assert_eq!(lists.len(), 20);
    for a in &lists {
        for b in &lists {
            for c in &lists {
                check(&[a.clone(), b.clone(), c.clone()], &[0, 1, 2, 3]);
            }
        }
    }
}
#[test]
fn snapshots_are_independent() {
    let mut rows = [vec![3], vec![2, 4]];
    let old = Cascade::build(&rows);
    rows[1][0] = 4;
    let mut out = [0; 2];
    old.query(3, &mut out);
    assert_eq!(out, [0, 1]);
    Cascade::build(&rows).query(3, &mut out);
    assert_eq!(out, [0, 0]);
}
