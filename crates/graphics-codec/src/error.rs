use thiserror::Error;
use graphics_security::SecurityError;
use graphics_memory::MemoryError;
use graphics_core::GraphicsError;

#[derive(Error, Debug)]
pub enum CodecError {
    #[error("Format citra tidak didukung: {0}")]
    UnsupportedFormat(String),

    #[error("Header file citra korup atau data terpotong: {0}")]
    CorruptedHeader(String),

    #[error("Gagal melakukan dekode citra ({format}): {details}")]
    DecodeFailed {
        format: String,
        details: String,
    },

    #[error("Gagal melakukan enkode citra ({format}): {details}")]
    EncodeFailed {
        format: String,
        details: String,
    },

    #[error("Dimensi citra melanggar kebijakan dekompresi aman: {width}x{height}")]
    DecompressionBomb {
        width: u32,
        height: u32,
    },

    #[error("Kesalahan keamanan pada codec: {0}")]
    Security(#[from] SecurityError),

    #[error("Kesalahan alokasi memori pada codec: {0}")]
    Memory(#[from] MemoryError),

    #[error("Kesalahan core grafis: {0}")]
    Core(#[from] GraphicsError),
}

pub type CodecResult<T> = Result<T, CodecError>;
