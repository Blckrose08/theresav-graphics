use thiserror::Error;

#[derive(Error, Debug, Clone, PartialEq, Eq)]
pub enum MemoryError {
    #[error("Alokasi memori ({requested} bytes) melampaui kuota yang diizinkan ({quota} bytes). Penggunaan aktif saat ini: {active} bytes")]
    QuotaExceeded {
        requested: u64,
        quota: u64,
        active: u64,
    },

    #[error("Overflow integer saat menghitung ukuran buffer atau stride memori")]
    CalculationOverflow,

    #[error("Alokasi memori gagal dari sistem operasi (out of memory)")]
    AllocationFailed,

    #[error("Akses memori di luar batas buffer (out-of-bounds): index/offset {offset} >= capacity {capacity}")]
    OutOfBounds {
        offset: usize,
        capacity: usize,
    },
}
