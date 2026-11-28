use thiserror::Error;
use graphics_core::GraphicsError;
use graphics_security::SecurityError;
use graphics_memory::MemoryError;

#[derive(Error, Debug)]
pub enum MaskError {
    #[error("Dimensi mask ({mask_w}x{mask_h}) tidak cocok dengan target ({target_w}x{target_h})")]
    DimensionMismatch {
        mask_w: u32,
        mask_h: u32,
        target_w: u32,
        target_h: u32,
    },

    #[error("Kesalahan grafis core: {0}")]
    Core(#[from] GraphicsError),

    #[error("Kesalahan keamanan: {0}")]
    Security(#[from] SecurityError),

    #[error("Kesalahan memori: {0}")]
    Memory(#[from] MemoryError),
}

pub type MaskResult<T> = Result<T, MaskError>;
