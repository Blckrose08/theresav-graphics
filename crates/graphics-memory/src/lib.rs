pub mod buffer;
pub mod error;
pub mod layout;
pub mod manager;

pub use buffer::ManagedBuffer;
pub use error::MemoryError;
pub use layout::BufferLayout;
pub use manager::MemoryManager;

#[cfg(test)]
mod tests {
    use super::*;
    use graphics_security::SecurityProfile;

    #[test]
    fn test_memory_quota_and_raii() {
        let quota = 1024 * 1024; // 1MB
        let manager = MemoryManager::new(quota);

        assert_eq!(manager.allocated_bytes(), 0);

        let buf1 = manager.allocate(500 * 1024).expect("Alokasi 500KB berhasil");
        assert_eq!(manager.allocated_bytes(), 500 * 1024);
        assert_eq!(manager.peak_bytes(), 500 * 1024);

        // Alokasi melebihi sisa kuota harus gagal
        assert!(manager.allocate(600 * 1024).is_err());

        // Alokasi kedua yang muat
        let buf2 = manager.allocate(400 * 1024).expect("Alokasi 400KB berhasil");
        assert_eq!(manager.allocated_bytes(), 900 * 1024);

        // Drop buf1 -> memori harus berkurang otomatis
        drop(buf1);
        assert_eq!(manager.allocated_bytes(), 400 * 1024);

        drop(buf2);
        assert_eq!(manager.allocated_bytes(), 0);
    }

    #[test]
    fn test_stride_calculation_and_overflow_protection() {
        let stride = BufferLayout::calculate_stride(100, 4, 4).unwrap();
        assert_eq!(stride, 400);

        let stride_aligned = BufferLayout::calculate_stride(101, 3, 4).unwrap();
        // 101 * 3 = 303 -> aligned to 4 is 304
        assert_eq!(stride_aligned, 304);

        let overflow = BufferLayout::calculate_stride(u32::MAX, usize::MAX / 2, 4);
        assert!(overflow.is_err());

        // Validasi dengan limits
        let limits = SecurityProfile::Strict.default_limits();
        let valid = BufferLayout::validate_and_calculate_size(1000, 1000, 4, 1, Some(&limits));
        assert!(valid.is_ok());

        let invalid_dim = BufferLayout::validate_and_calculate_size(10_000, 10_000, 4, 1, Some(&limits));
        assert!(invalid_dim.is_err());
    }
}
