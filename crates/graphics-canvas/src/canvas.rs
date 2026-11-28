use std::fs;
use std::path::Path;
use graphics_codec::{EncodeOptions, ImageFormat, UnifiedEncoder};
use graphics_core::{EngineContext, PixelBuffer, PixelFormat};
use graphics_security::SecurityValidator;
use crate::context2d::CanvasRenderingContext2D;
use crate::error::CanvasResult;

pub struct Canvas {
    width: u32,
    height: u32,
    buffer: PixelBuffer,
    context: EngineContext,
}

impl Canvas {
    pub fn new(width: u32, height: u32, context: EngineContext) -> CanvasResult<Self> {
        context.security_limits().validate_dimensions(width, height)?;
        let buffer = PixelBuffer::new(width, height, PixelFormat::Rgba8, context.memory_manager())?;
        Ok(Self {
            width,
            height,
            buffer,
            context,
        })
    }

    pub fn width(&self) -> u32 {
        self.width
    }

    pub fn height(&self) -> u32 {
        self.height
    }

    pub fn get_context_2d(&mut self) -> CanvasRenderingContext2D<'_> {
        CanvasRenderingContext2D::new(&mut self.buffer)
    }

    pub fn buffer(&self) -> &PixelBuffer {
        &self.buffer
    }

    pub fn buffer_mut(&mut self) -> &mut PixelBuffer {
        &mut self.buffer
    }

    pub fn to_buffer(&self, format: ImageFormat, options: Option<&EncodeOptions>) -> CanvasResult<Vec<u8>> {
        let default_opts = EncodeOptions::default();
        let opts = options.unwrap_or(&default_opts);
        let bytes = UnifiedEncoder::encode(&self.buffer, format, opts)?;
        Ok(bytes)
    }

    pub fn to_file(
        &self,
        path: impl AsRef<Path>,
        format: ImageFormat,
        options: Option<&EncodeOptions>,
    ) -> CanvasResult<()> {
        let path_ref = path.as_ref();
        SecurityValidator::validate_path(path_ref, self.context.security_limits(), true)?;

        let bytes = self.to_buffer(format, options)?;
        fs::write(path_ref, bytes)?;
        Ok(())
    }
}
