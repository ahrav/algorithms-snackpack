//! Single-process sample. Invoke through measurements/run.py.
use std::{hint::black_box, time::Instant};
use topic_096::{Network, Road, oracle, verify};

struct Map {
    n: usize,
    rows: usize,
    roads: Vec<Road>,
    trips: Vec<(usize, usize)>,
}

fn generate(n: usize, kind: &str) -> Map {
    let rows = match n {
        16 => 4,
        144 => 12,
        576 => 24,
        _ => 1,
    };
    let width = n / rows;
    let mut roads = Vec::new();
    let mut link = |a: usize, b: usize| {
        for (x, y) in [(a, b), (b, a)] {
            let weight = if kind == "ties" {
                1
            } else {
                1 + u32::try_from((x * 13 + y * 31 + x * y) % 9).unwrap()
            };
            roads.push((x, y, weight));
        }
    };
    for i in 1..n {
        if kind == "hub" {
            link(0, i);
        } else {
            if i % width != 0 {
                link(i - 1, i);
            }
            if i >= width {
                link(i - width, i);
            }
        }
    }
    let trips = (0..32)
        .map(|j| {
            let a = (j * 37 + 3) % n;
            match kind {
                "near" => (a, a ^ 1),
                "hub" => (1 + j % (n - 1), 1 + (j + 13) % (n - 1)),
                _ => (a, n - 1 - a),
            }
        })
        .collect();
    Map {
        n,
        rows,
        roads,
        trips,
    }
}

// Remove the two sides before their separating row or column.
fn split(ids: &mut Vec<usize>, width: usize, x: usize, y: usize, w: usize, h: usize) {
    if w == 0 || h == 0 {
        return;
    }
    if w >= h {
        let mid = w / 2;
        split(ids, width, x, y, mid, h);
        split(ids, width, x + mid + 1, y, w - mid - 1, h);
        for row in y..y + h {
            ids.push(row * width + x + mid);
        }
    } else {
        let mid = h / 2;
        split(ids, width, x, y, w, mid);
        split(ids, width, x, y + mid + 1, w, h - mid - 1);
        for col in x..x + w {
            ids.push((y + mid) * width + col);
        }
    }
}

fn build(map: &Map, tag: &str) -> Network {
    let mut order = vec![];
    let n = map.n;
    match tag {
        "D" | "Copy" => return Network::new(n, &map.roads, None),
        "ID" => order.extend(0..n),
        "Sep" if n == 48 => order.extend((1..n).chain([0])),
        "Sep" => split(&mut order, n / map.rows, 0, 0, n / map.rows, map.rows),
        _ => panic!("unknown mode"),
    }
    Network::new(n, &map.roads, Some(&order))
}

fn check(map: &Map) -> u64 {
    let mut total = 0;
    let nets = ["D", "Copy", "ID", "Sep"].map(|t| build(map, t));
    for &(s, t) in &map.trips {
        let want = oracle(map.n, &map.roads, s)[t];
        total += want.unwrap();
        for net in &nets {
            verify(&map.roads, s, t, want, net.route(s, t).as_ref());
        }
    }
    total
}

fn batch(g: &Network, map: &Map) -> (u64, usize, usize) {
    let mut cost = 0;
    let mut scans = 0;
    let mut length = 0;
    for &(s, t) in &map.trips {
        let r = black_box(g.route(black_box(s), black_box(t)).unwrap());
        cost += r.cost;
        scans += r.scans;
        length += r.roads.len();
    }
    (cost, scans, length)
}

fn main() {
    let a: Vec<_> = std::env::args().collect();
    if a.len() != 5 {
        assert!(check(&generate(16, "far")) > 0);
        return;
    }
    let map = generate(a[1].parse().unwrap(), &a[2]);
    let tag = &a[3];
    if tag == "check" {
        println!("{}", check(&map));
        return;
    }
    let reps: usize = a[4].parse().unwrap();
    let (s, t) = map.trips[0];
    let start = Instant::now();
    let cold = build(black_box(&map), tag);
    let build_ns = start.elapsed().as_nanos();
    drop(black_box(cold.route(s, t).unwrap()));
    drop(cold);
    let first = start.elapsed().as_nanos();
    let g = build(&map, tag);
    let (cost, scans, length) = batch(&g, &map);
    let start = Instant::now();
    for _ in 0..reps {
        black_box(batch(&g, &map));
    }
    let warm = start.elapsed().as_nanos();
    println!(
        "{cost} {} {} {} {scans} {length} {build_ns} {first} {warm}",
        g.pairs,
        g.shortcuts,
        g.bytes()
    );
}
