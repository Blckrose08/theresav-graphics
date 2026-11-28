use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use crate::buffer::ManagedBuffer;
use crate::error::MemoryError;

#[derive(Debug)]
pub struct MemoryManager {
    quota_bytes: u64,
    allocated_bytes: AtomicU64,
    peak_bytes: AtomicU64,
    total_allocations: AtomicU64,
}

impl MemoryManager {
    pub fn new(quota_bytes: u64) -> Arc<Self> {
        Arc::new(Self {
            quota_bytes,
            allocated_bytes: AtomicU64::new(0),
            peak_bytes: AtomicU64::new(0),
            total_allocations: AtomicU64::new(0),
        })
    }

    pub fn try_reserve(&self, bytes: u64) -> Result<(), MemoryError> {
        let mut current = self.allocated_bytes.load(Ordering::Relaxed);
        loop {
            let new_total = current.checked_add(bytes).ok_or(MemoryError::CalculationOverflow)?;
            if new_total > self.quota_bytes {
                return Err(MemoryError::QuotaExceeded {
                    requested: bytes,
                    quota: self.quota_bytes,
                    active: current,
                });
            }

            match self.allocated_bytes.compare_exchange_weak(
                current,
                new_total,
                Ordering::SeqCst,
                Ordering::Relaxed,
            ) {
                Ok(_) => {
                    self.update_peak(new_total);
                    self.total_allocations.fetch_add(1, Ordering::Relaxed);
                    return Ok(());
                }
                Err(actual) => current = actual,
            }
        }
    }

    pub fn release(&self, bytes: u64) {
        self.allocated_bytes.fetch_sub(bytes, Ordering::SeqCst);
    }

    fn update_peak(&self, new_val: u64) {
        let mut current_peak = self.peak_bytes.load(Ordering::Relaxed);
        while new_val > current_peak {
            match self.peak_bytes.compare_exchange_weak(
                current_peak,
                new_val,
                Ordering::Relaxed,
                Ordering::Relaxed,
            ) {
                Ok(_) => break,
                Err(actual) => current_peak = actual,
            }
        }
    }

    pub fn allocate(self: &Arc<Self>, size: usize) -> Result<ManagedBuffer, MemoryError> {
        let size_u64 = size as u64;
        self.try_reserve(size_u64)?;

        // Gunakan alokasi zeroed untuk mencegah uninitialized memory leakage
        let mut vec = Vec::new();
        if vec.try_reserve_exact(size).is_err() {
            self.release(size_u64);
            return Err(MemoryError::AllocationFailed);
        }
        vec.resize(size, 0u8);

        Ok(ManagedBuffer::new(vec, Arc::clone(self)))
    }

    pub fn allocate_from_slice(self: &Arc<Self>, slice: &[u8]) -> Result<ManagedBuffer, MemoryError> {
        let size = slice.len();
        let size_u64 = size as u64;
        self.try_reserve(size_u64)?;

        let mut vec = Vec::new();
        if vec.try_reserve_exact(size).is_err() {
            self.release(size_u64);
            return Err(MemoryError::AllocationFailed);
        }
        vec.extend_from_slice(slice);

        Ok(ManagedBuffer::new(vec, Arc::clone(self)))
    }

    pub fn allocated_bytes(&self) -> u64 {
        self.allocated_bytes.load(Ordering::SeqCst)
    }

    pub fn peak_bytes(&self) -> u64 {
        self.peak_bytes.load(Ordering::SeqCst)
    }

    pub fn quota_bytes(&self) -> u64 {
        self.quota_bytes
    }

    pub fn total_allocations(&self) -> u64 {
        self.total_allocations.load(Ordering::Relaxed)
    }
}
