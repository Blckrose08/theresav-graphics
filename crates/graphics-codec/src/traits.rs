use graphics_core::{EngineContext, PixelBuffer};
use graphics_security::SecurityLimits;
use crate::error::CodecResult;
use crate::metadata::ImageMetadata;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EncodeOptions {
    pub quality: u8,
    pub speed: u8,
    pub lossless: bool,
}

impl Default for EncodeOptions {
    fn default() -> Self {
        Self {
            quality: 85,
            speed: 5,
            lossless: false,
        }
    }
}

pub trait ImageDecoder {
    fn decode(&self, data: &[u8], context: &EngineContext) -> CodecResult<(PixelBuffer, ImageMetadata)>;
    fn read_metadata(&self, data: &[u8], limits: &SecurityLimits) -> CodecResult<ImageMetadata>;
}

pub trait ImageEncoder {
    fn encode(&self, buffer: &PixelBuffer, options: &EncodeOptions) -> CodecResult<Vec<u8>>;
}
