use thiserror::Error;
use graphics_core::GraphicsError;
use graphics_codec::CodecError;
use graphics_security::SecurityError;
use graphics_memory::MemoryError;

#[derive(Error, Debug)]
pub enum AnimationError {
    #[error("Jumlah frame melebihi batas keamanan: {frames} > {limit}")]
    TooManyFrames {
        frames: u32,
        limit: u32,
    },

    #[error("Animasi tidak memiliki frame (kosong)")]
    EmptyAnimation,

    #[error("Gagal melakukan decode/encode GIF animasi: {0}")]
    GifCodecFailed(String),

    #[error("Kesalahan codec: {0}")]
    Codec(#[from] CodecError),

    #[error("Kesalahan core grafis: {0}")]
    Core(#[from] GraphicsError),

    #[error("Kesalahan keamanan: {0}")]
    Security(#[from] SecurityError),

    #[error("Kesalahan memori: {0}")]
    Memory(#[from] MemoryError),
}

pub type AnimationResult<T> = Result<T, AnimationError>;
