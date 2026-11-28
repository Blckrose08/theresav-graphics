#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PixelFormat {
    /// 4 channels: Red, Green, Blue, Alpha (8-bit unsigned integer per channel)
    Rgba8,
    /// 3 channels: Red, Green, Blue (8-bit unsigned integer per channel)
    Rgb8,
    /// 1 channel: Grayscale luminance (8-bit unsigned integer)
    Gray8,
    /// 2 channels: Grayscale luminance, Alpha (8-bit unsigned integer per channel)
    GrayAlpha8,
    /// 4 channels: Red, Green, Blue, Alpha (16-bit unsigned integer per channel)
    Rgba16,
    /// 4 channels: Red, Green, Blue, Alpha (32-bit float per channel)
    RgbaF32,
}

impl PixelFormat {
    #[inline]
    pub fn bytes_per_pixel(&self) -> usize {
        match self {
            PixelFormat::Rgba8 => 4,
            PixelFormat::Rgb8 => 3,
            PixelFormat::Gray8 => 1,
            PixelFormat::GrayAlpha8 => 2,
            PixelFormat::Rgba16 => 8,
            PixelFormat::RgbaF32 => 16,
        }
    }

    #[inline]
    pub fn channels(&self) -> usize {
        match self {
            PixelFormat::Rgba8 => 4,
            PixelFormat::Rgb8 => 3,
            PixelFormat::Gray8 => 1,
            PixelFormat::GrayAlpha8 => 2,
            PixelFormat::Rgba16 => 4,
            PixelFormat::RgbaF32 => 4,
        }
    }

    #[inline]
    pub fn has_alpha(&self) -> bool {
        match self {
            PixelFormat::Rgba8 | PixelFormat::GrayAlpha8 | PixelFormat::Rgba16 | PixelFormat::RgbaF32 => true,
            PixelFormat::Rgb8 | PixelFormat::Gray8 => false,
        }
    }
}
