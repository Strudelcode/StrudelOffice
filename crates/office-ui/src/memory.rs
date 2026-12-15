//! Shared, thread-safe accounting for memory retained by expensive features.
//!
//! Reservations are estimates, not process RSS measurements. Components reserve
//! before retaining decoded assets, temporary import buffers or other large data,
//! then release automatically when the reservation is dropped.
use std::sync::{
    Arc,
    atomic::{AtomicU64, AtomicUsize, Ordering},
};

#[derive(Debug)]
struct BudgetState {
    limit: usize,
    used: AtomicUsize,
    peak: AtomicUsize,
    rejected: AtomicU64,
}

#[derive(Debug, Clone)]
pub struct MemoryBudget {
    state: Arc<BudgetState>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MemoryBudgetSnapshot {
    pub limit_bytes: usize,
    pub used_bytes: usize,
    pub peak_bytes: usize,
    pub rejected_reservations: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MemoryBudgetError {
    pub requested_bytes: usize,
    pub used_bytes: usize,
    pub limit_bytes: usize,
}

impl std::fmt::Display for MemoryBudgetError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "memory budget exceeded: requested {} bytes with {} of {} bytes already reserved",
            self.requested_bytes, self.used_bytes, self.limit_bytes
        )
    }
}

impl std::error::Error for MemoryBudgetError {}

impl MemoryBudget {
    pub fn new(limit_bytes: usize) -> Self {
        Self {
            state: Arc::new(BudgetState {
                limit: limit_bytes,
                used: AtomicUsize::new(0),
                peak: AtomicUsize::new(0),
                rejected: AtomicU64::new(0),
            }),
        }
    }

    /// Attempts to reserve estimated retained bytes without exceeding the limit.
    /// The returned guard releases the reservation automatically on drop.
    pub fn try_reserve(&self, bytes: usize) -> Result<MemoryReservation, MemoryBudgetError> {
        self.reserve_additional(bytes)?;
        Ok(MemoryReservation { budget: self.clone(), bytes })
    }

    pub fn snapshot(&self) -> MemoryBudgetSnapshot {
        MemoryBudgetSnapshot {
            limit_bytes: self.state.limit,
            used_bytes: self.state.used.load(Ordering::Relaxed),
            peak_bytes: self.state.peak.load(Ordering::Relaxed),
            rejected_reservations: self.state.rejected.load(Ordering::Relaxed),
        }
    }

    fn reserve_additional(&self, bytes: usize) -> Result<(), MemoryBudgetError> {
        let mut current = self.state.used.load(Ordering::Relaxed);
        loop {
            let Some(next) = current.checked_add(bytes) else {
                self.state.rejected.fetch_add(1, Ordering::Relaxed);
                return Err(MemoryBudgetError {
                    requested_bytes: bytes,
                    used_bytes: current,
                    limit_bytes: self.state.limit,
                });
            };
            if next > self.state.limit {
                self.state.rejected.fetch_add(1, Ordering::Relaxed);
                return Err(MemoryBudgetError {
                    requested_bytes: bytes,
                    used_bytes: current,
                    limit_bytes: self.state.limit,
                });
            }
            match self.state.used.compare_exchange_weak(
                current, next, Ordering::AcqRel, Ordering::Relaxed
            ) {
                Ok(_) => {
                    self.state.peak.fetch_max(next, Ordering::Relaxed);
                    return Ok(());
                }
                Err(observed) => current = observed,
            }
        }
    }

    fn release(&self, bytes: usize) {
        let previous = self.state.used.fetch_sub(bytes, Ordering::AcqRel);
        debug_assert!(previous >= bytes, "memory reservation released more than once");
    }
}

/// RAII guard representing one retained or in-flight allocation estimate.
#[derive(Debug)]
pub struct MemoryReservation {
    budget: MemoryBudget,
    bytes: usize,
}

impl MemoryReservation {
    pub fn bytes(&self) -> usize { self.bytes }

    /// Adjusts a reservation before changing the allocation it represents.
    /// Growing can fail; shrinking always succeeds.
    pub fn resize(&mut self, new_bytes: usize) -> Result<(), MemoryBudgetError> {
        if new_bytes > self.bytes {
            self.budget.reserve_additional(new_bytes - self.bytes)?;
        } else if new_bytes < self.bytes {
            self.budget.release(self.bytes - new_bytes);
        }
        self.bytes = new_bytes;
        Ok(())
    }
}

impl Drop for MemoryReservation {
    fn drop(&mut self) {
        self.budget.release(self.bytes);
        self.bytes = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reservations_are_released_when_guards_drop() {
        let budget = MemoryBudget::new(100);
        let reservation = budget.try_reserve(60).unwrap();
        assert_eq!(budget.snapshot().used_bytes, 60);
        drop(reservation);
        assert_eq!(budget.snapshot().used_bytes, 0);
    }

    #[test]
    fn failed_reservations_do_not_change_accounting() {
        let budget = MemoryBudget::new(10);
        let _held = budget.try_reserve(8).unwrap();
        let error = budget.try_reserve(3).unwrap_err();
        assert_eq!(error.used_bytes, 8);
        assert_eq!(budget.snapshot().used_bytes, 8);
        assert_eq!(budget.snapshot().rejected_reservations, 1);
    }

    #[test]
    fn reservation_can_grow_and_shrink_safely() {
        let budget = MemoryBudget::new(100);
        let mut reservation = budget.try_reserve(20).unwrap();
        reservation.resize(70).unwrap();
        assert_eq!(budget.snapshot().used_bytes, 70);
        assert!(reservation.resize(101).is_err());
        assert_eq!(reservation.bytes(), 70);
        reservation.resize(10).unwrap();
        assert_eq!(budget.snapshot().used_bytes, 10);
    }

    #[test]
    fn peak_is_retained_after_release() {
        let budget = MemoryBudget::new(100);
        let first = budget.try_reserve(40).unwrap();
        let second = budget.try_reserve(30).unwrap();
        drop(first);
        drop(second);
        let snapshot = budget.snapshot();
        assert_eq!(snapshot.used_bytes, 0);
        assert_eq!(snapshot.peak_bytes, 70);
    }

    #[test]
    fn concurrent_reservations_never_exceed_the_limit() {
        let budget = MemoryBudget::new(100);
        let workers: Vec<_> = (0..8).map(|_| {
            let budget = budget.clone();
            std::thread::spawn(move || {
                (0..100).filter_map(|_| budget.try_reserve(7).ok()).count()
            })
        }).collect();
        let acquired: usize = workers.into_iter().map(|worker| worker.join().unwrap()).sum();
        assert!(acquired >= 14);
        assert_eq!(budget.snapshot().used_bytes, 0);
        assert!(budget.snapshot().peak_bytes <= 100);
    }
}
