//! Independent full-sort agreement and adversarial observations.
use topic_086::{Index, Method, oracle};
const METHODS: [Method; 4] = [Method::Scan, Method::Box, Method::Ball, Method::Pivot];

#[test]
fn extremes_and_empty() {
    for method in METHODS {
        let a = Index::new(&[[i16::MIN; 64]], method);
        assert_eq!(a.search(&[i16::MAX; 64], usize::MAX).hits, [(4_194_240, 0)]);
        assert_eq!(a.search(&[0; 64], 0).scored, 0);
        assert!(
            Index::<2>::new(&[], method)
                .search(&[1, 2], 1)
                .hits
                .is_empty()
        );
    }
}
#[test]
fn equal_bound_in_second_child_can_win() {
    // The negative half is visited first. The smaller IDs are positive.
    let rows: Vec<_> = (0..32).map(|id| if id < 16 { [3] } else { [-3] }).collect();
    for method in METHODS {
        let answer = Index::new(&rows, method).search(&[0], 2);
        assert_eq!(answer.hits, [(3, 0), (3, 1)]);
        assert_eq!(answer.scored, 32);
    }
}
#[test]
fn skips_distant_rows() {
    let mut rows = vec![[0, 0]; 64];
    rows.extend([[900, 900]; 64]);
    for method in &METHODS[1..] {
        let answer = Index::new(&rows, *method).search(&[0, 0], 3);
        assert_eq!(answer.hits, [(0, 0), (0, 1), (0, 2)]);
        assert!(answer.skipped > 0 && answer.scored < 128);
    }
}
#[test]
fn agrees_on_duplicates_splits_and_full_outputs() {
    for len in [1, 2, 15, 16, 17, 18, 31, 32, 33, 65, 131] {
        for seed in 1_i32..=23 {
            let rows: Vec<_> = (0..len)
                .map(|i| {
                    std::array::from_fn(|j| {
                        let axis = i32::try_from(j).unwrap() + 1;
                        i16::try_from((i * (seed + axis) * axis + i * i) % (1 + seed) - seed / 2)
                            .unwrap()
                    })
                })
                .collect();
            for method in METHODS {
                let index = Index::new(&rows, method);
                for q in [[0; 4], [5, 1, 2, 3], [i16::MIN, 0, 0, i16::MAX], rows[0]] {
                    for k in [0, 1, 2, 7, 17, usize::MAX] {
                        assert_eq!(index.search(&q, k).hits, oracle(&rows, &q, k));
                    }
                }
            }
        }
    }
}
