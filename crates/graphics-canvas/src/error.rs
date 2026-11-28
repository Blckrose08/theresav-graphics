use thiserror::Error;
use graphics_core::GraphicsError;
use graphics_renderer::RenderError;
use graphics_codec::CodecError;
use graphics_security::SecurityError;
use graphics_memory::MemoryError;

#[derive(Error, Debug)]
pub enum CanvasError {
    #[error("Format warna CSS tidak valid: {0}")]
    InvalidColor(String),

    #[error("Tidak ada state yang tersimpan di stack untuk di-restore")]
    EmptyStateStack,

    #[error("Kesalahan rendering: {0}")]
    Render(#[from] RenderError),

    #[error("Kesalahan codec: {0}")]
    Codec(#[from] CodecError),

    #[error("Kesalahan grafis core: {0}")]
    Core(#[from] GraphicsError),

    #[error("Kesalahan keamanan: {0}")]
    Security(#[from] SecurityError),

    #[error("Kesalahan memori: {0}")]
    Memory(#[from] MemoryError),

    #[error("Kesalahan I/O: {0}")]
    Io(#[from] std::io::Error),
}

pub type CanvasResult<T> = Result<T, CanvasError>;
