use graphics_core::PixelBuffer;

#[derive(Debug)]
pub struct AnimationFrame {
    pub buffer: PixelBuffer,
    pub delay_ms: u32,
    pub x: u32,
    pub y: u32,
}

impl AnimationFrame {
    pub fn new(buffer: PixelBuffer, delay_ms: u32) -> Self {
        Self {
            buffer,
            delay_ms,
            x: 0,
            y: 0,
        }
    }

    pub fn with_offset(buffer: PixelBuffer, delay_ms: u32, x: u32, y: u32) -> Self {
        Self {
            buffer,
            delay_ms,
            x,
            y,
        }
    }
}
