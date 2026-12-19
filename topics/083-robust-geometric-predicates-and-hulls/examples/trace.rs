//! Show how a false zero removes a genuine corner.
use topic_083::{area, filtered, hull, screen, walk, wide};
fn main() {
    let n = 1_i32 << 30;
    let t = [(0, 0), (n, n - 1), (n + 1, n)];
    assert_eq!(screen(t), None);
    assert!(wide(t).is_gt());
    for turn in [wide, filtered, area] {
        assert_eq!(hull(&t, turn), t);
    }
    assert_eq!(walk(&t), t);
    let wrong = hull(&t, |v| screen(v).unwrap_or(std::cmp::Ordering::Equal));
    assert_eq!(wrong, [t[0], t[2]]);
    println!("rounded tie, exact left. shortcut={wrong:?} hull={t:?}");
}
