use crate::format::ImageFormat;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImageMetadata {
    pub width: u32,
    pub height: u32,
    pub format: ImageFormat,
    pub has_alpha: bool,
    pub channels: u8,
    pub bit_depth: u8,
    pub orientation: Option<u16>,
    pub icc_profile: Option<Vec<u8>>,
    pub animation_frames: Option<u32>,
}

impl ImageMetadata {
    pub fn new(width: u32, height: u32, format: ImageFormat) -> Self {
        Self {
            width,
            height,
            format,
            has_alpha: true,
            channels: 4,
            bit_depth: 8,
            orientation: None,
            icc_profile: None,
            animation_frames: None,
        }
    }
}
