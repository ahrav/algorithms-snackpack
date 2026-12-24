//! Sequence treap. Index zero is the empty sequence. A vertex has one marker.
//! Each tree edge contributes two directed occurrences, addressed by edge ID.
const TREE: u8 = 1;
const SPARE: u8 = 2;

#[derive(Clone, Copy, Default)]
struct Node {
    child: [usize; 2],
    up: usize,
    priority: u64,
    len: usize,
    vertices: usize,
    own: u8,
    any: u8,
}

pub(super) struct Tour {
    n: usize,
    a: Vec<Node>,
    pub(super) spare: Vec<Vec<usize>>,
    pub(super) pulls: usize,
}

impl Tour {
    pub(super) fn new(n: usize, slots: usize) -> Self {
        let mut a = vec![Node::default(); 1 + n + 2 * slots];
        let mut x = 0x4a20_19ce_947a_6d21_u64;
        for (i, node) in a.iter_mut().enumerate().skip(1) {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            node.priority = x;
            node.len = 1;
            node.vertices = usize::from(i <= n);
        }
        Self {
            n,
            a,
            spare: vec![vec![]; n],
            pulls: 0,
        }
    }

    fn pull(&mut self, i: usize) {
        self.pulls += 1;
        let [l, r] = self.a[i].child;
        self.a[i].len = 1 + self.a[l].len + self.a[r].len;
        self.a[i].vertices = usize::from(i <= self.n) + self.a[l].vertices + self.a[r].vertices;
        self.a[i].any = self.a[i].own | self.a[l].any | self.a[r].any;
    }

    fn attach(&mut self, i: usize, dir: usize, j: usize) {
        self.a[i].child[dir] = j;
        if j != 0 {
            self.a[j].up = i;
        }
        self.a[i].up = 0;
        self.pull(i);
    }

    fn merge(&mut self, x: usize, y: usize) -> usize {
        if x == 0 || y == 0 {
            let node = x | y;
            self.a[node].up = 0;
            return node;
        }
        if self.a[x].priority > self.a[y].priority {
            let r = self.merge(self.a[x].child[1], y);
            self.attach(x, 1, r);
            x
        } else {
            let l = self.merge(x, self.a[y].child[0]);
            self.attach(y, 0, l);
            y
        }
    }

    fn split(&mut self, i: usize, k: usize) -> (usize, usize) {
        if i == 0 {
            return (0, 0);
        }
        let [left_child, right_child] = self.a[i].child;
        let left = self.a[left_child].len;
        if k <= left {
            let (before, after) = self.split(left_child, k);
            self.attach(i, 0, after);
            (before, i)
        } else {
            let (before, after) = self.split(right_child, k - left - 1);
            self.attach(i, 1, before);
            (i, after)
        }
    }

    fn position(&self, mut i: usize) -> (usize, usize) {
        let mut pos = self.a[self.a[i].child[0]].len;
        while self.a[i].up != 0 {
            let p = self.a[i].up;
            if self.a[p].child[1] == i {
                pos += 1 + self.a[self.a[p].child[0]].len;
            }
            i = p;
        }
        (i, pos)
    }

    fn rotate(&mut self, node: usize) -> usize {
        let (i, pos) = self.position(node);
        let (x, y) = self.split(i, pos);
        self.merge(y, x)
    }

    fn mark(&mut self, mut i: usize, v: u8) {
        self.a[i].own = v;
        while i != 0 {
            self.pull(i);
            i = self.a[i].up;
        }
    }

    pub(super) fn incident_changed(&mut self, v: usize) {
        self.mark(v + 1, if self.spare[v].is_empty() { 0 } else { SPARE });
    }

    pub(super) fn root(&self, v: usize) -> usize {
        let mut i = v + 1;
        while self.a[i].up != 0 {
            i = self.a[i].up;
        }
        i
    }

    pub(super) fn size(&self, v: usize) -> usize {
        self.a[self.root(v)].vertices
    }

    fn arc(&self, id: usize) -> usize {
        self.n + 1 + 2 * id
    }

    pub(super) fn link(&mut self, id: usize, [u, v]: [usize; 2], exact: bool) {
        let from = self.rotate(u + 1);
        let to = self.rotate(v + 1);
        let forward = self.arc(id);
        self.mark(forward, if exact { TREE } else { 0 });
        let first = self.merge(from, forward);
        let second = self.merge(to, forward + 1);
        self.merge(first, second);
    }

    pub(super) fn cut(&mut self, id: usize) {
        let i = self.arc(id);
        let root = self.rotate(i);
        let (_, rest) = self.split(root, 1);
        let (_, at) = self.position(i + 1);
        let (_, tail) = self.split(rest, at);
        self.split(tail, 1);
        self.mark(i, 0);
    }

    fn first(&self, v: usize, bit: u8) -> Option<usize> {
        let mut i = self.root(v);
        if self.a[i].any & bit == 0 {
            return None;
        }
        loop {
            let [l, r] = self.a[i].child;
            if self.a[l].any & bit != 0 {
                i = l;
            } else if self.a[i].own & bit != 0 {
                return Some(i);
            } else {
                i = r;
            }
        }
    }

    pub(super) fn promote_tree(&mut self, v: usize) -> Option<usize> {
        let i = self.first(v, TREE)?;
        self.mark(i, 0);
        Some((i - self.n - 1) / 2)
    }

    pub(super) fn next_spare(&self, v: usize) -> Option<usize> {
        let i = self.first(v, SPARE)?;
        self.spare[i - 1].last().copied()
    }

    pub(super) fn visit(&self, i: usize, check: &mut impl FnMut(usize) -> bool) -> Option<usize> {
        if self.a[i].any & SPARE == 0 {
            return None;
        }
        let [l, r] = self.a[i].child;
        if let Some(id) = self.visit(l, check) {
            return Some(id);
        }
        if self.a[i].own == SPARE {
            for &id in self.spare[i - 1].iter().rev() {
                if check(id) {
                    return Some(id);
                }
            }
        }
        self.visit(r, check)
    }

    pub(super) fn bytes(&self) -> usize {
        self.a.capacity() * size_of::<Node>()
            + self.spare.capacity() * size_of::<Vec<usize>>()
            + self
                .spare
                .iter()
                .map(|v| v.capacity() * size_of::<usize>())
                .sum::<usize>()
    }
}
