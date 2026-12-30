//! Two disjoint repairs and one slot shared by two jobs.
use topic_093::{FREE, Method, profile, verify};
fn main() {
    let g = [vec![0, 1], vec![0], vec![2, 3], vec![2], vec![4], vec![4]];
    for method in [Method::Single, Method::Layered] {
        let (s, w) = profile(&g, 5, method).unwrap();
        assert!(verify(&g, 5, &s));
        assert_eq!(s.slots, [1, 0, 3, 2, 4, FREE]);
        println!("{method:?}  AY BX CW DZ EV  cover A B C D V  {w:?}");
    }
}
