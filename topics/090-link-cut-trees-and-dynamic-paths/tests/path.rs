//! Compare both coefficients and rejected edit effects after each transition.
use topic_090::{
    Forest, Map, Method,
    Op::{self, Cut, Link, Path},
    Oracle,
    Reply::{Edited, Value},
};
const METHODS: [Method; 3] = [Method::Walk, Method::Parents, Method::LinkCut];
fn check(maps: &[Map], steps: &[Op]) {
    let mut reference = Oracle::new(maps);
    let mut forests = METHODS.map(|m| Forest::new(maps, m));
    for &op in steps {
        let expected = reference.step(op);
        for f in &mut forests {
            assert_eq!(f.step(op), expected, "{op:?}");
        }
        for u in 0..maps.len() {
            for v in 0..maps.len() {
                let path = Path(u, v);
                let expected = reference.step(path);
                for f in &mut forests {
                    assert_eq!(f.step(path), expected, "{op:?} then {path:?}");
                }
            }
        }
    }
}
#[test]
fn detour_and_preserved_side_branch() {
    for method in METHODS {
        let mut f = Forest::new(&[Map(1, 1), Map(2, 0), Map(1, 3), Map(4, 0)], method);
        for op in [Link(0, 1), Link(1, 2), Link(1, 3)] {
            assert_eq!(f.step(op), Edited(true));
        }
        for (op, expected) in [
            (Path(0, 3), Value(Some(Map(8, 8)))),
            (Cut(0, 2), Edited(false)),
            (Path(0, 2), Value(Some(Map(2, 5)))),
            (Path(2, 0), Value(Some(Map(2, 7)))),
            (Link(2, 3), Edited(false)),
            (Path(3, 0), Value(Some(Map(8, 1)))),
            (Cut(2, 1), Edited(true)),
            (Path(0, 2), Value(None)),
            (Cut(1, 2), Edited(false)),
            (Link(3, 2), Edited(true)),
            (Path(0, 2), Value(Some(Map(8, 11)))),
            (Path(2, 0), Value(Some(Map(8, 25)))),
        ] {
            assert_eq!(f.step(op), expected, "{method:?} {op:?}");
        }
    }
}
#[test]
fn every_four_edit_history_on_three_vertices() {
    let labels = [Map(0, 5), Map(u32::MAX, 1), Map(3, u32::MAX)];
    let edits = [
        Link(0, 1),
        Link(0, 2),
        Link(1, 2),
        Cut(0, 1),
        Cut(0, 2),
        Cut(1, 2),
    ];
    for mut code in 0..6_usize.pow(4) {
        let steps: [Op; 4] = std::array::from_fn(|_| {
            let digit = code % 6;
            code /= 6;
            edits[digit]
        });
        check(&labels, &steps);
    }
}
#[test]
fn singleton_and_self_edits() {
    check(&[Map(0, 8)], &[Link(0, 0), Cut(0, 0), Path(0, 0)]);
    for m in METHODS {
        assert_eq!(Forest::new(&[], m).bytes(), 0);
    }
}
#[test]
fn long_mixed_trace_without_intervening_probes() {
    let labels: Vec<_> = (1..=31).map(|i| Map(i, i * i)).collect();
    let mut seed = 19_u32;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        seed as usize
    };
    let mut reference = Oracle::new(&labels);
    let mut forests = METHODS.map(|m| Forest::new(&labels, m));
    for i in 0..20000 {
        let u = next() % labels.len();
        let v = next() % labels.len();
        let op = match next() % 5 {
            0 => Link(u, v),
            1 | 2 => Cut(u, v),
            _ => Path(u, v),
        };
        let expected = reference.step(op);
        for f in &mut forests {
            assert_eq!(f.step(op), expected, "step {i}, {op:?}");
        }
    }
}
