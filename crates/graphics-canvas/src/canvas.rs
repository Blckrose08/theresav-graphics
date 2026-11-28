use std::fs;
use std::path::Path;
use std::sync::Arc;
use graphics_codec::{EncodeOptions, ImageFormat, UnifiedEncoder};
use graphics_core::{EngineContext, PixelBuffer, PixelFormat};
use graphics_font::{global_font_manager, FontManager};
use graphics_renderer::Path2D;
use graphics_security::SecurityValidator;
use crate::context2d::CanvasRenderingContext2D;
use crate::error::CanvasResult;
use crate::state::CanvasStateStack;

pub struct Canvas {
    width: u32,
    height: u32,
    buffer: PixelBuffer,
    context: EngineContext,
    font_manager: Arc<FontManager>,
    states: CanvasStateStack,
    current_path: Path2D,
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
            font_manager: Arc::new(global_font_manager().clone()),
            states: CanvasStateStack::new(),
            current_path: Path2D::new(),
        })
    }

    pub fn with_font_manager(
        width: u32,
        height: u32,
        context: EngineContext,
        font_manager: Arc<FontManager>,
    ) -> CanvasResult<Self> {
        context.security_limits().validate_dimensions(width, height)?;
        let buffer = PixelBuffer::new(width, height, PixelFormat::Rgba8, context.memory_manager())?;
        Ok(Self {
            width,
            height,
            buffer,
            context,
            font_manager,
            states: CanvasStateStack::new(),
            current_path: Path2D::new(),
        })
    }

    pub fn width(&self) -> u32 {
        self.width
    }

    pub fn height(&self) -> u32 {
        self.height
    }

    pub fn font_manager(&self) -> &Arc<FontManager> {
        &self.font_manager
    }

    pub fn get_context_2d(&mut self) -> CanvasRenderingContext2D<'_> {
        CanvasRenderingContext2D::new(
            &mut self.buffer,
            &mut self.states,
            &mut self.current_path,
            Arc::clone(&self.font_manager),
        )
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
