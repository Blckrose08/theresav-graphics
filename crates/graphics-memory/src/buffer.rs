use std::ops::{Deref, DerefMut};
use std::sync::Arc;
use crate::error::MemoryError;
use crate::manager::MemoryManager;

#[derive(Debug)]
pub struct ManagedBuffer {
    data: Vec<u8>,
    manager: Arc<MemoryManager>,
    size: usize,
}

impl ManagedBuffer {
    pub(crate) fn new(data: Vec<u8>, manager: Arc<MemoryManager>) -> Self {
        let size = data.len();
        Self { data, manager, size }
    }

    pub fn len(&self) -> usize {
        self.size
    }

    pub fn is_empty(&self) -> bool {
        self.size == 0
    }

    pub fn as_slice(&self) -> &[u8] {
        &self.data[..]
    }

    pub fn as_mut_slice(&mut self) -> &mut [u8] {
        &mut self.data[..]
    }

    pub fn clone_in(&self, manager: &Arc<MemoryManager>) -> Result<Self, MemoryError> {
        manager.allocate_from_slice(&self.data)
    }

    pub fn manager(&self) -> &Arc<MemoryManager> {
        &self.manager
    }
}

impl Deref for ManagedBuffer {
    type Target = [u8];

    #[inline]
    fn deref(&self) -> &Self::Target {
        &self.data
    }
}

impl DerefMut for ManagedBuffer {
    #[inline]
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.data
    }
}

impl Drop for ManagedBuffer {
    fn drop(&mut self) {
        self.manager.release(self.size as u64);
    }
}
