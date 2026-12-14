//! Check exact byte positions, resource pressure, and output policy.
use regular_expression_automata::{Engine, Pattern, Plan, capture, reference};
const PLANS: [Plan; 4] = [Plan::Direct, Plan::Preclosed, Plan::Eight, Plan::Large];
#[test]
fn every_short_record() {
    for p in [
        Pattern::Choice,
        Pattern::Nullable,
        Pattern::Late,
        Pattern::Fourth,
        Pattern::Tenth,
    ] {
        for plan in PLANS {
            let mut e = Engine::new(p, plan);
            for n in 0..=12 {
                for bits in 0..(1 << n) {
                    let text: Vec<u8> = (0..n)
                        .map(|i| if bits & (1 << i) == 0 { b'a' } else { b'b' })
                        .collect();
                    assert_eq!(
                        e.ends(&text),
                        reference(p, &text),
                        "{plan:?} {p:?} {text:?}"
                    );
                }
            }
        }
    }
}
#[test]
fn initial_and_final_closure() {
    for plan in PLANS {
        let mut e = Engine::new(Pattern::Nullable, plan);
        assert_eq!(e.ends(b""), [0]);
        assert_eq!(e.ends(b"aab"), [0, 1, 2]);
        assert_eq!(Engine::new(Pattern::Late, plan).ends(b"aaaab"), [5]);
        assert!(
            Engine::new(Pattern::Late, plan)
                .ends(&[b'a'; 1024])
                .is_empty()
        );
    }
}
#[test]
fn exact_priority() {
    assert_eq!(capture(b"aa", false), Some(0..1));
    assert_eq!(capture(b"aa", true), Some(0..2));
    assert_eq!(capture(b"a", true), Some(0..1));
    assert_eq!(capture(b"ab", false), None);
    assert_eq!(capture(b"", false), None);
    for plan in PLANS {
        assert_eq!(Engine::new(Pattern::Choice, plan).ends(b"ab"), [1]);
    }
}
#[test]
fn repeated_cache_and_record_reset() {
    let mut e = Engine::new(Pattern::Choice, Plan::Large);
    let (first, w) = e.profile(b"aa");
    assert_eq!((first, w.misses, w.tests), (vec![1, 2], 2, 4));
    let (second, w) = e.profile(b"aa");
    assert_eq!((second, w.hits, w.tests), (vec![1, 2], 2, 0));
    assert!(e.ends(b"").is_empty());
    assert!(e.ends(b"b").is_empty());
}
#[test]
fn collisions_and_arbitrary_bytes() {
    let mut e = Engine::new(Pattern::Fourth, Plan::Eight);
    let before = e.bytes();
    for _ in 0..2 {
        for byte in 0..=255 {
            let text = [byte, 0, 255, 7];
            assert_eq!(e.ends(&text), if byte == b'a' { vec![4] } else { vec![] });
        }
    }
    assert_eq!(e.bytes(), before);
}
