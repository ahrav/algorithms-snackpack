//! Compare one-pass start domains on the running example.
use cumulative_scheduling::{Method, Task, propagate};

fn main() {
    let tasks = [
        Task::required(0, 0, 6, 1),
        Task::required(1, 3, 2, 2),
        Task::required(1, 3, 2, 2),
        Task::required(1, 5, 1, 2),
    ];
    for method in [Method::Dense, Method::Sweep, Method::Windows] {
        let domains = propagate(&tasks, 3, method).expect("feasible example");
        println!("{method:?}: X if present starts in {:?}", domains[3]);
    }
}
