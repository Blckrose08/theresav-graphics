use thiserror::Error;
use graphics_core::GraphicsError;
use graphics_security::SecurityError;
use graphics_memory::MemoryError;
use graphics_mask::MaskError;

#[derive(Error, Debug)]
pub enum LayerError {
    #[error("Layer dengan ID {0} tidak ditemukan")]
    LayerNotFound(u64),

    #[error("Indeks layer tidak valid: {index} (total: {total})")]
    InvalidLayerIndex {
        index: usize,
        total: usize,
    },

    #[error("Kesalahan masking: {0}")]
    Mask(#[from] MaskError),

    #[error("Kesalahan grafis core: {0}")]
    Core(#[from] GraphicsError),

    #[error("Kesalahan keamanan: {0}")]
    Security(#[from] SecurityError),

    #[error("Kesalahan memori: {0}")]
    Memory(#[from] MemoryError),
}

pub type LayerResult<T> = Result<T, LayerError>;
