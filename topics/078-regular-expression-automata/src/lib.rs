//! Byte-oriented prefix matching for a finite set of Thompson programs.
//!
//! ```
//! use regular_expression_automata::{Engine, Plan, Pattern};
//! let mut engine = Engine::new(Pattern::Choice, Plan::Eight);
//! assert_eq!(engine.ends(b"aa"), [1, 2]);
//! assert_eq!(engine.ends(b"ab"), [1]); // no full match
//! ```

/// Programs start at the beginning of each independent record. Dot accepts any byte.
#[derive(Clone, Copy, Debug)]
pub enum Pattern {
    /// `(a|aa)a*`.
    Choice,
    /// `(a?)*`, with a zero-byte cycle.
    Nullable,
    /// `(a|aa)*b`.
    Late,
    /// `.*a.{3}`.
    Fourth,
    /// `.*a.{9}`.
    Tenth,
}

/// Independent language definitions for tests. Enumerate the valid prefix lengths.
/// Uses byte positions and runs directly, without compiled instructions.
#[must_use]
pub fn reference(pattern: Pattern, text: &[u8]) -> Vec<usize> {
    let run = text.iter().take_while(|&&x| x == b'a').count();
    match pattern {
        Pattern::Choice => (1..=run).collect(),
        Pattern::Nullable => (0..=run).collect(),
        Pattern::Late => (text.get(run) == Some(&b'b'))
            .then_some(run + 1)
            .into_iter()
            .collect(),
        Pattern::Fourth | Pattern::Tenth => {
            let distance = if matches!(pattern, Pattern::Fourth) {
                4
            } else {
                10
            };
            (distance..=text.len())
                .filter(|&end| text[end - distance] == b'a')
                .collect()
        }
    }
}

/// Exact second pass for the full-match group in `(a|aa)a*` or `(aa|a)a*`.
/// Try alternatives in priority order, including the rest of the record.
#[must_use]
pub fn capture(text: &[u8], long_first: bool) -> Option<std::ops::Range<usize>> {
    let choices = if long_first { [2, 1] } else { [1, 2] };
    choices
        .into_iter()
        .find(|&n| {
            text.get(..n).is_some_and(|s| s.iter().all(|&c| c == b'a'))
                && text[n..].iter().all(|&c| c == b'a')
        })
        .map(|end| 0..end)
}

#[derive(Clone, Copy)]
enum Op {
    End,
    Split(usize, usize),
    Byte(u8, usize),
    Any(usize),
}

fn compile(pattern: Pattern) -> Vec<Op> {
    use Op::{Any, Byte, End, Split};
    match pattern {
        Pattern::Choice => vec![
            End,
            Split(2, 0),
            Byte(b'a', 1),
            Byte(b'a', 1),
            Byte(b'a', 3),
            Byte(b'a', 1),
            Split(5, 4),
        ],
        Pattern::Nullable => vec![End, Byte(b'a', 3), Split(1, 3), Split(2, 0)],
        Pattern::Late => vec![
            End,
            Byte(b'b', 0),
            Byte(b'a', 6),
            Byte(b'a', 6),
            Byte(b'a', 3),
            Split(2, 4),
            Split(5, 1),
        ],
        Pattern::Fourth | Pattern::Tenth => {
            let distance = if matches!(pattern, Pattern::Fourth) {
                4
            } else {
                10
            };
            let mut code = Vec::with_capacity(distance + 3);
            code.push(End);
            for i in 1..distance {
                code.push(Any(i - 1));
            }
            code.extend([
                Byte(b'a', distance - 1),
                Any(distance + 2),
                Split(distance + 1, distance),
            ]);
            code
        }
    }
}

/// Storage and step policy. All plans return identical ordered end offsets.
#[derive(Clone, Copy, Debug)]
pub enum Plan {
    /// Expand epsilon paths at each boundary.
    Direct,
    /// Precompute the ready set of each individual instruction.
    Preclosed,
    /// Direct simulation on misses, eight replaceable transition entries.
    Eight,
    /// Direct simulation on misses, 512 replaceable transition entries.
    Large,
}

#[derive(Default, Clone, Copy)]
struct Entry {
    state: u64,
    next: u64,
    byte: u8,
}

/// Logical operations for an untimed scan.
#[derive(Default, Debug, Clone, Copy)]
pub struct Work {
    /// Byte or wildcard instructions inspected.
    pub tests: usize,
    /// Instructions expanded in dynamic closures.
    pub visits: usize,
    /// Transitions reused.
    pub hits: usize,
    /// Transitions recomputed and inserted.
    pub misses: usize,
}

fn take(set: &mut u64) -> usize {
    let pc = set.trailing_zeros() as usize;
    *set &= *set - 1;
    pc
}

fn closure<const COUNT: bool>(code: &[Op], mut todo: u64, work: &mut Work) -> u64 {
    let (mut seen, mut ready) = (0, 0);
    while todo != 0 {
        let pc = take(&mut todo);
        seen |= 1 << pc;
        if COUNT {
            work.visits += 1;
        }
        if let Op::Split(a, b) = code[pc] {
            todo |= ((1u64 << a) | (1u64 << b)) & !seen;
        } else {
            ready |= 1 << pc;
        }
    }
    ready
}

/// One fixed program. A cache entry stores both subsets by value.
/// Only nonempty source sets are looked up, so state zero denotes an empty slot.
pub struct Engine {
    code: Vec<Op>,
    start: u64,
    table: Vec<u64>,
    cache: Vec<Entry>,
}

impl Engine {
    /// Compile, take initial closure, and allocate only the chosen acceleration.
    #[must_use]
    pub fn new(pattern: Pattern, plan: Plan) -> Self {
        let code = compile(pattern);
        let mut work = Work::default();
        let start = closure::<false>(&code, 1 << (code.len() - 1), &mut work);
        let table = if matches!(plan, Plan::Preclosed) {
            (0..code.len())
                .map(|i| closure::<false>(&code, 1 << i, &mut work))
                .collect()
        } else {
            Vec::new()
        };
        let size = match plan {
            Plan::Eight => 8,
            Plan::Large => 512,
            _ => 0,
        };
        Self {
            code,
            start,
            table,
            cache: vec![Entry::default(); size],
        }
    }

    /// Heap capacity in bytes, excluding allocator metadata and the result buffer.
    #[must_use]
    pub fn bytes(&self) -> usize {
        self.code.capacity() * size_of::<Op>()
            + self.table.capacity() * 8
            + self.cache.capacity() * size_of::<Entry>()
    }

    fn step<const COUNT: bool>(&mut self, state: u64, byte: u8, work: &mut Work) -> u64 {
        let mut slot = None;
        if !self.cache.is_empty() {
            let hash = (state ^ (u64::from(byte) << 17)).wrapping_mul(0x9e37_79b9_7f4a_7c15);
            let index = usize::try_from(hash >> (64 - self.cache.len().trailing_zeros())).unwrap();
            let item = &self.cache[index];
            if item.state == state && item.byte == byte {
                if COUNT {
                    work.hits += 1;
                }
                return item.next;
            }
            if COUNT {
                work.misses += 1;
            }
            slot = Some(index);
        }
        let mut remaining = state & !1;
        let mut next = 0;
        while remaining != 0 {
            let pc = take(&mut remaining);
            if COUNT {
                work.tests += 1;
            }
            let dest = match self.code[pc] {
                Op::Byte(c, k) if c == byte => k,
                Op::Any(k) => k,
                _ => continue,
            };
            next |= if self.table.is_empty() {
                1 << dest
            } else {
                self.table[dest]
            };
        }
        if self.table.is_empty() {
            next = closure::<COUNT>(&self.code, next, work);
        }
        if let Some(index) = slot {
            self.cache[index] = Entry { state, next, byte };
        }
        next
    }

    fn scan<const COUNT: bool>(&mut self, text: &[u8], work: &mut Work) -> Vec<usize> {
        let mut ready = self.start;
        let mut ends = Vec::with_capacity(text.len() + 1);
        if ready & 1 != 0 {
            ends.push(0);
        }
        for (i, &byte) in text.iter().enumerate() {
            if ready == 0 {
                break;
            }
            ready = self.step::<COUNT>(ready, byte, work);
            if ready & 1 != 0 {
                ends.push(i + 1);
            }
        }
        ends
    }

    /// Return all accepted prefix lengths, including zero when applicable.
    /// Retain transition entries across calls and reset the active set.
    pub fn ends(&mut self, text: &[u8]) -> Vec<usize> {
        self.scan::<false>(text, &mut Work::default())
    }

    /// Run with logical operation counts. Excludes construction.
    pub fn profile(&mut self, text: &[u8]) -> (Vec<usize>, Work) {
        let mut work = Work::default();
        (self.scan::<true>(text, &mut work), work)
    }
}
