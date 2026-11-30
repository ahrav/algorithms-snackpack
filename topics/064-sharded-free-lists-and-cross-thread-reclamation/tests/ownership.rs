//! Compare the page with a one-slot specification and test concurrent replay.

use sharded_free_lists::Page;

#[test]
fn exhaustive_single_slot_event_traces() {
    // Commands: allocate A/C, release oldest A/B, release newest B,
    // collect A/C, transfer A to C. The oracle tracks only visibility and uses
    // allocation sequence numbers as object identities.
    for encoded in 0_u32..8_u32.pow(5) {
        let (page, a) = Page::new(0, 1);
        let mut c = None;
        let mut handles = Vec::new();
        let mut visible = true;
        let mut pending = false;
        let mut live = None;
        let mut steps = encoded;
        for _ in 0..5 {
            match steps & 7 {
                op @ (0 | 1) => {
                    let token = if op == 0 { Some(a) } else { c };
                    let actual = token.and_then(|owner| page.allocate(owner));
                    let expected = visible && (op == 1) == c.is_some();
                    assert_eq!(actual.is_some(), expected, "trace {encoded}");
                    if let Some(handle) = actual {
                        live = Some(handles.len());
                        handles.push(handle);
                        visible = false;
                    }
                }
                op @ (2..=4) => {
                    let id = if op == 4 {
                        handles.len().checked_sub(1)
                    } else {
                        Some(0)
                    };
                    let worker = usize::from(op != 2);
                    let actual = id
                        .and_then(|id| handles.get(id))
                        .is_some_and(|handle| page.release(worker, *handle));
                    let expected = live.is_some() && live == id;
                    assert_eq!(actual, expected, "trace {encoded}");
                    if expected {
                        live = None;
                        visible = op == 2 && c.is_none();
                        pending = !visible;
                    }
                }
                op @ (5 | 6) => {
                    let owner = if op == 5 { Some(a) } else { c };
                    let actual = owner.and_then(|owner| page.collect(owner));
                    let owns = (op == 6) == c.is_some();
                    assert_eq!(
                        actual,
                        owns.then_some(usize::from(pending)),
                        "trace {encoded}"
                    );
                    if owns && pending {
                        pending = false;
                        visible = true;
                    }
                }
                _ => {
                    let actual = page.transfer(a, 2);
                    assert_eq!(actual.is_some(), c.is_none(), "trace {encoded}");
                    c = c.or(actual);
                }
            }
            steps >>= 3;
        }
    }
}

#[test]
fn concurrent_remote_returns_and_handoff_conserve_every_slot() {
    for _ in 0..64 {
        let (page, a) = Page::new(0, 32);
        let handles: Vec<_> = (0..32).map(|_| page.allocate(a).unwrap()).collect();
        let c = std::thread::scope(|scope| {
            for chunk in handles.chunks(8) {
                let page = &page;
                scope.spawn(move || {
                    for &handle in chunk {
                        assert!(page.release(1, handle));
                        assert!(!page.release(1, handle));
                    }
                });
            }
            page.transfer(a, 2).unwrap()
        });
        assert!(page.allocate(a).is_none());
        assert_eq!(page.collect(a), None);
        assert_eq!(page.collect(c), Some(32));
        let mut slots: Vec<_> = (0..32).map(|_| page.allocate(c).unwrap().slot()).collect();
        slots.sort_unstable();
        assert_eq!(slots, (0..32).collect::<Vec<_>>());
        assert!(page.allocate(c).is_none());
    }
}

#[test]
fn returning_to_the_same_worker_still_fences_the_old_epoch() {
    let (page, a) = Page::new(0, 1);
    let c = page.transfer(a, 2).unwrap();
    let a_again = page.transfer(c, 0).unwrap();
    assert_eq!(page.collect(a), None);
    let current = page.allocate(a_again).unwrap();
    assert!(page.release(0, current));
}

#[test]
fn matching_worker_epoch_slot_and_generation_still_require_the_same_page() {
    let (first, a) = Page::new(0, 1);
    let (second, b) = Page::new(0, 1);
    assert!(first.allocate(b).is_none());
    let foreign = first.allocate(a).unwrap();
    let local = second.allocate(b).unwrap();
    assert!(!second.release(0, foreign));
    assert!(second.release(0, local));
}
