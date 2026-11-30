//! Safe model of an owner-managed page with generation-checked slot returns.

use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_PAGE: AtomicU64 = AtomicU64::new(0);

/// Authority to allocate, collect or transfer a page at one ownership epoch.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Owner {
    page_id: u64,
    worker: usize,
    epoch: u64,
}

/// Authority to return exactly one live incarnation of a slot on this page.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Handle {
    page_id: u64,
    slot: usize,
    generation: u64,
}

impl Handle {
    /// Returns the physical slot index within the page.
    #[must_use]
    pub fn slot(self) -> usize {
        self.slot
    }
}

#[derive(Debug)]
enum Slot {
    Free(u64),
    Live(u64),
    Queued(u64),
}

struct State {
    owner: Owner,
    slots: Vec<Slot>,
    free: Vec<usize>,
    inbox: Vec<usize>,
}

/// A fixed-capacity page with a page-stable remote inbox.
///
/// The caller passes the actual worker identity. Each capability is bound to
/// its original page.
pub struct Page(Mutex<State>);

impl Page {
    /// Creates a page and returns its initial authority.
    ///
    /// # Panics
    ///
    /// Panics if the process exhausts all page identities.
    #[must_use]
    pub fn new(worker: usize, capacity: usize) -> (Self, Owner) {
        let page_id = NEXT_PAGE
            .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |id| id.checked_add(1))
            .expect("page identity space exhausted");
        let owner = Owner {
            page_id,
            worker,
            epoch: 0,
        };
        (
            Self(Mutex::new(State {
                owner,
                slots: (0..capacity).map(|_| Slot::Free(0)).collect(),
                free: (0..capacity).collect(),
                inbox: Vec::with_capacity(capacity),
            })),
            owner,
        )
    }

    /// Allocates one available slot for the current owner.
    ///
    /// Returns `None` for stale authority, exhaustion or generation overflow.
    ///
    /// # Panics
    ///
    /// Panics if the page lock is poisoned or its free list is inconsistent.
    pub fn allocate(&self, owner: Owner) -> Option<Handle> {
        let mut page = self.0.lock().unwrap();
        if owner != page.owner {
            return None;
        }
        let &slot = page.free.last()?;
        let Slot::Free(previous) = page.slots[slot] else {
            unreachable!("free list contains a non-free slot");
        };
        let generation = previous.checked_add(1)?;
        page.free.pop();
        page.slots[slot] = Slot::Live(generation);
        Some(Handle {
            page_id: owner.page_id,
            slot,
            generation,
        })
    }

    /// Returns a live handle. A remote return joins the page inbox.
    ///
    /// Returns false if the slot or its lifetime is invalid.
    ///
    /// # Panics
    ///
    /// Panics if the page lock is poisoned.
    pub fn release(&self, worker: usize, handle: Handle) -> bool {
        let mut page = self.0.lock().unwrap();
        let slot = handle.slot;
        let generation = handle.generation;
        if handle.page_id != page.owner.page_id
            || !matches!(page.slots.get(slot), Some(Slot::Live(current)) if *current == generation)
        {
            return false;
        }
        if worker == page.owner.worker {
            page.slots[slot] = Slot::Free(generation);
            page.free.push(slot);
        } else {
            page.slots[slot] = Slot::Queued(generation);
            page.inbox.push(slot);
        }
        true
    }

    /// Publishes queued slots for reuse. Stale owners receive `None`.
    ///
    /// # Panics
    ///
    /// Panics if the page lock is poisoned or its inbox is inconsistent.
    pub fn collect(&self, owner: Owner) -> Option<usize> {
        let mut page = self.0.lock().unwrap();
        if owner != page.owner {
            return None;
        }
        let count = page.inbox.len();
        while let Some(slot) = page.inbox.pop() {
            let Slot::Queued(generation) = page.slots[slot] else {
                unreachable!("inbox contains a non-queued slot");
            };
            page.slots[slot] = Slot::Free(generation);
            page.free.push(slot);
        }
        Some(count)
    }

    /// Transfers the page and its inbox to a new epoch. Existing handles survive.
    ///
    /// Returns `None` for stale authority or epoch overflow.
    ///
    /// # Panics
    ///
    /// Panics if the page lock is poisoned.
    pub fn transfer(&self, owner: Owner, worker: usize) -> Option<Owner> {
        let mut page = self.0.lock().unwrap();
        if owner != page.owner {
            return None;
        }
        let authority = Owner {
            page_id: owner.page_id,
            worker,
            epoch: owner.epoch.checked_add(1)?,
        };
        page.owner = authority;
        Some(authority)
    }
}
