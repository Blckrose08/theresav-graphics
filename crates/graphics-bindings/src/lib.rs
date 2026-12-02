use napi::bindgen_prelude::*;
use napi_derive::napi;

use graphics_core::{EngineContext, PixelBuffer};
use graphics_security::SecurityProfile;
use graphics_codec::{EncodeOptions, ImageFormat, UnifiedEncoder};
use graphics_image::{BlendMode, Image, ResizeFilter};
use graphics_canvas::{Canvas, CanvasGradient, CanvasStyle};
use graphics_svg::{SvgParser, SvgRenderer};
use graphics_layers::LayerStack;
use graphics_animation::{AnimatedGif, AnimationFrame};

#[napi]
pub struct NativeEngineContext {
    pub(crate) inner: EngineContext,
}

#[napi]
impl NativeEngineContext {
    #[napi(constructor)]
    pub fn new(profile_str: Option<String>, memory_limit: Option<i64>) -> Self {
        let profile = match profile_str.as_deref() {
            Some("strict") => SecurityProfile::Strict,
            Some("hardened") => SecurityProfile::Hardened,
            _ => SecurityProfile::Standard,
        };

        let mem = memory_limit.map(|m| m.max(0) as u64);
        Self {
            inner: EngineContext::new(profile, mem),
        }
    }
}

#[napi]
pub struct NativeImage {
    pub(crate) inner: Image,
}

#[napi]
impl NativeImage {
    #[napi(factory)]
    pub fn open(path: String, ctx: Option<&NativeEngineContext>) -> Result<Self> {
        let context = ctx.map(|c| c.inner.clone()).unwrap_or_default();
        let img = Image::open(&path, context)
            .map_err(|e| Error::new(Status::GenericFailure, e.to_string()))?;
        Ok(Self { inner: img })
    }

    #[napi(factory)]
    pub fn from_buffer(buf: Buffer, ctx: Option<&NativeEngineContext>) -> Result<Self> {
        let context = ctx.map(|c| c.inner.clone()).unwrap_or_default();
        let bytes: &[u8] = buf.as_ref();
        let img = Image::from_bytes(bytes, context)
            .map_err(|e| Error::new(Status::GenericFailure, e.to_string()))?;
        Ok(Self { inner: img })
    }

    #[napi(factory)]
    pub fn create(width: u32, height: u32, ctx: Option<&NativeEngineContext>) -> Result<Self> {
        let context = ctx.map(|c| c.inner.clone()).unwrap_or_default();
        let img = Image::new(width, height, context)
            .map_err(|e| Error::new(Status::GenericFailure, e.to_string()))?;
        Ok(Self { inner: img })
    }

    #[napi]
    pub fn width(&self) -> u32 {
        self.inner.width()
    }

    #[napi]
    pub fn height(&self) -> u32 {
        self.inner.height()
    }

    #[napi]
    pub fn resize(&mut self, width: u32, height: u32, filter: Option<String>) -> Result<()> {
        let resize_filter = match filter.as_deref() {
            Some("nearest") => ResizeFilter::Nearest,
            Some("lanczos3") => ResizeFilter::Lanczos3,
            _ => ResizeFilter::Bilinear,
        };

        let dummy_ctx = self.inner.context().clone();
        let taken = std::mem::replace(&mut self.inner, Image::new(1, 1, dummy_ctx).unwrap());
        let resized = taken.resize(width, height, resize_filter)
            .map_err(|e| Error::new(Status::GenericFailure, e.to_string()))?;
        self.inner = resized;
        Ok(())
    }

    #[napi]
    pub fn crop(&mut self, x: u32, y: u32, width: u32, height: u32) -> Result<()> {
        let dummy_ctx = self.inner.context().clone();
        let taken = std::mem::replace(&mut self.inner, Image::new(1, 1, dummy_ctx).unwrap());
        let cropped = taken.crop(x, y, width, height)
            .map_err(|e| Error::new(Status::GenericFailure, e.to_string()))?;
        self.inner = cropped;
        Ok(())
    }

    #[napi]
    pub fn flip(&mut self) {
        self.inner.flip();
    }

    #[napi]
    pub fn flop(&mut self) {
        self.inner.flop();
    }

    #[napi]
    pub fn rotate90(&mut self) -> Result<()> {
        let dummy_ctx = self.inner.context().clone();
        let taken = std::mem::replace(&mut self.inner, Image::new(1, 1, dummy_ctx).unwrap());
        let rotated = taken.rotate90().map_err(|e| Error::new(Status::GenericFailure, e.to_string()))?;
        self.inner = rotated;
        Ok(())
    }

    #[napi]
    pub fn grayscale(&mut self) {
        self.inner.grayscale();
    }

    #[napi]
    pub fn invert(&mut self) {
        self.inner.invert();
    }

    #[napi]
    pub fn brightness(&mut self, factor: f64) {
        self.inner.brightness(factor as f32);
    }

    #[napi]
    pub fn contrast(&mut self, factor: f64) {
        self.inner.contrast(factor as f32);
    }

    #[napi]
    pub fn gamma(&mut self, factor: f64) {
        self.inner.gamma(factor as f32);
    }

    #[napi]
    pub fn blur(&mut self, sigma: f64) -> Result<()> {
        let dummy_ctx = self.inner.context().clone();
        let taken = std::mem::replace(&mut self.inner, Image::new(1, 1, dummy_ctx).unwrap());
        let blurred = taken.blur(sigma as f32)
            .map_err(|e| Error::new(Status::GenericFailure, e.to_string()))?;
        self.inner = blurred;
        Ok(())
    }

    #[napi]
    pub fn sharpen(&mut self, sigma: f64, amount: f64) -> Result<()> {
        let dummy_ctx = self.inner.context().clone();
        let taken = std::mem::replace(&mut self.inner, Image::new(1, 1, dummy_ctx).unwrap());
        let sharpened = taken.sharpen(sigma as f32, amount as f32)
            .map_err(|e| Error::new(Status::GenericFailure, e.to_string()))?;
        self.inner = sharpened;
        Ok(())
    }

    #[napi]
    pub fn composite(&mut self, overlay: &NativeImage, x: i32, y: i32, opacity: Option<f64>) -> Result<()> {
        let op = opacity.unwrap_or(1.0) as f32;
        self.inner.composite(overlay.inner.buffer(), x, y, BlendMode::Normal, op);
        Ok(())
    }

    #[napi]
    pub fn clone_image(&self) -> Result<NativeImage> {
        let cloned_buf = self.inner.buffer().clone_in(self.inner.context().memory_manager())
            .map_err(|e| Error::new(Status::GenericFailure, e.to_string()))?;
        let cloned_img = Image::from_buffer(cloned_buf, self.inner.context().clone());
        Ok(NativeImage { inner: cloned_img })
    }

    #[napi]
    pub fn to_buffer(&self, format: String, quality: Option<u32>) -> Result<Buffer> {
        let fmt = ImageFormat::from_extension(&format)
            .or_else(|| ImageFormat::from_mime(&format))
            .unwrap_or(ImageFormat::Png);

        let options = EncodeOptions {
            quality: quality.unwrap_or(85).clamp(1, 100) as u8,
            speed: 5,
            lossless: false,
        };

        let bytes = self.inner.to_buffer(fmt, Some(&options))
            .map_err(|e| Error::new(Status::GenericFailure, e.to_string()))?;

        Ok(Buffer::from(bytes))
    }

    #[napi]
    pub fn to_file(&self, path: String, format: String, quality: Option<u32>) -> Result<()> {
        let fmt = ImageFormat::from_extension(&format)
            .or_else(|| ImageFormat::from_mime(&format))
            .unwrap_or(ImageFormat::Png);

        let options = EncodeOptions {
            quality: quality.unwrap_or(85).clamp(1, 100) as u8,
            speed: 5,
            lossless: false,
        };

        self.inner.to_file(&path, fmt, Some(&options))
            .map_err(|e| Error::new(Status::GenericFailure, e.to_string()))?;

        Ok(())
    }
}

#[napi]
pub struct NativeCanvasGradient {
    pub(crate) inner: CanvasGradient,
}

#[napi]
impl NativeCanvasGradient {
    #[napi]
    pub fn add_color_stop(&mut self, offset: f64, color: String) -> Result<()> {
        let parsed = CanvasStyle::parse_color(&color)
            .map_err(|e| Error::new(Status::GenericFailure, e.to_string()))?;
        self.inner.add_color_stop(offset, parsed);
        Ok(())
    }
}

#[napi(object)]
pub struct NativeImageData {
    pub width: u32,
    pub height: u32,
    pub data: Buffer,
}

#[napi(object)]
pub struct NativeTextMetrics {
    pub width: f64,
    pub actual_bounding_box_left: f64,
    pub actual_bounding_box_right: f64,
    pub actual_bounding_box_ascent: f64,
    pub actual_bounding_box_descent: f64,
    pub em_height_ascent: f64,
    pub em_height_descent: f64,
    pub font_bounding_box_ascent: f64,
    pub font_bounding_box_descent: f64,
}

#[napi]
pub struct NativeCanvas {
    inner: Canvas,
}

#[napi]
impl NativeCanvas {
    #[napi(factory)]
    pub fn create(width: u32, height: u32, ctx: Option<&NativeEngineContext>) -> Result<Self> {
        let context = ctx.map(|c| c.inner.clone()).unwrap_or_default();
        let canvas = Canvas::new(width, height, context)
            .map_err(|e| Error::new(Status::GenericFailure, e.to_string()))?;
        Ok(Self { inner: canvas })
    }

    #[napi]
    pub fn width(&self) -> u32 {
        self.inner.width()
    }

    #[napi]
    pub fn height(&self) -> u32 {
        self.inner.height()
    }

    #[napi]
    pub fn save(&mut self) {
        self.inner.get_context_2d().save();
    }

    #[napi]
    pub fn restore(&mut self) -> Result<()> {
        self.inner.get_context_2d().restore()
            .map_err(|e| Error::new(Status::GenericFailure, e.to_string()))
    }

    #[napi]
    pub fn translate(&mut self, tx: f64, ty: f64) -> Result<()> {
        self.inner.get_context_2d().translate(tx, ty)
            .map_err(|e| Error::new(Status::GenericFailure, e.to_string()))
    }

    #[napi]
    pub fn scale(&mut self, sx: f64, sy: f64) -> Result<()> {
        self.inner.get_context_2d().scale(sx, sy)
            .map_err(|e| Error::new(Status::GenericFailure, e.to_string()))
    }

    #[napi]
    pub fn rotate(&mut self, angle: f64) -> Result<()> {
        self.inner.get_context_2d().rotate(angle)
            .map_err(|e| Error::new(Status::GenericFailure, e.to_string()))
    }

    #[napi]
    pub fn set_transform(&mut self, a: f64, b: f64, c: f64, d: f64, e: f64, f: f64) -> Result<()> {
        self.inner.get_context_2d().set_transform(a, b, c, d, e, f)
            .map_err(|e| Error::new(Status::GenericFailure, e.to_string()))
    }

    #[napi]
    pub fn transform(&mut self, a: f64, b: f64, c: f64, d: f64, e: f64, f: f64) -> Result<()> {
        self.inner.get_context_2d().transform(a, b, c, d, e, f)
            .map_err(|e| Error::new(Status::GenericFailure, e.to_string()))
    }

    #[napi]
    pub fn reset_transform(&mut self) {
        self.inner.get_context_2d().reset_transform();
    }

    #[napi]
    pub fn clip(&mut self) {
        self.inner.get_context_2d().clip();
    }

    #[napi]
    pub fn set_line_cap(&mut self, cap: String) {
        self.inner.get_context_2d().set_line_cap_str(&cap);
    }

    #[napi]
    pub fn set_line_join(&mut self, join: String) {
        self.inner.get_context_2d().set_line_join_str(&join);
    }

    #[napi]
    pub fn set_miter_limit(&mut self, limit: f64) {
        self.inner.get_context_2d().set_miter_limit(limit);
    }

    #[napi]
    pub fn set_global_composite_operation(&mut self, op: String) {
        self.inner.get_context_2d().set_global_composite_operation(&op);
    }

    #[napi]
    pub fn set_shadow_color(&mut self, color: String) -> Result<()> {
        self.inner.get_context_2d().set_shadow_color(&color)
            .map_err(|e| Error::new(Status::GenericFailure, e.to_string()))
    }

    #[napi]
    pub fn set_shadow_blur(&mut self, blur: f64) {
        self.inner.get_context_2d().set_shadow_blur(blur);
    }

    #[napi]
    pub fn set_shadow_offset_x(&mut self, ox: f64) {
        self.inner.get_context_2d().set_shadow_offset_x(ox);
    }

    #[napi]
    pub fn set_shadow_offset_y(&mut self, oy: f64) {
        self.inner.get_context_2d().set_shadow_offset_y(oy);
    }

    #[napi]
    pub fn round_rect(
        &mut self,
        x: f64,
        y: f64,
        w: f64,
        h: f64,
        rtl: f64,
        rtr: f64,
        rbr: f64,
        rbl: f64,
    ) -> Result<()> {
        self.inner.get_context_2d().round_rect(x, y, w, h, rtl, rtr, rbr, rbl)
            .map_err(|e| Error::new(Status::GenericFailure, e.to_string()))
    }

    #[napi]
    pub fn ellipse(
        &mut self,
        cx: f64,
        cy: f64,
        rx: f64,
        ry: f64,
        rotation: f64,
        start_angle: f64,
        end_angle: f64,
        anticlockwise: bool,
    ) -> Result<()> {
        self.inner.get_context_2d().ellipse(cx, cy, rx, ry, rotation, start_angle, end_angle, anticlockwise)
            .map_err(|e| Error::new(Status::GenericFailure, e.to_string()))
    }

    #[napi]
    pub fn get_image_data(&mut self, sx: i32, sy: i32, sw: u32, sh: u32) -> Result<NativeImageData> {
        let raw = self.inner.get_context_2d().get_image_data(sx, sy, sw, sh)
            .map_err(|e| Error::new(Status::GenericFailure, e.to_string()))?;

        Ok(NativeImageData {
            width: sw,
            height: sh,
            data: Buffer::from(raw),
        })
    }

    #[napi]
    pub fn put_image_data(&mut self, data: Buffer, dx: i32, dy: i32, dw: u32, dh: u32) -> Result<()> {
        self.inner.get_context_2d().put_image_data(data.as_ref(), dx, dy, dw, dh)
            .map_err(|e| Error::new(Status::GenericFailure, e.to_string()))
    }

    #[napi]
    pub fn fill_rect(&mut self, x: f64, y: f64, w: f64, h: f64) -> Result<()> {
        self.inner.get_context_2d().fill_rect(x, y, w, h)
            .map_err(|e| Error::new(Status::GenericFailure, e.to_string()))
    }

    #[napi]
    pub fn stroke_rect(&mut self, x: f64, y: f64, w: f64, h: f64) -> Result<()> {
        self.inner.get_context_2d().stroke_rect(x, y, w, h)
            .map_err(|e| Error::new(Status::GenericFailure, e.to_string()))
    }

    #[napi]
    pub fn clear_rect(&mut self, x: f64, y: f64, w: f64, h: f64) {
        self.inner.get_context_2d().clear_rect(x, y, w, h);
    }

    #[napi]
    pub fn set_fill_style(&mut self, color: String) -> Result<()> {
        self.inner.get_context_2d().set_fill_color_str(&color)
            .map_err(|e| Error::new(Status::GenericFailure, e.to_string()))
    }

    #[napi]
    pub fn set_stroke_style(&mut self, color: String) -> Result<()> {
        self.inner.get_context_2d().set_stroke_color_str(&color)
            .map_err(|e| Error::new(Status::GenericFailure, e.to_string()))
    }

    #[napi]
    pub fn set_line_width(&mut self, width: f64) {
        self.inner.get_context_2d().set_line_width(width);
    }

    #[napi]
    pub fn set_global_alpha(&mut self, alpha: f64) {
        self.inner.get_context_2d().set_global_alpha(alpha as f32);
    }

    #[napi]
    pub fn begin_path(&mut self) {
        self.inner.get_context_2d().begin_path();
    }

    #[napi]
    pub fn close_path(&mut self) {
        self.inner.get_context_2d().close_path();
    }

    #[napi]
    pub fn move_to(&mut self, x: f64, y: f64) -> Result<()> {
        self.inner.get_context_2d().move_to(x, y)
            .map_err(|e| Error::new(Status::GenericFailure, e.to_string()))
    }

    #[napi]
    pub fn line_to(&mut self, x: f64, y: f64) -> Result<()> {
        self.inner.get_context_2d().line_to(x, y)
            .map_err(|e| Error::new(Status::GenericFailure, e.to_string()))
    }

    #[napi]
    pub fn bezier_curve_to(&mut self, c1x: f64, c1y: f64, c2x: f64, c2y: f64, x: f64, y: f64) -> Result<()> {
        self.inner.get_context_2d().bezier_curve_to(c1x, c1y, c2x, c2y, x, y)
            .map_err(|e| Error::new(Status::GenericFailure, e.to_string()))
    }

    #[napi]
    pub fn quadratic_curve_to(&mut self, cx: f64, cy: f64, x: f64, y: f64) -> Result<()> {
        self.inner.get_context_2d().quadratic_curve_to(cx, cy, x, y)
            .map_err(|e| Error::new(Status::GenericFailure, e.to_string()))
    }

    #[napi]
    pub fn rect(&mut self, x: f64, y: f64, w: f64, h: f64) -> Result<()> {
        self.inner.get_context_2d().rect(x, y, w, h)
            .map_err(|e| Error::new(Status::GenericFailure, e.to_string()))
    }

    #[napi]
    pub fn create_linear_gradient(&self, x0: f64, y0: f64, x1: f64, y1: f64) -> NativeCanvasGradient {
        NativeCanvasGradient {
            inner: CanvasGradient::Linear {
                x0,
                y0,
                x1,
                y1,
                stops: Vec::new(),
            },
        }
    }

    #[napi]
    pub fn create_radial_gradient(&self, x0: f64, y0: f64, r0: f64, x1: f64, y1: f64, r1: f64) -> NativeCanvasGradient {
        NativeCanvasGradient {
            inner: CanvasGradient::Radial {
                x0,
                y0,
                r0,
                x1,
                y1,
                r1,
                stops: Vec::new(),
            },
        }
    }

    #[napi]
    pub fn set_fill_gradient(&mut self, gradient: &NativeCanvasGradient) {
        self.inner.get_context_2d().set_fill_style(CanvasStyle::Gradient(gradient.inner.clone()));
    }

    #[napi]
    pub fn set_stroke_gradient(&mut self, gradient: &NativeCanvasGradient) {
        self.inner.get_context_2d().set_stroke_style(CanvasStyle::Gradient(gradient.inner.clone()));
    }

    #[napi]
    pub fn arc(&mut self, cx: f64, cy: f64, radius: f64, start_angle: f64, end_angle: f64, anticlockwise: bool) -> Result<()> {
        self.inner.get_context_2d().arc(cx, cy, radius, start_angle, end_angle, anticlockwise)
            .map_err(|e| Error::new(Status::GenericFailure, e.to_string()))
    }

    #[napi]
    pub fn arc_to(&mut self, x1: f64, y1: f64, x2: f64, y2: f64, radius: f64) -> Result<()> {
        self.inner.get_context_2d().arc_to(x1, y1, x2, y2, radius)
            .map_err(|e| Error::new(Status::GenericFailure, e.to_string()))
    }

    #[napi]
    pub fn fill(&mut self) -> Result<()> {
        self.inner.get_context_2d().fill()
            .map_err(|e| Error::new(Status::GenericFailure, e.to_string()))
    }

    #[napi]
    pub fn stroke(&mut self) -> Result<()> {
        self.inner.get_context_2d().stroke()
            .map_err(|e| Error::new(Status::GenericFailure, e.to_string()))
    }

    #[napi]
    pub fn draw_image(
        &mut self,
        image: &NativeImage,
        sx: f64,
        sy: f64,
        sw: f64,
        sh: f64,
        dx: f64,
        dy: f64,
        dw: f64,
        dh: f64,
    ) -> Result<()> {
        self.inner.get_context_2d().draw_image(
            image.inner.buffer(),
            sx, sy, sw, sh,
            dx, dy, dw, dh,
        ).map_err(|e| Error::new(Status::GenericFailure, e.to_string()))
    }

    #[napi]
    pub fn draw_canvas(
        &mut self,
        canvas: &NativeCanvas,
        sx: f64,
        sy: f64,
        sw: f64,
        sh: f64,
        dx: f64,
        dy: f64,
        dw: f64,
        dh: f64,
    ) -> Result<()> {
        self.inner.get_context_2d().draw_image(
            canvas.inner.buffer(),
            sx, sy, sw, sh,
            dx, dy, dw, dh,
        ).map_err(|e| Error::new(Status::GenericFailure, e.to_string()))
    }

    #[napi]
    pub fn set_text_align(&mut self, align: String) {
        self.inner.get_context_2d().set_text_align_str(&align);
    }

    #[napi]
    pub fn set_text_baseline(&mut self, baseline: String) {
        self.inner.get_context_2d().set_text_baseline_str(&baseline);
    }

    #[napi]
    pub fn measure_text(&mut self, text: String) -> Result<NativeTextMetrics> {
        let metrics = self.inner.get_context_2d().measure_text(&text)
            .map_err(|e| Error::new(Status::GenericFailure, e.to_string()))?;

        Ok(NativeTextMetrics {
            width: metrics.width,
            actual_bounding_box_left: 0.0,
            actual_bounding_box_right: metrics.width,
            actual_bounding_box_ascent: metrics.ascent,
            actual_bounding_box_descent: metrics.descent,
            em_height_ascent: metrics.ascent,
            em_height_descent: metrics.descent,
            font_bounding_box_ascent: metrics.ascent,
            font_bounding_box_descent: metrics.descent,
        })
    }

    #[napi]
    pub fn set_font(&mut self, font: String) {
        self.inner.get_context_2d().set_font(&font);
    }

    #[napi]
    pub fn fill_text(&mut self, text: String, x: f64, y: f64) -> Result<()> {
        self.inner.get_context_2d().fill_text(&text, x, y)
            .map_err(|e| Error::new(Status::GenericFailure, e.to_string()))
    }

    #[napi]
    pub fn to_buffer(&self, format: String, quality: Option<u32>) -> Result<Buffer> {
        let fmt = ImageFormat::from_extension(&format)
            .or_else(|| ImageFormat::from_mime(&format))
            .unwrap_or(ImageFormat::Png);

        let options = EncodeOptions {
            quality: quality.unwrap_or(85).clamp(1, 100) as u8,
            speed: 5,
            lossless: false,
        };

        let bytes = self.inner.to_buffer(fmt, Some(&options))
            .map_err(|e| Error::new(Status::GenericFailure, e.to_string()))?;

        Ok(Buffer::from(bytes))
    }

    #[napi]
    pub fn to_file(&self, path: String, format: String, quality: Option<u32>) -> Result<()> {
        let fmt = ImageFormat::from_extension(&format)
            .or_else(|| ImageFormat::from_mime(&format))
            .unwrap_or(ImageFormat::Png);

        let options = EncodeOptions {
            quality: quality.unwrap_or(85).clamp(1, 100) as u8,
            speed: 5,
            lossless: false,
        };

        self.inner.to_file(&path, fmt, Some(&options))
            .map_err(|e| Error::new(Status::GenericFailure, e.to_string()))?;

        Ok(())
    }
}

#[napi]
pub struct NativeLayerStack {
    inner: LayerStack,
}

#[napi]
impl NativeLayerStack {
    #[napi(factory)]
    pub fn create(width: u32, height: u32, ctx: Option<&NativeEngineContext>) -> Result<Self> {
        let context = ctx.map(|c| c.inner.clone()).unwrap_or_default();
        let stack = LayerStack::new(width, height, context)
            .map_err(|e| Error::new(Status::GenericFailure, e.to_string()))?;
        Ok(Self { inner: stack })
    }

    #[napi]
    pub fn add_image_layer(&mut self, image: &NativeImage, name: String) -> Result<u32> {
        let mem = graphics_memory::MemoryManager::new(512 * 1024 * 1024);
        let cloned_buf = image.inner.buffer().clone_in(&mem)
            .map_err(|e| Error::new(Status::GenericFailure, e.to_string()))?;
        Ok(self.inner.add_layer(cloned_buf, name) as u32)
    }

    #[napi]
    pub fn flatten_to_buffer(&self, format: String) -> Result<Buffer> {
        let flattened = self.inner.flatten()
            .map_err(|e| Error::new(Status::GenericFailure, e.to_string()))?;

        let fmt = ImageFormat::from_extension(&format).unwrap_or(ImageFormat::Png);
        let bytes = UnifiedEncoder::encode(&flattened, fmt, &EncodeOptions::default())
            .map_err(|e| Error::new(Status::GenericFailure, e.to_string()))?;

        Ok(Buffer::from(bytes))
    }
}

#[napi]
pub fn render_svg_to_buffer(svg: String, ctx: Option<&NativeEngineContext>) -> Result<Buffer> {
    let context = ctx.map(|c| c.inner.clone()).unwrap_or_default();
    let doc = SvgParser::parse(&svg, context.security_limits())
        .map_err(|e| Error::new(Status::GenericFailure, e.to_string()))?;

    let buf = SvgRenderer::render(&doc, &context)
        .map_err(|e| Error::new(Status::GenericFailure, e.to_string()))?;

    let png_bytes = UnifiedEncoder::encode(&buf, ImageFormat::Png, &EncodeOptions::default())
        .map_err(|e| Error::new(Status::GenericFailure, e.to_string()))?;

    Ok(Buffer::from(png_bytes))
}

#[napi]
pub fn encode_animated_gif(frames: Vec<Buffer>, delay_ms: u32, width: u32, height: u32) -> Result<Buffer> {
    let memory = graphics_memory::MemoryManager::new(512 * 1024 * 1024);
    let mut anim_frames = Vec::with_capacity(frames.len());

    for f_buf in frames {
        let mut pixel_buf = PixelBuffer::new(width, height, graphics_core::PixelFormat::Rgba8, &memory)
            .map_err(|e| Error::new(Status::GenericFailure, e.to_string()))?;
        pixel_buf.as_mut_slice().copy_from_slice(f_buf.as_ref());
        anim_frames.push(AnimationFrame::new(pixel_buf, delay_ms));
    }

    let gif_bytes = AnimatedGif::encode_frames(&anim_frames)
        .map_err(|e| Error::new(Status::GenericFailure, e.to_string()))?;

    Ok(Buffer::from(gif_bytes))
}

#[napi]
pub fn register_font(data: Buffer, name: Option<String>) -> Result<()> {
    let font_bytes: &[u8] = data.as_ref();
    let font_name = name.unwrap_or_else(|| "CustomFont".to_string());
    graphics_font::global_font_manager()
        .register_from_bytes(font_name, font_bytes)
        .map_err(|e| Error::new(Status::GenericFailure, e.to_string()))
}

#[napi]
pub fn register_font_from_path(path: String, name: Option<String>) -> Result<()> {
    let bytes = std::fs::read(&path)
        .map_err(|e| Error::new(Status::GenericFailure, format!("Failed to read font file: {}", e)))?;
    let font_name = name.unwrap_or_else(|| {
        std::path::Path::new(&path)
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("CustomFont")
            .to_string()
    });
    graphics_font::global_font_manager()
        .register_from_bytes(font_name, &bytes)
        .map_err(|e| Error::new(Status::GenericFailure, e.to_string()))
}
