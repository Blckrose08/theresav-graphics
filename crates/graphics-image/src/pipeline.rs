use std::fs;
use std::path::Path;
use graphics_codec::{EncodeOptions, ImageFormat, UnifiedDecoder, UnifiedEncoder};
use graphics_core::{EngineContext, PixelBuffer, PixelFormat};
use graphics_security::SecurityValidator;

use crate::color_ops::ColorOps;
use crate::composite::{BlendMode, ImageCompositor};
use crate::error::ImageResult;
use crate::filter::ImageFilter;
use crate::geometry::ImageGeometry;
use crate::resize::{ImageResizer, ResizeFilter};

pub struct Image {
    buffer: PixelBuffer,
    context: EngineContext,
}

impl Image {
    pub fn new(width: u32, height: u32, context: EngineContext) -> ImageResult<Self> {
        let buffer = PixelBuffer::new(width, height, PixelFormat::Rgba8, context.memory_manager())?;
        Ok(Self { buffer, context })
    }

    pub fn from_buffer(buffer: PixelBuffer, context: EngineContext) -> Self {
        Self { buffer, context }
    }

    pub fn open(path: impl AsRef<Path>, context: EngineContext) -> ImageResult<Self> {
        let path_ref = path.as_ref();
        SecurityValidator::validate_path(path_ref, context.security_limits(), false)?;

        let bytes = fs::read(path_ref)?;
        Self::from_bytes(&bytes, context)
    }

    pub fn from_bytes(data: &[u8], context: EngineContext) -> ImageResult<Self> {
        let (buffer, _meta) = UnifiedDecoder::decode(data, &context)?;
        Ok(Self { buffer, context })
    }

    pub fn resize(self, width: u32, height: u32, filter: ResizeFilter) -> ImageResult<Self> {
        let new_buf = ImageResizer::resize(&self.buffer, width, height, filter, self.context.memory_manager())?;
        Ok(Self {
            buffer: new_buf,
            context: self.context,
        })
    }

    pub fn crop(self, x: u32, y: u32, width: u32, height: u32) -> ImageResult<Self> {
        let new_buf = ImageGeometry::crop(&self.buffer, x, y, width, height, self.context.memory_manager())?;
        Ok(Self {
            buffer: new_buf,
            context: self.context,
        })
    }

    pub fn flip(&mut self) -> &mut Self {
        ImageGeometry::flip(&mut self.buffer);
        self
    }

    pub fn flop(&mut self) -> &mut Self {
        ImageGeometry::flop(&mut self.buffer);
        self
    }

    pub fn rotate90(self) -> ImageResult<Self> {
        let new_buf = ImageGeometry::rotate90(&self.buffer, self.context.memory_manager())?;
        Ok(Self {
            buffer: new_buf,
            context: self.context,
        })
    }

    pub fn rotate180(self) -> ImageResult<Self> {
        let new_buf = ImageGeometry::rotate180(&self.buffer, self.context.memory_manager())?;
        Ok(Self {
            buffer: new_buf,
            context: self.context,
        })
    }

    pub fn rotate270(self) -> ImageResult<Self> {
        let new_buf = ImageGeometry::rotate270(&self.buffer, self.context.memory_manager())?;
        Ok(Self {
            buffer: new_buf,
            context: self.context,
        })
    }

    pub fn grayscale(&mut self) -> &mut Self {
        ColorOps::grayscale(&mut self.buffer);
        self
    }

    pub fn greyscale(&mut self) -> &mut Self {
        self.grayscale()
    }

    pub fn invert(&mut self) -> &mut Self {
        ColorOps::invert(&mut self.buffer);
        self
    }

    pub fn brightness(&mut self, factor: f32) -> &mut Self {
        ColorOps::brightness(&mut self.buffer, factor);
        self
    }

    pub fn contrast(&mut self, factor: f32) -> &mut Self {
        ColorOps::contrast(&mut self.buffer, factor);
        self
    }

    pub fn gamma(&mut self, factor: f32) -> &mut Self {
        ColorOps::gamma(&mut self.buffer, factor);
        self
    }

    pub fn tint(&mut self, r: u8, g: u8, b: u8) -> &mut Self {
        ColorOps::tint(&mut self.buffer, r, g, b);
        self
    }

    pub fn opacity(&mut self, factor: f32) -> &mut Self {
        ColorOps::opacity(&mut self.buffer, factor);
        self
    }

    pub fn pixelate(&mut self, size: u32) -> &mut Self {
        ColorOps::pixelate(&mut self.buffer, size);
        self
    }

    pub fn posterize(&mut self, levels: u8) -> &mut Self {
        ColorOps::posterize(&mut self.buffer, levels);
        self
    }

    pub fn blur(self, sigma: f32) -> ImageResult<Self> {
        let new_buf = ImageFilter::blur(&self.buffer, sigma, self.context.memory_manager())?;
        Ok(Self {
            buffer: new_buf,
            context: self.context,
        })
    }

    pub fn sharpen(self, sigma: f32, amount: f32) -> ImageResult<Self> {
        let new_buf = ImageFilter::sharpen(&self.buffer, sigma, amount, self.context.memory_manager())?;
        Ok(Self {
            buffer: new_buf,
            context: self.context,
        })
    }

    pub fn composite(
        &mut self,
        overlay: &PixelBuffer,
        x: i32,
        y: i32,
        mode: BlendMode,
        opacity: f32,
    ) -> &mut Self {
        ImageCompositor::composite(&mut self.buffer, overlay, x, y, mode, opacity);
        self
    }

    pub fn to_buffer(&self, format: ImageFormat, options: Option<&EncodeOptions>) -> ImageResult<Vec<u8>> {
        let default_opts = EncodeOptions::default();
        let opts = options.unwrap_or(&default_opts);
        let encoded = UnifiedEncoder::encode(&self.buffer, format, opts)?;
        Ok(encoded)
    }

    pub fn to_file(
        &self,
        path: impl AsRef<Path>,
        format: ImageFormat,
        options: Option<&EncodeOptions>,
    ) -> ImageResult<()> {
        let path_ref = path.as_ref();
        SecurityValidator::validate_path(path_ref, self.context.security_limits(), true)?;

        let bytes = self.to_buffer(format, options)?;
        fs::write(path_ref, bytes)?;
        Ok(())
    }

    pub fn buffer(&self) -> &PixelBuffer {
        &self.buffer
    }

    pub fn buffer_mut(&mut self) -> &mut PixelBuffer {
        &mut self.buffer
    }

    pub fn width(&self) -> u32 {
        self.buffer.width()
    }

    pub fn height(&self) -> u32 {
        self.buffer.height()
    }

    pub fn context(&self) -> &EngineContext {
        &self.context
    }
}
