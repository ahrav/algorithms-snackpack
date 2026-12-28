//! Separate capacity and conservation failures from the cut and terminal checks.
use topic_092::{Method, solve, verify};

#[test]
fn internal_flow_needs_both_capacity_and_balance() {
    // The two internal vertices cannot affect the source side or either terminal.
    let edges = [(0, 3, 1), (1, 2, 1), (2, 1, 1)];
    let mut s = solve(4, &edges, Method::Dinic).unwrap();
    assert_eq!(s.side, [true, false, false, false]);
    s.flow = vec![1, 1, 1];
    assert!(verify(4, &edges, &s));
    s.flow = vec![1, 1, 0];
    assert!(!verify(4, &edges, &s));
    s.flow = vec![1, 2, 2];
    assert!(!verify(4, &edges, &s));
}
