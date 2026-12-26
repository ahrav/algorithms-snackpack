//! Check complete reply vectors before starting any timing process.
use std::{env, hint::black_box, time::Instant};
use topic_090::{
    Forest, Map, Method,
    Op::{self, Cut, Link, Path},
    Oracle, Reply,
};

struct Trace {
    labels: Vec<Map>,
    init: Vec<Op>,
    ops: Vec<Op>,
}
impl Trace {
    fn new(shape: &str) -> Self {
        let n: usize = match shape {
            "tiny" => 8,
            "short" => 64,
            "medium" => 512,
            "chain" | "star" | "balanced" | "hot" | "local" | "churn" | "split" => 4096,
            _ => panic!("unknown workload"),
        };
        let labels = (1..=u32::try_from(n).unwrap())
            .map(|i| Map(2 * i + 1, i * i))
            .collect();
        let parent = |i: usize| match shape {
            "star" => 0,
            "balanced" => (i - 1) / 2,
            _ => i - 1,
        };
        let init = (1..n).map(|i| Link(i, parent(i))).collect();
        let mut seed = 90_u32;
        let mut next = || {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            seed as usize % n
        };
        let mut ops = vec![];
        let group = if shape == "churn" { 8 } else { 64 };
        let child = if shape == "split" { n / 2 } else { n - 1 };
        let home = parent(child);
        let away = usize::from(home == 0);
        // Two moves per group restore the initial undirected edge set.
        for i in 0..1024 {
            let offset = i % group;
            let (from, to) = if offset < group / 2 {
                (home, away)
            } else {
                (away, home)
            };
            let phase = offset % (group / 2);
            if phase == 0 {
                ops.push(Cut(child, from));
            } else if phase == if shape == "split" { 16 } else { 1 } {
                ops.push(Link(child, to));
            } else {
                let u = next();
                let v = next();
                ops.push(match shape {
                    "local" => Path(u, (u / 8) * 8 + v % 8),
                    "hot" if i % 2 == 0 => Path(0, n - 2),
                    "hot" => Path(n - 2, 0),
                    "split" => Path(0, n - 1),
                    _ => Path(u, v),
                });
            }
        }
        Self { labels, init, ops }
    }
    fn build(&self, m: Method) -> Forest {
        let mut f = Forest::new(&self.labels, m);
        for &op in &self.init {
            assert_eq!(f.step(op), Reply::Edited(true));
        }
        f
    }
    fn replay(&self, f: &mut Forest) -> Vec<Reply> {
        self.ops.iter().map(|&op| f.step(op)).collect()
    }
    fn check(&self, shape: &str) {
        let mut oracle = Oracle::new(&self.labels);
        for &op in &self.init {
            assert_eq!(oracle.step(op), Reply::Edited(true));
        }
        let expected: Vec<_> = self.ops.iter().map(|&op| oracle.step(op)).collect();
        let edits = expected
            .iter()
            .filter(|&&r| r == Reply::Edited(true))
            .count();
        assert!(!expected.contains(&Reply::Edited(false)));
        let missing = expected
            .iter()
            .filter(|&&r| r == Reply::Value(None))
            .count();
        for method in [Method::Walk, Method::Parents, Method::LinkCut] {
            let mut f = self.build(method);
            let built = f.bytes();
            for _ in 0..2 {
                assert_eq!(self.replay(&mut f), expected);
            }
            println!(
                "{shape} {method:?} n={} edits={edits} paths={} disconnected={missing} built={built} retained={} output={}",
                self.labels.len(),
                expected.len() - edits,
                f.bytes(),
                expected.len() * size_of::<Reply>()
            );
        }
    }
}
fn main() {
    let args: Vec<_> = env::args().skip(1).filter(|a| a != "--bench").collect();
    if args.is_empty() {
        Trace::new("tiny").check("tiny");
        return;
    }
    let case = Trace::new(&args[0]);
    if args[1] == "check" {
        case.check(&args[0]);
        return;
    }
    let method = match args[2].as_str() {
        "W" | "A" => Method::Walk,
        "P" => Method::Parents,
        "L" => Method::LinkCut,
        _ => panic!("unknown method"),
    };
    let elapsed = match args[1].as_str() {
        "build" => {
            let start = Instant::now();
            drop(black_box(case.build(method)));
            start.elapsed()
        }
        "first" => {
            let start = Instant::now();
            let mut f = case.build(method);
            drop(black_box(case.replay(&mut f)));
            drop(f);
            start.elapsed()
        }
        "warm" => {
            let mut f = case.build(method);
            drop(black_box(case.replay(&mut f)));
            let start = Instant::now();
            drop(black_box(case.replay(&mut f)));
            black_box(&f);
            start.elapsed()
        }
        _ => panic!("unknown phase"),
    };
    println!("1 {}", elapsed.as_nanos());
}
