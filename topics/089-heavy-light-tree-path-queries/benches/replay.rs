//! Fresh process driver for a single frozen replay.
use std::{env, hint::black_box, time::Instant};
use topic_089::{Map, Method, Oracle, Paths};
#[derive(Clone, Copy)]
enum Op {
    Set(usize, Map),
    Query(usize, usize),
}
struct Trace {
    parent: Vec<usize>,
    values: Vec<Map>,
    ops: Vec<Op>,
}
impl Trace {
    fn new(shape: &str) -> Self {
        let n: usize = match shape {
            "tiny" => 7,
            "short" => 64,
            "medium" => 512,
            "chain" | "star" | "balanced" | "local" | "writes" | "mixed" | "comb" => 8192,
            _ => panic!("unknown shape"),
        };
        let parent = (0..n)
            .map(|i| {
                let prev = i.saturating_sub(1);
                match shape {
                    "star" => 0,
                    "balanced" | "tiny" => prev / 2,
                    "comb" if i >= n / 2 => i - n / 2,
                    _ => prev,
                }
            })
            .collect();
        let values = (1..=u32::try_from(n).unwrap())
            .map(|i| Map(i * 2 + 1, i * i))
            .collect();
        let mut seed = 89_u32;
        let mut next = || {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            seed
        };
        let mut ops = Vec::with_capacity(2048);
        for i in 0..2048 {
            let u = next() as usize % n;
            let mut v = next() as usize % n;
            if shape == "local" {
                v = (u / 8) * 8 + v % 8;
            }
            if match shape {
                "writes" => i % 64 != 63,
                "mixed" => i % 2 == 0,
                _ => i % 16 == 0,
            } {
                ops.push(Op::Set(u, Map(next() | 1, next())));
            } else {
                ops.push(Op::Query(u, v));
            }
        }
        Self {
            parent,
            values,
            ops,
        }
    }
    fn build(&self, m: Method) -> Paths {
        Paths::new(&self.parent, &self.values, m).unwrap()
    }
    fn replay(&self, p: &mut Paths) -> Vec<Map> {
        let mut out = Vec::with_capacity(self.ops.len());
        for &op in &self.ops {
            match op {
                Op::Set(i, m) => p.set(i, m),
                Op::Query(u, v) => out.push(p.query(u, v)),
            }
        }
        out
    }
    fn check(&self, shape: &str) {
        let mut oracle = Oracle::new(&self.parent, &self.values);
        let mut expected = vec![];
        let mut visits = 0;
        for &op in &self.ops {
            match op {
                Op::Set(i, m) => oracle.set(i, m),
                Op::Query(u, v) => {
                    let (value, k) = oracle.query(u, v);
                    expected.push(value);
                    visits += k;
                }
            }
        }
        for m in [Method::Walk, Method::Blocks, Method::Tree] {
            let mut p = self.build(m);
            for _ in 0..2 {
                assert_eq!(self.replay(&mut p), expected);
                self.reset(&mut p);
            }
            println!(
                "{shape} {m:?} n={} queries={} updates={} vertices={visits} retained={}",
                self.parent.len(),
                expected.len(),
                self.ops.len() - expected.len(),
                p.bytes()
            );
        }
    }
    // Restore written slots without rebuilding the layout.
    fn reset(&self, p: &mut Paths) {
        for &op in &self.ops {
            if let Op::Set(i, _) = op {
                p.set(i, self.values[i]);
            }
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
    let m = match args[2].as_str() {
        "W" | "A" => Method::Walk,
        "B" => Method::Blocks,
        "T" => Method::Tree,
        _ => panic!("bad arm"),
    };
    let elapsed = match args[1].as_str() {
        "build" => {
            let start = Instant::now();
            drop(black_box(case.build(m)));
            start.elapsed()
        }
        "first" => {
            let start = Instant::now();
            let mut p = case.build(m);
            drop(black_box(case.replay(&mut p)));
            drop(p);
            start.elapsed()
        }
        "warm" => {
            let mut p = case.build(m);
            drop(black_box(case.replay(&mut p)));
            case.reset(&mut p);
            let start = Instant::now();
            drop(black_box(case.replay(&mut p)));
            start.elapsed()
        }
        _ => panic!("bad mode"),
    };
    println!("1 {}", elapsed.as_nanos());
}
