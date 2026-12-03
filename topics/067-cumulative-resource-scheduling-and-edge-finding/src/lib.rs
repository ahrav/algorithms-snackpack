//! Single-snapshot propagation for fixed-duration cumulative scheduling.

/// Whether an interval currently consumes capacity in every solution.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Presence {
    /// The task must run.
    Required,
    /// The task may run or be omitted.
    Optional,
    /// The task is omitted.
    Absent,
}

/// An interval with an inclusive integer start domain and fixed positive size and demand.
#[derive(Clone, Copy, Debug)]
pub struct Task {
    /// Earliest start.
    pub first: u32,
    /// Latest start.
    pub last: u32,
    /// Number of consecutive ticks occupied.
    pub duration: u32,
    /// Capacity used per occupied tick.
    pub demand: u32,
    /// Presence in the current scheduling state.
    pub presence: Presence,
}

impl Task {
    /// A task that must run.
    #[must_use]
    pub const fn required(first: u32, last: u32, duration: u32, demand: u32) -> Self {
        Self {
            first,
            last,
            duration,
            demand,
            presence: Presence::Required,
        }
    }

    fn end(self) -> i64 {
        i64::from(self.last) + i64::from(self.duration)
    }

    fn compulsory(self) -> (i64, i64) {
        let start = i64::from(self.last);
        (
            start,
            start.max(i64::from(self.first) + i64::from(self.duration)),
        )
    }

    fn required_to_run(self) -> bool {
        self.presence == Presence::Required
    }
}

/// The necessary-condition checks to apply to a snapshot.
#[derive(Clone, Copy, Debug)]
pub enum Method {
    /// Build a per-tick difference array, then compress the profile.
    Dense,
    /// Sort compulsory boundary events and visit constant-load spans.
    Sweep,
    /// Sweep plus direct timetable edge-finding window checks.
    Windows,
}

/// The inclusive spans of surviving starts for a task if it runs.
pub type Starts = Vec<(i64, i64)>;

#[derive(Clone, Copy)]
struct Span {
    start: i64,
    end: i64,
    load: i128,
}

fn add_span(profile: &mut Vec<Span>, start: i64, end: i64, load: i128) {
    if start == end || load == 0 {
        return;
    }
    if let Some(previous) = profile.last_mut()
        && previous.end == start
        && previous.load == load
    {
        previous.end = end;
    } else {
        profile.push(Span { start, end, load });
    }
}

fn profile(tasks: &[Task], method: Method) -> Vec<Span> {
    let mut events = Vec::new();
    for task in tasks.iter().copied().filter(|task| task.required_to_run()) {
        let (start, end) = task.compulsory();
        if start < end {
            events.push((start, i128::from(task.demand)));
            events.push((end, -i128::from(task.demand)));
        }
    }
    let mut spans = Vec::new();
    let mut load = 0;
    match method {
        Method::Dense => {
            let horizon = tasks
                .iter()
                .filter(|t| t.presence != Presence::Absent)
                .map(|t| t.end())
                .max()
                .unwrap_or(0);
            assert!(
                horizon <= 1_000_000,
                "dense horizon exceeds one million ticks"
            );
            let mut delta = vec![0; usize::try_from(horizon + 1).expect("bounded horizon")];
            for (time, change) in events {
                delta[usize::try_from(time).expect("nonnegative bounded time")] += change;
            }
            for (time, change) in (0..horizon).zip(delta) {
                load += change;
                add_span(&mut spans, time, time + 1, load);
            }
        }
        Method::Sweep | Method::Windows => {
            events.sort_unstable_by_key(|&(time, _)| time);
            let mut prior = 0;
            for (time, change) in events {
                add_span(&mut spans, prior, time, load);
                load += change;
                prior = time;
            }
        }
    }
    spans
}

/// Return sound candidate starts in task order, or a proved contradiction.
///
/// An empty optional domain forces absence. Absent tasks always have an empty
/// domain. Surviving starts are conditional on presence and need further search.
/// All checks read the original snapshot.
///
/// # Panics
///
/// Panics for inverted domains, zero duration or demand, or a dense horizon
/// exceeding one million ticks.
#[must_use]
pub fn propagate(tasks: &[Task], capacity: u32, method: Method) -> Option<Vec<Starts>> {
    assert!(
        tasks
            .iter()
            .all(|t| t.first <= t.last && t.duration > 0 && t.demand > 0)
    );
    let profile = profile(tasks, method);
    let cap = i128::from(capacity);
    if profile.iter().any(|s| s.load > cap) {
        return None;
    }
    let mut excluded = vec![Vec::new(); tasks.len()];
    for (&task, ranges) in tasks.iter().zip(&mut excluded) {
        if task.presence != Presence::Absent {
            timetable(task, cap, &profile, ranges);
        }
    }
    if matches!(method, Method::Windows) {
        add_window_exclusions(tasks, cap, &profile, &mut excluded)?;
    }
    tasks
        .iter()
        .zip(excluded)
        .map(|(&task, ranges)| {
            if task.presence == Presence::Absent {
                return Some(Vec::new());
            }
            let kept = complement(task, ranges);
            (!kept.is_empty() || !task.required_to_run()).then_some(kept)
        })
        .collect()
}

fn timetable(task: Task, cap: i128, profile: &[Span], ranges: &mut Starts) {
    let demand = i128::from(task.demand);
    if demand > cap {
        ranges.push((i64::from(task.first), i64::from(task.last)));
        return;
    }
    let duration = i64::from(task.duration);
    let (cp_start, cp_end) = task.compulsory();
    for span in profile.iter().filter(|s| s.load + demand > cap) {
        let mut exclude_overlap = |start: i64, end: i64| {
            if start < end {
                ranges.push((start + 1 - duration, end - 1));
            }
        };
        if task.required_to_run() && cp_start < cp_end {
            exclude_overlap(span.start, span.end.min(cp_start));
            exclude_overlap(span.start.max(cp_end), span.end);
        } else {
            exclude_overlap(span.start, span.end);
        }
    }
}

fn overlap(start: i64, end: i64, a: i64, b: i64) -> i128 {
    i128::from((end.min(b) - start.max(a)).max(0))
}

fn add_window_exclusions(
    tasks: &[Task],
    cap: i128,
    profile: &[Span],
    excluded: &mut [Starts],
) -> Option<()> {
    let mut begins = Vec::new();
    let mut ends = Vec::new();
    for &task in tasks.iter().filter(|t| t.required_to_run()) {
        let (lo, hi) = task.compulsory();
        if hi - lo < i64::from(task.duration) {
            begins.push(i64::from(task.first));
            ends.push(task.end());
        }
    }
    begins.sort_unstable();
    begins.dedup();
    ends.sort_unstable();
    ends.dedup();
    let mut own_energy = vec![0; tasks.len()];
    for a in begins {
        for &b in ends.iter().filter(|&&b| a < b) {
            let mut energy: i128 = profile
                .iter()
                .map(|s| s.load * overlap(s.start, s.end, a, b))
                .sum();
            for (&task, own) in tasks.iter().zip(&mut own_energy) {
                if task.required_to_run() {
                    let (lo, hi) = task.compulsory();
                    let demand = i128::from(task.demand);
                    *own = demand * overlap(lo, hi, a, b);
                    if a <= i64::from(task.first) && task.end() <= b {
                        let free = demand * i128::from(i64::from(task.duration) - (hi - lo));
                        energy += free;
                        *own += free;
                    }
                }
            }
            let slack = cap * i128::from(b - a) - energy;
            if slack < 0 {
                return None;
            }
            for ((&task, &own), ranges) in tasks.iter().zip(&own_energy).zip(&mut *excluded) {
                if task.presence != Presence::Absent {
                    let duration = i64::from(task.duration);
                    let k = (slack + own) / i128::from(task.demand) + 1;
                    if k <= i128::from(duration.min(b - a)) {
                        let k = i64::try_from(k).expect("overlap fits duration");
                        ranges.push((a + k - duration, b - k));
                    }
                }
            }
        }
    }
    Some(())
}

fn complement(task: Task, mut excluded: Starts) -> Starts {
    excluded.sort_unstable();
    let mut start = i64::from(task.first);
    let last = i64::from(task.last);
    let mut kept = Vec::new();
    for (lo, hi) in excluded {
        if lo > last {
            break;
        }
        if start < lo {
            kept.push((start, lo - 1));
        }
        start = start.max(hi + 1);
        if start > last {
            return kept;
        }
    }
    kept.push((start, last));
    kept
}
