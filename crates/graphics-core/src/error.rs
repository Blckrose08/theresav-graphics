use thiserror::Error;
use graphics_security::SecurityError;
use graphics_memory::MemoryError;

#[derive(Error, Debug)]
pub enum GraphicsError {
    #[error("Kesalahan keamanan: {0}")]
    Security(#[from] SecurityError),

    #[error("Kesalahan manajemen memori: {0}")]
    Memory(#[from] MemoryError),

    #[error("Dimensi citra tidak valid: lebar={0}, tinggi={1}")]
    InvalidDimensions(u32, u32),

    #[error("Koordinat di luar batas gambar: x={x}, y={y}, lebar={width}, tinggi={height}")]
    OutOfBounds {
        x: u32,
        y: u32,
        width: u32,
        height: u32,
    },

    #[error("Format piksel tidak didukung untuk operasi ini: {0:?}")]
    UnsupportedFormat(String),

    #[error("Ukuran buffer tidak cocok: diharapkan {expected} bytes, aktual {actual} bytes")]
    BufferMismatch {
        expected: usize,
        actual: usize,
    },

    #[error("Kesalahan I/O: {0}")]
    Io(#[from] std::io::Error),

    #[error("Kesalahan umum: {0}")]
    Message(String),
}

pub type GraphicsResult<T> = Result<T, GraphicsError>;
