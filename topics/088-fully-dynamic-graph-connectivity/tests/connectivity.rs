//! Independent Boolean closure over live IDs, with a separate witness audit.
use topic_088::{Graph, METHODS, Method};
type Slots = Vec<Option<[usize; 2]>>;
fn closure(n: usize, items: impl Iterator<Item = [usize; 2]>) -> Vec<u64> {
    let mut rows: Vec<u64> = (0..n).map(|v| 1 << v).collect();
    for [a, b] in items {
        rows[a] |= 1 << b;
        rows[b] |= 1 << a;
    }
    for k in 0..n {
        for i in 0..n {
            if rows[i] >> k & 1 == 1 {
                rows[i] |= rows[k];
            }
        }
    }
    rows
}

fn audit(n: usize, g: &mut Graph, live: &Slots, m: Method) {
    let oracle = closure(n, live.iter().flatten().copied());
    for (i, &row) in oracle.iter().enumerate() {
        for j in 0..n {
            assert_eq!(
                g.connected(i, j),
                row >> j & 1 == 1,
                "{m:?} {i} {j} {live:?}"
            );
        }
    }
    for (id, e) in live.iter().enumerate() {
        assert_eq!(g.slot(id).is_some(), e.is_some());
    }
    if m == Method::Walk {
        return;
    }
    for i in 0..=n.ilog2() as usize {
        let tree = || {
            live.iter().enumerate().filter_map(|(id, e)| {
                let (chosen, level) = g.slot(id)?;
                (chosen && level >= i).then_some(*e).flatten()
            })
        };
        let witness = closure(n, tree());
        let components = witness
            .iter()
            .enumerate()
            .filter(|(v, row)| row.trailing_zeros() as usize == *v)
            .count();
        assert_eq!(tree().count() + components, n);
        if i == 0 {
            assert_eq!(witness, oracle);
        }
        for &row in &witness {
            assert!(row.count_ones() as usize <= n >> i);
        }
        for (id, e) in live.iter().enumerate() {
            if let Some([a, b]) = *e {
                let (_, level) = g.slot(id).unwrap();
                assert!(level <= n.ilog2() as usize);
                if level == i {
                    assert_eq!(witness[a] >> b & 1, 1);
                }
            }
        }
    }
}

#[test]
fn all_four_vertex_toggle_histories_of_length_five() {
    let edges = [[0, 1], [0, 2], [0, 3], [1, 2], [1, 3], [2, 3]];
    for m in METHODS {
        for mut code in 0..6usize.pow(5) {
            let mut g = Graph::new(4, 6, m);
            let mut live = vec![None; 6];
            for _ in 0..5 {
                let id = code % 6;
                code /= 6;
                if live[id].take().is_some() {
                    g.remove(id);
                } else {
                    g.insert(id, edges[id]);
                    live[id] = Some(edges[id]);
                }
                audit(4, &mut g, &live, m);
            }
        }
    }
}

#[test]
fn mixed_streams_keep_the_partition_and_level_certificates() {
    for m in METHODS {
        let mut x = 88_usize;
        let mut draw = |limit: usize| {
            x = x.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (x >> 12) % limit
        };
        for n in [1, 2, 3, 6, 9, 16, 23] {
            let slots = 3 * n;
            let mut g = Graph::new(n, slots, m);
            let mut live = vec![None; slots];
            for _ in 0..1500 {
                let id = draw(slots);
                if live[id].take().is_some() {
                    g.remove(id);
                } else {
                    let edge = [draw(n), draw(n)];
                    live[id] = Some(edge);
                    g.insert(id, edge);
                }
                audit(n, &mut g, &live, m);
            }
        }
    }
}

#[test]
fn promoted_spare_relinks_both_levels_then_search_falls_back() {
    let mut g = Graph::new(8, 10, Method::Levels);
    for i in 0..7 {
        g.insert(i, [i, i + 1]);
    }
    g.insert(7, [0, 2]);
    g.remove(3);
    assert_eq!(g.slot(7), Some((false, 1)));
    assert_eq!(g.slot(0), Some((true, 1)));
    assert!(!g.connected(0, 7));
    g.insert(8, [3, 4]);
    g.insert(9, [0, 7]);
    g.remove(0);
    assert_eq!(g.slot(7), Some((true, 1)));
    assert!(g.connected(0, 7));
    g.remove(7);
    assert_eq!(g.slot(9), Some((true, 0)));
    assert!(g.connected(0, 7));
    g.remove(9);
    assert!(!g.connected(0, 7));
}

#[test]
fn parallel_ids_and_reused_loop_slot() {
    for m in METHODS {
        let mut g = Graph::new(3, 3, m);
        g.insert(0, [1, 1]);
        g.insert(1, [0, 1]);
        g.insert(2, [1, 0]);
        g.remove(1);
        assert!(g.connected(0, 1));
        g.remove(0);
        g.insert(0, [1, 2]);
        assert!(g.connected(0, 2));
        g.remove(2);
        assert!(!g.connected(0, 2));
        assert!(g.connected(1, 2));
    }
}
