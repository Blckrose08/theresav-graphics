use crate::buffer::PixelBuffer;
use crate::error::GraphicsResult;

pub trait ImageOperation {
    fn apply(&self, buffer: &mut PixelBuffer) -> GraphicsResult<()>;
}

pub trait CanvasRenderer {
    fn clear(&mut self, color: [u8; 4]) -> GraphicsResult<()>;
}
