use crate::error::MemoryError;
use graphics_security::SecurityLimits;

pub struct BufferLayout;

impl BufferLayout {
    /// Menghitung stride baris dengan alignment (biasanya 1 atau 4 byte alignment)
    pub fn calculate_stride(width: u32, bytes_per_pixel: usize, alignment: usize) -> Result<usize, MemoryError> {
        if bytes_per_pixel == 0 {
            return Err(MemoryError::CalculationOverflow);
        }

        let raw_stride = (width as usize)
            .checked_mul(bytes_per_pixel)
            .ok_or(MemoryError::CalculationOverflow)?;

        if alignment <= 1 {
            return Ok(raw_stride);
        }

        let rem = raw_stride % alignment;
        if rem == 0 {
            Ok(raw_stride)
        } else {
            let padding = alignment - rem;
            raw_stride
                .checked_add(padding)
                .ok_or(MemoryError::CalculationOverflow)
        }
    }

    /// Menghitung total ukuran buffer yang dibutuhkan dari stride dan tinggi gambar
    pub fn calculate_buffer_size(stride: usize, height: u32) -> Result<usize, MemoryError> {
        stride
            .checked_mul(height as usize)
            .ok_or(MemoryError::CalculationOverflow)
    }

    /// Validasi dimensi terhadap SecurityLimits dan hitung ukuran total yang aman
    pub fn validate_and_calculate_size(
        width: u32,
        height: u32,
        bytes_per_pixel: usize,
        alignment: usize,
        limits: Option<&SecurityLimits>,
    ) -> Result<(usize, usize), MemoryError> {
        if let Some(lim) = limits {
            lim.validate_dimensions(width, height)
                .map_err(|_| MemoryError::CalculationOverflow)?;
        }

        let stride = Self::calculate_stride(width, bytes_per_pixel, alignment)?;
        let total_size = Self::calculate_buffer_size(stride, height)?;

        if let Some(lim) = limits {
            lim.validate_memory_request(total_size as u64)
                .map_err(|_| MemoryError::QuotaExceeded {
                    requested: total_size as u64,
                    quota: lim.max_memory_bytes,
                    active: 0,
                })?;
        }

        Ok((stride, total_size))
    }
}
