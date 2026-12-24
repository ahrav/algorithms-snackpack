//! One process, one timed sample. The check command compares every answer.
use std::{hint::black_box, time::Instant};
use topic_088::{Graph, METHODS, Method};

#[derive(Clone, Copy)]
enum Op {
    Insert(usize, [usize; 2]),
    Delete(usize),
    Ask(usize, usize),
}
struct Trace {
    n: usize,
    initial: Vec<[usize; 2]>,
    ops: Vec<Op>,
}

fn trace(name: &str) -> Trace {
    let (n, left, degree, reads, period, rounds) = match name {
        "tiny" => (8, 4, 1, 1, 0, 16),
        "bridge128" => (128, 64, 0, 1, 0, 96),
        "bridge" => (1024, 512, 0, 1, 0, 96),
        "replace" => (1024, 512, 0, 1, 1, 96),
        "mixed" => (1024, 512, 0, 1, 2, 96),
        "smallside" => (1024, 8, 4, 1, 0, 96),
        "internal" => (1024, 512, 4, 1, 0, 96),
        "alternate" => (1024, 512, 4, 1, 1, 96),
        "readmany" => (1024, 512, 4, 16, 0, 96),
        "readfew" => (1024, 512, 4, 0, 0, 96),
        _ => panic!(),
    };
    let mut initial: Vec<_> = (1..n).map(|i| [i - 1, i]).collect();
    for (lo, hi) in [(0, left), (left, n)] {
        for gap in 2..degree + 2 {
            for i in lo..hi - gap {
                initial.push([i, i + gap]);
            }
        }
    }
    let extra = initial.len();
    let mut ops = vec![];
    for round in 0..rounds {
        let crossing = period > 0 && round % period == 0;
        if crossing {
            ops.push(Op::Insert(extra, [0, n - 1]));
        }
        ops.push(Op::Delete(left - 1));
        for j in 0..reads {
            ops.push(Op::Ask((round + 7 * j) % left, n - 1 - j % (n - left)));
        }
        ops.push(Op::Insert(left - 1, [left - 1, left]));
        if crossing {
            ops.push(Op::Delete(extra));
        }
        for j in 0..reads {
            ops.push(Op::Ask(n - 1 - j % (n - left), (round + 7 * j) % left));
        }
        if reads == 0 && round % 16 == 0 {
            ops.push(Op::Ask(0, n - 1));
        }
    }
    Trace { n, initial, ops }
}

fn setup(t: &Trace, m: Method) -> Graph {
    let mut g = Graph::new(t.n, t.initial.len() + 1, m);
    for (id, &edge) in t.initial.iter().enumerate() {
        g.insert(id, edge);
    }
    g
}

fn replay(t: &Trace, g: &mut Graph) -> Vec<bool> {
    let mut out = Vec::with_capacity(t.ops.len());
    for &op in &t.ops {
        match op {
            Op::Insert(id, e) => g.insert(id, e),
            Op::Delete(id) => g.remove(id),
            Op::Ask(u, v) => out.push(g.connected(u, v)),
        }
    }
    out
}

// Rebuild the partition from all live slots before each consecutive group of reads.
fn root(p: &[usize], mut v: usize) -> usize {
    while p[v] != v {
        v = p[v];
    }
    v
}

fn oracle(t: &Trace) -> Vec<bool> {
    let mut live: Vec<_> = t.initial.iter().copied().map(Some).collect();
    live.push(None);
    let mut dirty = true;
    let mut out = vec![];
    let mut parent = vec![];
    for &op in &t.ops {
        match op {
            Op::Insert(id, e) => {
                assert!(live[id].replace(e).is_none());
                dirty = true;
            }
            Op::Delete(id) => {
                live[id].take().unwrap();
                dirty = true;
            }
            Op::Ask(u, v) => {
                if dirty {
                    parent = (0..t.n).collect();
                    for &[src, dst] in live.iter().flatten() {
                        let first = root(&parent, src);
                        let second = root(&parent, dst);
                        parent[second] = first;
                    }
                    dirty = false;
                }
                out.push(root(&parent, u) == root(&parent, v));
            }
        }
    }
    out
}

fn check(t: &Trace, name: &str) {
    let answers = oracle(t);
    for m in METHODS {
        let mut g = setup(t, m);
        let built = (g.storage(), g.growths());
        assert_eq!(replay(t, &mut g), answers);
        let first = g.work();
        let growths = g.growths();
        assert_eq!(replay(t, &mut g), answers);
        let totals = g.work();
        let warm = [
            totals[0] - first[0],
            totals[1] - first[1],
            totals[2] - first[2],
        ];
        println!(
            "{name} {m:?} n={} initial={} ops={} queries={} yes={} built={built:?} final={:?} growths={growths}/{} warm={warm:?} first={first:?}",
            t.n,
            t.initial.len(),
            t.ops.len(),
            answers.len(),
            answers.iter().filter(|&&a| a).count(),
            g.storage(),
            g.growths()
        );
    }
}

fn main() {
    let args: Vec<_> = std::env::args().collect();
    if args.len() != 4 {
        check(&trace("tiny"), "tiny");
        return;
    }
    let t = trace(&args[1]);
    if args[2] == "check" {
        check(&t, &args[1]);
        return;
    }
    let m = match args[3].as_str() {
        "W" | "A" => Method::Walk,
        "S" => Method::Single,
        "L" => Method::Levels,
        _ => panic!(),
    };
    let start = match args[2].as_str() {
        "warm" => {
            let mut g = setup(&t, m);
            drop(black_box(replay(&t, &mut g)));
            let start = Instant::now();
            drop(black_box(replay(&t, &mut g)));
            let ns = start.elapsed().as_nanos();
            black_box(&g);
            println!("1 {ns}");
            return;
        }
        "build" => {
            let start = Instant::now();
            drop(black_box(setup(&t, m)));
            start
        }
        "first" => {
            let start = Instant::now();
            let mut g = setup(&t, m);
            drop(black_box(replay(&t, &mut g)));
            drop(black_box(g));
            start
        }
        _ => panic!(),
    };
    println!("1 {}", start.elapsed().as_nanos());
}
