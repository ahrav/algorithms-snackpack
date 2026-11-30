//! Follow slot 7 across a remote return, page handoff and reuse.

use sharded_free_lists::Page;

fn main() {
    let (page, a) = Page::new(0, 8);
    let old = page.allocate(a).unwrap();
    assert_eq!(old.slot(), 7);
    std::thread::scope(|scope| {
        assert!(scope.spawn(|| page.release(1, old)).join().unwrap());
    });
    let c = page.transfer(a, 2).unwrap();
    assert_eq!(page.collect(a), None);
    assert_eq!(page.collect(c), Some(1));
    assert_eq!(page.collect(c), Some(0));
    let new = page.allocate(c).unwrap();
    assert_eq!(new.slot(), old.slot());
    assert!(!page.release(1, old));
    assert!(page.release(2, new));
    println!("C collected slot 7 once; A's owner epoch and slot 7's old lifetime were rejected");
}
