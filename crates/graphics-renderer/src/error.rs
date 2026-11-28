use thiserror::Error;
use graphics_core::GraphicsError;
use graphics_security::SecurityError;
use graphics_memory::MemoryError;

#[derive(Error, Debug)]
pub enum RenderError {
    #[error("Matriks transformasi tidak valid atau singular (determinan = 0): {0:?}")]
    SingularMatrix(String),

    #[error("Koordinat tidak berhingga (NaN atau Infinity) terdeteksi: {0}")]
    NonFiniteCoordinate(String),

    #[error("Path tidak valid atau kosong")]
    EmptyPath,

    #[error("Batas operasi render terlampaui: {count} > {limit}")]
    TooManyOperations {
        count: usize,
        limit: usize,
    },

    #[error("Kesalahan grafis core: {0}")]
    Core(#[from] GraphicsError),

    #[error("Kesalahan keamanan: {0}")]
    Security(#[from] SecurityError),

    #[error("Kesalahan memori: {0}")]
    Memory(#[from] MemoryError),
}

pub type RenderResult<T> = Result<T, RenderError>;
