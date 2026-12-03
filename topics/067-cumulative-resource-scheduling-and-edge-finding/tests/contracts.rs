//! Check each surviving-start claim against independent search.
use cumulative_scheduling::{Method, Presence, Task, propagate};
use std::collections::BTreeSet;

fn search(
    tasks: &[Task],
    cap: u32,
    assignment: &mut Vec<Option<u32>>,
    supported: &mut [BTreeSet<i64>],
) -> bool {
    let Some(task) = tasks.get(assignment.len()) else {
        let finish = tasks
            .iter()
            .zip(&*assignment)
            .filter_map(|(task, start)| start.map(|s| s + task.duration))
            .max()
            .unwrap_or(0);
        for tick in 0..finish {
            let load: u32 = tasks
                .iter()
                .zip(&*assignment)
                .filter(|(t, start)| start.is_some_and(|s| s <= tick && tick - s < t.duration))
                .map(|(t, _)| t.demand)
                .sum();
            if load > cap {
                return false;
            }
        }
        for (set, start) in supported.iter_mut().zip(&*assignment) {
            if let Some(s) = start {
                set.insert(i64::from(*s));
            }
        }
        return true;
    };
    let mut found = false;
    if task.presence != Presence::Required {
        assignment.push(None);
        found |= search(tasks, cap, assignment, supported);
        assignment.pop();
    }
    if task.presence != Presence::Absent {
        for start in task.first..=task.last {
            assignment.push(Some(start));
            found |= search(tasks, cap, assignment, supported);
            assignment.pop();
        }
    }
    found
}

fn oracle(tasks: &[Task], cap: u32) -> Option<Vec<BTreeSet<i64>>> {
    let mut supported = vec![BTreeSet::new(); tasks.len()];
    search(tasks, cap, &mut Vec::new(), &mut supported).then_some(supported)
}

fn verify(tasks: &[Task], cap: u32) {
    let exact = oracle(tasks, cap);
    let dense = propagate(tasks, cap, Method::Dense);
    assert_eq!(dense, propagate(tasks, cap, Method::Sweep));
    let windows = propagate(tasks, cap, Method::Windows);
    if let Some(stronger) = &windows {
        let weaker = dense.as_ref().expect("windows include timetable");
        for (strong, weak) in stronger.iter().zip(weaker) {
            assert!(
                strong
                    .iter()
                    .all(|(lo, hi)| weak.iter().any(|(a, b)| a <= lo && hi <= b))
            );
        }
    }
    if let Some(exact) = exact {
        for candidate in [dense, windows] {
            let candidate = candidate.expect("feasible schedule was rejected");
            for (kept, support) in candidate.iter().zip(&exact) {
                assert!(
                    support
                        .iter()
                        .all(|s| kept.iter().any(|(lo, hi)| lo <= s && s <= hi))
                );
            }
        }
    }
}

#[test]
fn energy_forces_x_to_right_edge() {
    let mut tasks = [
        Task::required(0, 0, 6, 1),
        Task::required(1, 3, 2, 2),
        Task::required(1, 3, 2, 2),
        Task::required(1, 5, 1, 2),
    ];
    assert_eq!(propagate(&tasks, 3, Method::Sweep).unwrap()[3], [(1, 5)]);
    assert_eq!(propagate(&tasks, 3, Method::Windows).unwrap()[3], [(5, 5)]);
    assert_eq!(oracle(&tasks, 3).unwrap()[3], BTreeSet::from([5]));
    assert_eq!(propagate(&tasks, 2, Method::Windows), None);
    tasks[3].last = 4;
    tasks[3].presence = Presence::Optional;
    assert!(propagate(&tasks, 3, Method::Windows).unwrap()[3].is_empty());
    verify(&tasks, 3);
}

#[test]
fn profile_keeps_touching_boundaries_and_excludes_optional_load() {
    let tasks = [
        Task::required(2, 2, 2, 2),
        Task::required(4, 4, 1, 2),
        Task {
            presence: Presence::Optional,
            ..Task::required(1, 5, 1, 2)
        },
        Task {
            presence: Presence::Absent,
            ..Task::required(3, 3, 1, 100)
        },
        Task {
            presence: Presence::Optional,
            ..Task::required(2, 2, 1, 100)
        },
    ];
    for method in [Method::Dense, Method::Sweep, Method::Windows] {
        assert_eq!(
            propagate(&tasks, 3, method).unwrap(),
            [
                vec![(2, 2)],
                vec![(4, 4)],
                vec![(1, 1), (5, 5)],
                vec![],
                vec![]
            ]
        );
    }
    verify(&tasks, 3);
}

#[test]
fn necessary_checks_can_leave_infeasible_packing() {
    let tasks = [Task::required(0, 3, 2, 2); 3];
    assert!(propagate(&tasks, 3, Method::Windows).is_some());
    assert!(oracle(&tasks, 3).is_none());
}

#[test]
fn bounded_oracle_comparison() {
    let mut state = 29_u32;
    let mut draw = |modulus| {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        state % modulus
    };
    for _ in 0..4096 {
        let tasks: Vec<_> = (0..draw(6))
            .map(|_| {
                let first = draw(6);
                let presence = match draw(5) {
                    0 => Presence::Absent,
                    1 => Presence::Optional,
                    _ => Presence::Required,
                };
                Task {
                    presence,
                    ..Task::required(first, first + draw(4), 1 + draw(4), 1 + draw(4))
                }
            })
            .collect();
        verify(&tasks, draw(9));
    }
}
