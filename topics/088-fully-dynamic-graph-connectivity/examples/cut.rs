//! An edge ID is its position. Endpoints can repeat.
type Edge = (usize, usize);
fn side(edges: &[Edge], ids: &[usize], from: usize) -> [bool; 6] {
    let mut seen = [false; 6];
    seen[from] = true;
    loop {
        let old = seen;
        for &id in ids {
            let (u, v) = edges[id];
            seen[u] |= old[v];
            seen[v] |= old[u];
        }
        if old == seen {
            return seen;
        }
    }
}
fn main() {
    // AB BC CD DE EF AC BF
    let edges = [(0, 1), (1, 2), (2, 3), (3, 4), (4, 5), (0, 2), (1, 5)];
    let mut live: Vec<_> = (0..7).collect();
    let mut tree: Vec<_> = (0..5).collect();
    for (removed, answer) in [(2, true), (6, false)] {
        tree.retain(|&i| i != removed);
        live.retain(|&i| i != removed);
        let left = side(&edges, &tree, 0);
        assert_eq!(left, [true, true, true, false, false, false]);
        let replacement = live.iter().copied().find(|&i| {
            let (u, v) = edges[i];
            left[u] != left[v]
        });
        if let Some(i) = replacement {
            tree.push(i);
        }
        for u in 0..6 {
            assert_eq!(side(&edges, &tree, u), side(&edges, &live, u));
        }
        assert_eq!(side(&edges, &tree, 0)[5], answer);
        println!("removed={removed} replacement={replacement:?} connected(A,F)={answer}");
    }
}
