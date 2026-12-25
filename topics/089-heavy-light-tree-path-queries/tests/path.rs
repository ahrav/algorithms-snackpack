//! Cross-check ordered paths and invalid construction.
use topic_089::{Map, Method, Oracle, Paths};
const METHODS: [Method; 3] = [Method::Walk, Method::Blocks, Method::Tree];

#[test]
fn malformed_and_singleton() {
    for method in METHODS {
        for (p, n) in [
            (&[][..], 0),
            (&[1], 1),
            (&[0, 1], 2),
            (&[0, 2, 0], 3),
            (&[0], 0),
        ] {
            assert!(Paths::new(p, &vec![Map::ID; n], method).is_none());
        }
        let mut t = Paths::new(&[0], &[Map(1, 9)], method).unwrap();
        assert_eq!(t.query(0, 0), Map(1, 9));
        t.set(0, Map(0, 4));
        assert_eq!(t.query(0, 0), Map(0, 4));
    }
}

#[test]
fn ordered_fragments_and_meeting_slot() {
    for method in METHODS {
        let mut p = Paths::new(
            &[0, 0, 0, 1, 1, 2, 2],
            &[1, 2, 3, 4, 5, 6, 7].map(|d| Map(10, d)),
            method,
        )
        .unwrap();
        assert_eq!(p.query(3, 6), Map(100_000, 42137));
        assert_eq!(p.query(6, 3), Map(100_000, 73124));
        assert_eq!(p.query(3, 4), Map(1000, 425));
        p.set(0, Map(0, 9));
        assert_eq!(p.query(3, 6), Map(0, 937));
        assert_eq!(p.query(6, 3), Map(0, 924));
        assert_eq!(p.query(3, 4), Map(1000, 425));
    }
}

fn verify(parent: &[usize], indices: &[usize], changes: &[usize]) {
    let values: Vec<_> = (1..=u32::try_from(parent.len()).unwrap())
        .map(|i| Map(i * 2 + 1, i * i))
        .collect();
    let mut oracle = Oracle::new(parent, &values);
    let mut methods = METHODS.map(|m| Paths::new(parent, &values, m).unwrap());
    for change in std::iter::once(None).chain(changes.iter().copied().map(Some)) {
        if let Some(i) = change {
            let m = Map(u32::MAX, u32::MAX - 3);
            oracle.set(i, m);
            for p in &mut methods {
                p.set(i, m);
            }
        }
        for &u in indices {
            for &v in indices {
                let expected = oracle.query(u, v).0;
                for (method, p) in METHODS.iter().zip(&methods) {
                    assert_eq!(
                        p.query(u, v),
                        expected,
                        "{method:?} {u} to {v} after {change:?}"
                    );
                }
            }
        }
    }
}

#[test]
fn all_increasing_trees_of_size_seven() {
    let mut parent = [0; 7];
    for mut code in 0..720 {
        for (i, p) in parent.iter_mut().enumerate().skip(1) {
            *p = code % i;
            code /= i;
        }
        verify(&parent, &[0, 1, 2, 3, 4, 5, 6], &[0, 4, 6]);
    }
}

#[test]
fn block_cuts_padding_and_iterative_construction() {
    let parent: Vec<_> = (0usize..97).map(|i| i.saturating_sub(1)).collect();
    let indices = [0, 1, 30, 31, 32, 33, 63, 64, 65, 95, 96];
    verify(&parent, &indices, &indices);
    let line: Vec<_> = (0usize..100_000).map(|i| i.saturating_sub(1)).collect();
    let values = vec![Map(1, 1); line.len()];
    for m in METHODS {
        let p = Paths::new(&line, &values, m).unwrap();
        assert_eq!(p.query(line.len() - 1, 0), Map(1, 100_000));
    }
}
