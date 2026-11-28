use thiserror::Error;
use graphics_core::GraphicsError;
use graphics_security::SecurityError;
use graphics_memory::MemoryError;
use graphics_codec::CodecError;

#[derive(Error, Debug)]
pub enum ImageProcessingError {
    #[error("Koordinat crop di luar batas citra: x={x}, y={y}, w={w}, h={h}, dimensi={img_w}x{img_h}")]
    InvalidCropBounds {
        x: u32,
        y: u32,
        w: u32,
        h: u32,
        img_w: u32,
        img_h: u32,
    },

    #[error("Dimensi target tidak valid: {w}x{h}")]
    InvalidTargetDimensions {
        w: u32,
        h: u32,
    },

    #[error("Parameter tidak valid: {0}")]
    InvalidParameter(String),

    #[error("Kesalahan I/O: {0}")]
    Io(#[from] std::io::Error),

    #[error("Kesalahan grafis core: {0}")]
    Core(#[from] GraphicsError),

    #[error("Kesalahan codec: {0}")]
    Codec(#[from] CodecError),

    #[error("Kesalahan keamanan: {0}")]
    Security(#[from] SecurityError),

    #[error("Kesalahan memori: {0}")]
    Memory(#[from] MemoryError),
}

pub type ImageResult<T> = Result<T, ImageProcessingError>;
