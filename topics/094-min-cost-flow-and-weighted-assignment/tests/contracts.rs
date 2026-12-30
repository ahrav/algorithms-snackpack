//! Independent small models and witness rejection tests.
use topic_094::{
    Arc, Error, Row, enumerate, flow, hungarian, network, valid_assignment, valid_flow, via_flow,
};

fn compare(c: &[Row]) {
    let want = enumerate(c);
    for got in [hungarian(c), via_flow(c)] {
        assert_eq!(
            got.as_ref().map(|a| a.cost),
            want.as_ref().map(|a| a.cost),
            "{c:?}"
        );
        if let Ok(a) = got {
            assert!(valid_assignment(c, &a));
        }
    }
    if let Ok((arcs, f)) = network(c) {
        assert!(valid_flow(
            2 * c.len() + 2,
            &arcs,
            u32::try_from(c.len()).unwrap(),
            &f
        ));
    }
}
#[test]
fn every_small_table() {
    for n in 0..=3usize {
        for mut key in 0..3usize.pow(u32::try_from(n * n).unwrap()) {
            let mut c = vec![vec![None; n]; n];
            for w in c.iter_mut().flatten() {
                *w = [None, Some(0), Some(7)][key % 3];
                key /= 3;
            }
            compare(&c);
        }
    }
}
#[test]
fn labels_and_eligibility() {
    let mut c = vec![vec![Some(1), Some(3)], vec![Some(2), Some(10)]];
    let mut a = hungarian(&c).unwrap();
    assert_eq!(a.jobs, [1, 0]);
    assert_eq!(a.cost, 5);
    assert!(a.labels.is_some());
    a.labels = Some((vec![3, 4], vec![-2, 0]));
    assert!(valid_assignment(&c, &a));
    c[1][1] = Some(3);
    assert!(!valid_assignment(&c, &a));
    c[1][1] = Some(4);
    assert!(valid_assignment(&c, &a));
    a.labels = Some((vec![2, 4], vec![-2, 0]));
    assert!(!valid_assignment(&c, &a));
    a.labels = None;
    a.cost = 6;
    assert!(!valid_assignment(&c, &a));
    a.jobs = vec![0, 0];
    a.cost = 3;
    assert!(!valid_assignment(&c, &a));
    c[1][0] = None;
    a.jobs = vec![1, 0];
    a.cost = 5;
    assert!(!valid_assignment(&c, &a));
}
#[test]
fn earlier_slack_and_width() {
    compare(&[vec![Some(0), None], vec![Some(1), Some(5)]]);
    compare(&[vec![Some(u32::MAX); 2], vec![Some(u32::MAX); 2]]);
    compare(&[vec![Some(0)], vec![]]);
    assert_eq!(enumerate(&vec![vec![None; 10]; 10]), Err(Error::Budget));
    assert_eq!(
        hungarian(&[vec![None, None], vec![Some(1), Some(2)]]),
        Err(Error::Infeasible)
    );
}
fn arc(from: usize, to: usize, cap: u32, price: u32) -> Arc {
    Arc {
        from,
        to,
        cap,
        price,
    }
}
#[test]
fn general_network_enumeration() {
    // Parallel, opposite, zero-capacity and disconnected arcs.
    for mut key in 0..4usize.pow(5) {
        let mut g = Vec::new();
        for (u, v) in [(0, 1), (0, 1), (1, 0), (1, 2), (0, 2)] {
            let (q, w) = [(0, 0), (1, 7), (2, 0), (2, 3)][key % 4];
            key /= 4;
            g.push(arc(u, v, q, w));
        }
        let mut oracle = [None; 6];
        for mut k in 0..243u32 {
            let mut b = [0i32; 3];
            let mut cost = 0;
            let mut fits = true;
            for e in &g {
                let x = k % 3;
                k /= 3;
                fits &= x <= e.cap;
                b[e.from] += i32::try_from(x).unwrap();
                b[e.to] -= i32::try_from(x).unwrap();
                cost += i128::from(x * e.price);
            }
            if fits && b[1] == 0 {
                let slot = &mut oracle[usize::try_from(b[0]).unwrap()];
                *slot = Some(cost.min(slot.unwrap_or(i128::MAX)));
            }
        }
        for (i, expected) in oracle.into_iter().enumerate() {
            let need = u32::try_from(i).unwrap();
            let got = flow(3, &g, need);
            if let Some(cost) = expected {
                let f = got.unwrap();
                assert_eq!(f.cost, cost);
                assert!(valid_flow(3, &g, need, &f));
            } else {
                assert_eq!(got.unwrap_err(), Error::Infeasible);
            }
        }
    }
}
#[test]
fn both_directions_and_balances() {
    let g = [arc(0, 1, 2, 3), arc(1, 3, 2, 4), arc(2, 3, 1, 0)];
    let mut f = flow(4, &g, 1).unwrap();
    assert!(valid_flow(4, &g, 1, &f));
    assert!(!valid_flow(4, &g, 2, &f));
    f.potential[2] = 0;
    assert!(!valid_flow(4, &g, 1, &f));
    f.potential[2] = 7;
    f.potential[1] = 2;
    assert!(!valid_flow(4, &g, 1, &f));
    f.potential[1] = 3;
    f.cost = 0;
    assert!(!valid_flow(4, &g, 1, &f));
    f.sent = vec![3, 3, 0];
    f.cost = 21;
    assert!(!valid_flow(4, &g, 3, &f));
    f.sent = vec![1, 0, 0];
    f.cost = 3;
    assert!(!valid_flow(4, &g, 1, &f));
    assert_eq!(flow(4, &[arc(4, 0, 0, 0)], 0).unwrap_err(), Error::Input);
    assert_eq!(flow(1, &[], 0).unwrap_err(), Error::Input);
}
#[test]
fn saturation_and_large_product() {
    let g = [arc(0, 1, u32::MAX, u32::MAX)];
    let mut f = flow(2, &g, u32::MAX).unwrap();
    assert_eq!(f.cost, i128::from(u32::MAX).pow(2));
    assert!(valid_flow(2, &g, u32::MAX, &f));
    f.potential[1] = 0;
    assert!(!valid_flow(2, &g, u32::MAX, &f));
}
