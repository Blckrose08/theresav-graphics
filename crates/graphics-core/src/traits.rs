use crate::buffer::PixelBuffer;
use crate::error::GraphicsResult;

/// Trait dasar untuk operasi manipulasi gambar (akan diimplementasikan oleh crate graphics-image)
pub trait ImageOperation {
    fn apply(&self, buffer: &mut PixelBuffer) -> GraphicsResult<()>;
}

/// Trait dasar untuk renderer 2D Canvas (akan diimplementasikan oleh crate graphics-renderer & graphics-canvas)
pub trait CanvasRenderer {
    fn clear(&mut self, color: [u8; 4]) -> GraphicsResult<()>;
}
