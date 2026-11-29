//! Equal-size, serial cache replay with an explicit recent-frequency gate.

use std::collections::VecDeque;

const ROWS: usize = 4;
type Queue = VecDeque<u32>;

/// Replay policies. The first three share one LRU queue.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Policy {
    /// Admit every miss into a least-recently-used queue.
    Lru,
    /// Gate LRU replacement using saturating counters with periodic aging.
    Tiny,
    /// Keep the same gate and skip aging to isolate stale history.
    Unaged,
    /// Admit into a fixed LRU window and gate entry into a segmented LRU main.
    Window,
}

struct Sketch {
    rows: [Vec<u8>; ROWS],
    elapsed: usize,
    period: Option<usize>,
}

impl Sketch {
    fn new(width: usize, period: Option<usize>) -> Self {
        Self {
            rows: std::array::from_fn(|_| vec![0; width]),
            elapsed: 0,
            period,
        }
    }

    fn column(key: u32, row: usize, width: usize) -> usize {
        let salts = [0, 0x9e37_79b9, 0x3c6e_f372, 0xdaa6_6d2b];
        let mut mixed = key.wrapping_add(salts[row]);
        mixed = (mixed ^ (mixed >> 16)).wrapping_mul(0x7feb_352d);
        mixed = (mixed ^ (mixed >> 15)).wrapping_mul(0x846c_a68b);
        ((mixed ^ (mixed >> 16)) as usize) & (width - 1)
    }

    fn observe(&mut self, key: u32) {
        for (row, counters) in self.rows.iter_mut().enumerate() {
            let slot = Self::column(key, row, counters.len());
            counters[slot] = (counters[slot] + 1).min(15);
        }
        if let Some(period) = self.period {
            self.elapsed += 1;
            if self.elapsed == period {
                for counter in self.rows.iter_mut().flatten() {
                    *counter /= 2;
                }
                self.elapsed = 0;
            }
        }
    }

    fn estimate(&self, key: u32) -> u8 {
        self.rows
            .iter()
            .enumerate()
            .map(|(row, counters)| counters[Self::column(key, row, counters.len())])
            .min()
            .expect("four rows")
    }

    fn admit(&self, candidate: u32, victim: u32) -> bool {
        self.estimate(candidate) > self.estimate(victim)
    }
}

/// Cache state. Queues store oldest to newest and use linear lookup.
pub struct Cache {
    policy: Policy,
    window: Queue,
    probation: Queue,
    protected: Queue,
    main_limit: usize,
    window_limit: usize,
    protected_limit: usize,
    sketch: Option<Sketch>,
}

fn take(queue: &mut Queue, key: u32) -> bool {
    queue
        .iter()
        .position(|&resident| resident == key)
        .and_then(|position| queue.remove(position))
        .is_some()
}

fn touch(queue: &mut Queue, key: u32) -> bool {
    if take(queue, key) {
        queue.push_back(key);
        true
    } else {
        false
    }
}

impl Cache {
    /// Build an empty cache. Window mode reserves at least one main entry.
    ///
    /// # Panics
    ///
    /// Panics for zero capacity, a non-power-of-two sketch width, a zero aging
    /// period, or a window cache with fewer than two entries.
    #[must_use]
    pub fn new(policy: Policy, capacity: usize, width: usize, period: usize) -> Self {
        assert!(capacity > 0 && width.is_power_of_two() && period > 0);
        assert!(policy != Policy::Window || capacity >= 2);
        let window_limit = if policy == Policy::Window {
            (capacity / 8).max(1)
        } else {
            0
        };
        let main_limit = capacity - window_limit;
        let protected_limit = if policy == Policy::Window {
            main_limit - main_limit.div_ceil(4)
        } else {
            0
        };
        let sketch = (policy != Policy::Lru)
            .then(|| Sketch::new(width, (policy != Policy::Unaged).then_some(period)));
        Self {
            policy,
            window: Queue::with_capacity(window_limit),
            probation: Queue::with_capacity(main_limit),
            protected: Queue::with_capacity(protected_limit),
            main_limit,
            window_limit,
            protected_limit,
            sketch,
        }
    }

    /// Return the recent-frequency estimate, when the policy uses a sketch.
    #[must_use]
    pub fn estimate(&self, key: u32) -> Option<u8> {
        self.sketch.as_ref().map(|sketch| sketch.estimate(key))
    }

    /// Apply a reference and return whether the key was resident before it.
    pub fn access(&mut self, key: u32) -> bool {
        if let Some(sketch) = &mut self.sketch {
            sketch.observe(key);
        }
        if self.policy != Policy::Window {
            if touch(&mut self.probation, key) {
                return true;
            }
            self.offer_main(key);
            return false;
        }

        if touch(&mut self.window, key) || touch(&mut self.protected, key) {
            return true;
        }
        if take(&mut self.probation, key) {
            self.promote(key);
            return true;
        }

        let candidate = if self.window.len() == self.window_limit {
            self.window.pop_front()
        } else {
            None
        };
        self.window.push_back(key);
        if let Some(candidate) = candidate {
            self.offer_main(candidate);
        }
        false
    }

    fn promote(&mut self, key: u32) {
        if self.protected_limit == 0 {
            self.probation.push_back(key);
            return;
        }
        if self.protected.len() == self.protected_limit {
            let demoted = self.protected.pop_front().expect("full protected queue");
            self.probation.push_back(demoted);
        }
        self.protected.push_back(key);
    }

    fn offer_main(&mut self, candidate: u32) {
        if self.probation.len() + self.protected.len() == self.main_limit {
            // The protected limit leaves space for at least one probation entry.
            let victim = *self.probation.front().expect("full main has probation");
            if self
                .sketch
                .as_ref()
                .is_some_and(|sketch| !sketch.admit(candidate, victim))
            {
                return;
            }
            self.probation.pop_front();
        }
        self.probation.push_back(candidate);
    }
}
