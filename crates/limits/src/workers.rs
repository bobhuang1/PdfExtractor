//! Sharing the machine's cores and memory between the documents of a run.
//!
//! The pages of one document can be read side by side, and so can the documents
//! of one run. Both draw on the same cores, so the count of them is kept here,
//! once for the process: a document takes only the cores nobody is using, never
//! waits for one, and hands them back when its pages are done.

use std::num::NonZeroUsize;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Condvar, LazyLock, Mutex, MutexGuard, PoisonError};

/// Fewest items worth a thread of their own.
const ITEMS_PER_WORKER: usize = 4;

static CORES: LazyLock<usize> =
    LazyLock::new(|| std::thread::available_parallelism().map_or(1, NonZeroUsize::get));
static FREE: LazyLock<Mutex<usize>> = LazyLock::new(|| Mutex::new(*CORES));

/// Cores held until this is dropped.
#[derive(Debug)]
pub struct Cores(usize);

impl Cores {
    /// Take up to `wanted` of the cores nobody holds; there may be none.
    pub fn take(wanted: usize) -> Self {
        let mut free = lock(&FREE);
        let taken = wanted.min(*free);
        *free -= taken;
        Self(taken)
    }

    /// How many were free to take.
    pub fn count(&self) -> usize {
        self.0
    }
}

impl Drop for Cores {
    fn drop(&mut self) {
        *lock(&FREE) += self.0;
    }
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// `work` done on every item, on this thread and whatever cores are free, with
/// the results in the items' own order.
///
/// A panic in `work` is raised again here, as it would be from a plain loop.
pub fn map_in_order<T: Sync, R: Send>(items: &[T], work: impl Fn(usize, &T) -> R + Sync) -> Vec<R> {
    let wanted = (items.len() / ITEMS_PER_WORKER)
        .min(*CORES)
        .saturating_sub(1);
    let helpers = Cores::take(wanted);
    map_with(helpers.count(), items, work)
}

fn map_with<T: Sync, R: Send>(
    helpers: usize,
    items: &[T],
    work: impl Fn(usize, &T) -> R + Sync,
) -> Vec<R> {
    if helpers == 0 {
        return items
            .iter()
            .enumerate()
            .map(|(index, item)| work(index, item))
            .collect();
    }
    let next = AtomicUsize::new(0);
    let run = || {
        let mut done = Vec::new();
        loop {
            let index = next.fetch_add(1, Ordering::Relaxed);
            let Some(item) = items.get(index) else {
                return done;
            };
            done.push((index, work(index, item)));
        }
    };
    let mut done = std::thread::scope(|scope| {
        let threads: Vec<_> = (0..helpers).map(|_| scope.spawn(run)).collect();
        let mut done = run();
        for thread in threads {
            match thread.join() {
                Ok(part) => done.extend(part),
                Err(panic) => std::panic::resume_unwind(panic),
            }
        }
        done
    });
    done.sort_unstable_by_key(|(index, _)| *index);
    done.into_iter().map(|(_, result)| result).collect()
}

/// A bound on the bytes of input the documents of a run hold between them.
///
/// Each document's own budgets bound that document; this keeps many large ones
/// from being read at the same moment. A document larger than the whole bound is
/// let in when nothing else is, so every document gets its turn.
#[derive(Debug)]
pub struct Admission {
    bound: u64,
    held: Mutex<u64>,
    freed: Condvar,
}

impl Admission {
    pub fn new(bound: u64) -> Self {
        Self {
            bound,
            held: Mutex::new(0),
            freed: Condvar::new(),
        }
    }

    /// Wait until `bytes` more fit, and hold them until the answer is dropped.
    pub fn enter(&self, bytes: u64) -> Admitted<'_> {
        let mut held = lock(&self.held);
        while *held > 0 && held.saturating_add(bytes) > self.bound {
            held = self
                .freed
                .wait(held)
                .unwrap_or_else(PoisonError::into_inner);
        }
        *held = held.saturating_add(bytes);
        Admitted { of: self, bytes }
    }
}

/// One document's share of an [`Admission`], given back when dropped.
#[derive(Debug)]
pub struct Admitted<'a> {
    of: &'a Admission,
    bytes: u64,
}

impl Drop for Admitted<'_> {
    fn drop(&mut self) {
        let mut held = lock(&self.of.held);
        *held = held.saturating_sub(self.bytes);
        self.of.freed.notify_all();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn results_keep_the_items_order_however_many_threads_there_are() {
        let items: Vec<usize> = (0..500).collect();
        for helpers in [0, 1, 7] {
            let doubled = map_with(helpers, &items, |index, item| {
                if item % 50 == 0 {
                    std::thread::sleep(std::time::Duration::from_millis(1));
                }
                index + item
            });
            assert_eq!(doubled, items.iter().map(|i| i * 2).collect::<Vec<_>>());
        }
        assert!(map_in_order(&[] as &[u8], |_, _| ()).is_empty());
    }

    #[test]
    fn a_panic_on_another_thread_is_raised_here() {
        let items = [0; 64];
        let caught = std::panic::catch_unwind(|| {
            map_with(3, &items, |index, _| assert_ne!(index, 40, "page forty"));
        });
        let message = caught.expect_err("the panic was lost");
        let message = message.downcast_ref::<String>().expect("its own message");
        assert!(message.contains("page forty"), "{message}");
    }

    #[test]
    fn documents_never_hold_more_than_the_bound_between_them() {
        let admission = Admission::new(100);
        let (now, most) = (AtomicUsize::new(0), AtomicUsize::new(0));
        std::thread::scope(|scope| {
            for bytes in [60, 60, 30, 90, 10, 50, 100, 40] {
                let (admission, now, most) = (&admission, &now, &most);
                scope.spawn(move || {
                    let _held = admission.enter(bytes);
                    let total = now.fetch_add(bytes as usize, Ordering::SeqCst) + bytes as usize;
                    most.fetch_max(total, Ordering::SeqCst);
                    std::thread::sleep(std::time::Duration::from_millis(2));
                    now.fetch_sub(bytes as usize, Ordering::SeqCst);
                });
            }
        });
        assert!(most.into_inner() <= 100);
        // One past the bound on its own is let in rather than waiting for ever.
        drop(admission.enter(5_000));
        assert_eq!(*lock(&admission.held), 0);
    }
}
