//! Time four workers repeatedly passing integer slot IDs through a fixed pool.

use std::array;
use std::sync::{Barrier, Mutex};
use std::time::Instant;

const WORKERS: usize = 4;
const BATCH: usize = 16;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Policy {
    Central,
    Direct,
    Batch,
}

#[derive(Clone, Copy)]
struct Shape {
    per_page: usize,
    rounds: usize,
    route: &'static str,
}

impl Shape {
    fn receivers(self, owner: usize) -> [usize; WORKERS] {
        match self.route {
            "local" => array::from_fn(|worker| if worker == owner { self.per_page } else { 0 }),
            "mixed" => array::from_fn(|worker| match (worker + WORKERS - owner) % WORKERS {
                0 => 7 * self.per_page / 8,
                1 => self.per_page / 8,
                _ => 0,
            }),
            "striped" => array::from_fn(|worker| {
                if worker == owner {
                    0
                } else {
                    self.per_page / 3
                }
            }),
            "hot" if owner == 0 => [0, self.per_page / 3, self.per_page / 3, self.per_page / 3],
            "hot" => array::from_fn(|worker| if worker == owner { self.per_page } else { 0 }),
            _ => unreachable!(),
        }
    }
}

struct Pool {
    central: Mutex<[Vec<usize>; WORKERS]>,
    inbox: [Mutex<Vec<usize>>; WORKERS],
    exchange: [[Mutex<Vec<usize>>; WORKERS]; WORKERS],
    phase: Barrier,
    policy: Policy,
    shape: Shape,
}

impl Pool {
    fn worker(&self, worker: usize, verify: bool) -> usize {
        let begin = worker * self.shape.per_page;
        let end = begin + self.shape.per_page;
        let mut local: Vec<_> = (begin..end).collect();
        let mut publications = 0;
        self.phase.wait();
        self.phase.wait();
        for _ in 0..self.shape.rounds {
            for (recipient, count) in self.shape.receivers(worker).into_iter().enumerate() {
                if count == 0 {
                    continue;
                }
                let mut output = self.exchange[worker][recipient].lock().unwrap();
                for _ in 0..count {
                    let slot = if self.policy == Policy::Central {
                        self.central.lock().unwrap()[worker].pop()
                    } else {
                        local.pop()
                    };
                    output.push(slot.unwrap());
                }
            }
            self.phase.wait();
            for (owner, inbox) in self.inbox.iter().enumerate() {
                let mut input = self.exchange[owner][worker].lock().unwrap();
                if input.is_empty() {
                    continue;
                }
                if self.policy == Policy::Central {
                    publications += input.len();
                    for slot in input.drain(..) {
                        self.central.lock().unwrap()[owner].push(slot);
                    }
                } else if owner == worker {
                    local.append(&mut input);
                } else {
                    let chunk_size = if self.policy == Policy::Batch {
                        BATCH
                    } else {
                        1
                    };
                    for chunk in input.chunks(chunk_size) {
                        inbox.lock().unwrap().extend_from_slice(chunk);
                        publications += 1;
                    }
                    input.clear();
                }
            }
            self.phase.wait();
            if self.policy != Policy::Central {
                local.append(&mut self.inbox[worker].lock().unwrap());
            }
            if verify {
                let verify_slots = |slots: &[usize]| {
                    let mut sorted = slots.to_vec();
                    sorted.sort_unstable();
                    assert!(sorted.into_iter().eq(begin..end));
                };
                if self.policy == Policy::Central {
                    verify_slots(&self.central.lock().unwrap()[worker]);
                } else {
                    verify_slots(&local);
                }
            }
            self.phase.wait();
        }
        self.phase.wait();
        publications
    }
}

fn shape(name: &str) -> Shape {
    let (per_page, rounds, route) = match name {
        "cold" => (24, 1, "local"),
        "local" => (384, 48, "local"),
        "mixed" => (384, 48, "mixed"),
        "striped" => (384, 48, "striped"),
        "hot" => (384, 48, "hot"),
        _ => panic!("expected cold, local, mixed, striped, or hot"),
    };
    Shape {
        per_page,
        rounds,
        route,
    }
}

fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    // Cargo may invoke a harness-free bench with zero args or only --bench.
    if args.iter().all(|arg| arg == "--bench") {
        return;
    }
    let shape = shape(&args[0]);
    let policy = match args[1].as_str() {
        "central" => Policy::Central,
        "direct" => Policy::Direct,
        "batch" => Policy::Batch,
        _ => panic!("expected central, direct, or batch"),
    };
    let verify = args.iter().any(|arg| arg == "--verify");
    let setup = Instant::now();
    let pool = Pool {
        central: Mutex::new(array::from_fn(|owner| {
            (owner * shape.per_page..(owner + 1) * shape.per_page).collect()
        })),
        inbox: array::from_fn(|_| Mutex::new(Vec::with_capacity(shape.per_page))),
        exchange: array::from_fn(|owner| {
            let counts = shape.receivers(owner);
            array::from_fn(|worker| Mutex::new(Vec::with_capacity(counts[worker])))
        }),
        phase: Barrier::new(WORKERS + 1),
        policy,
        shape,
    };
    let (elapsed, setup_ns, publications) = std::thread::scope(|scope| {
        let workers: [_; WORKERS] = array::from_fn(|worker| {
            let pool = &pool;
            scope.spawn(move || pool.worker(worker, verify))
        });
        pool.phase.wait();
        let start = Instant::now();
        let setup_ns = setup.elapsed().as_nanos();
        pool.phase.wait();
        for _ in 0..shape.rounds {
            pool.phase.wait();
            pool.phase.wait();
            pool.phase.wait();
        }
        pool.phase.wait();
        let elapsed = start.elapsed().as_nanos();
        let publications = workers
            .into_iter()
            .map(|handle| handle.join().unwrap())
            .sum::<usize>();
        (elapsed, setup_ns, publications)
    });
    println!("{elapsed} {setup_ns} {publications}");
}
