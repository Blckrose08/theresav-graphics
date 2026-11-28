use thiserror::Error;
use graphics_core::GraphicsError;
use graphics_security::SecurityError;
use graphics_memory::MemoryError;

#[derive(Error, Debug)]
pub enum FontError {
    #[error("Gagal melakukan parsing font: {0}")]
    ParseFailed(String),

    #[error("Font tidak ditemukan di registry: {0}")]
    NotFound(String),

    #[error("Ukuran font tidak valid: {0}")]
    InvalidFontSize(f32),

    #[error("Kesalahan grafis core: {0}")]
    Core(#[from] GraphicsError),

    #[error("Kesalahan keamanan font: {0}")]
    Security(#[from] SecurityError),

    #[error("Kesalahan memori: {0}")]
    Memory(#[from] MemoryError),

    #[error("Kesalahan I/O: {0}")]
    Io(#[from] std::io::Error),
}

pub type FontResult<T> = Result<T, FontError>;
