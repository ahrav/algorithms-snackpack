//! Regression witnesses for the request and replacement boundaries.

use tinylfu_and_frequency_based_admission::{Cache, Policy};

#[test]
fn miss_counts_even_when_admission_rejects_it() {
    let mut cache = Cache::new(Policy::Tiny, 2, 64, 32);
    assert!(!cache.access(0));
    assert!(cache.access(0));
    assert!(!cache.access(1));
    assert!(cache.access(1));
    // Key 2 loses at counts one and two, then wins at three.
    for _ in 0..3 {
        assert!(!cache.access(2));
    }
    assert!(cache.access(2));
    assert!(!cache.access(0));
}

#[test]
fn aging_is_after_observe_and_before_comparison() {
    let mut cache = Cache::new(Policy::Tiny, 1, 64, 5);
    assert_eq!(
        [0, 0, 1, 1, 1].map(|key| cache.access(key)),
        [false, true, false, false, false]
    );
    assert_eq!(cache.estimate(0), Some(1));
    assert_eq!(cache.estimate(1), Some(1));
    // Comparing before halving would have replaced 0 with 1 at count 3 vs 2.
    assert!(cache.access(0));
    assert_eq!(cache.estimate(0), Some(2));
}

#[test]
fn saturation_and_collision_are_bounded() {
    let mut cache = Cache::new(Policy::Unaged, 1, 1, 4);
    for _ in 0..40 {
        cache.access(0);
    }
    assert_eq!(cache.estimate(0), Some(15));
    assert_eq!(cache.estimate(1), Some(15));
    assert!(!cache.access(1));
    assert!(cache.access(0));
}

#[test]
fn window_can_hit_before_main_admission() {
    let trace = [0, 0, 1, 1, 2, 0, 3, 3];
    let mut cache = Cache::new(Policy::Window, 2, 64, 32);
    assert_eq!(
        trace.map(|key| cache.access(key)),
        [false, true, false, true, false, true, false, true]
    );
    assert_eq!(cache.estimate(3), Some(2));
}

#[test]
fn protected_overflow_demotes_oldest() {
    let mut cache = Cache::new(Policy::Window, 4, 256, 256);
    // Three main entries. Hits promote 10 and 11, then 12 demotes 10.
    assert_eq!(
        [10, 11, 12, 13, 10, 11, 12].map(|key| cache.access(key)),
        [false, false, false, false, true, true, true]
    );
    // 10 remains resident after demotion. Its hit demotes 11.
    assert!(cache.access(10));
    // 13 loses to 11. Repeated 14 hits in the window, then 14 displaces 11.
    assert_eq!(
        [14, 14, 14, 15, 11, 10, 12].map(|key| cache.access(key)),
        [false, true, true, false, false, true, true]
    );
}
