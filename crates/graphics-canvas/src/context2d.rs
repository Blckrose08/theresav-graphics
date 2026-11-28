use graphics_core::PixelBuffer;
use graphics_renderer::{Path2D, SoftwareRasterizer, Transform2D};
use crate::error::CanvasResult;
use crate::state::CanvasStateStack;
use crate::style::{CanvasGradient, CanvasStyle};

pub struct CanvasRenderingContext2D<'a> {
    buffer: &'a mut PixelBuffer,
    states: CanvasStateStack,
    current_path: Path2D,
}

impl<'a> CanvasRenderingContext2D<'a> {
    pub fn new(buffer: &'a mut PixelBuffer) -> Self {
        Self {
            buffer,
            states: CanvasStateStack::new(),
            current_path: Path2D::new(),
        }
    }

    // 1. Transform API
    pub fn save(&mut self) {
        self.states.save();
    }

    pub fn restore(&mut self) -> CanvasResult<()> {
        self.states.restore()
    }

    pub fn translate(&mut self, tx: f64, ty: f64) -> CanvasResult<()> {
        let state = self.states.current_mut();
        state.transform = state.transform.translate(tx, ty)?;
        Ok(())
    }

    pub fn scale(&mut self, sx: f64, sy: f64) -> CanvasResult<()> {
        let state = self.states.current_mut();
        state.transform = state.transform.scale(sx, sy)?;
        Ok(())
    }

    pub fn rotate(&mut self, angle_rad: f64) -> CanvasResult<()> {
        let state = self.states.current_mut();
        state.transform = state.transform.rotate(angle_rad)?;
        Ok(())
    }

    pub fn set_transform(&mut self, a: f64, b: f64, c: f64, d: f64, e: f64, f: f64) -> CanvasResult<()> {
        let t = Transform2D::new(a, b, c, d, e, f)?;
        self.states.current_mut().transform = t;
        Ok(())
    }

    pub fn reset_transform(&mut self) {
        self.states.current_mut().transform = Transform2D::identity();
    }

    // 2. Style API
    pub fn set_fill_style(&mut self, style: CanvasStyle) {
        self.states.current_mut().fill_style = style;
    }

    pub fn set_fill_color_str(&mut self, color_str: &str) -> CanvasResult<()> {
        let color = CanvasStyle::parse_color(color_str)?;
        self.set_fill_style(CanvasStyle::Color(color));
        Ok(())
    }

    pub fn set_stroke_style(&mut self, style: CanvasStyle) {
        self.states.current_mut().stroke_style = style;
    }

    pub fn set_stroke_color_str(&mut self, color_str: &str) -> CanvasResult<()> {
        let color = CanvasStyle::parse_color(color_str)?;
        self.set_stroke_style(CanvasStyle::Color(color));
        Ok(())
    }

    pub fn set_line_width(&mut self, width: f64) {
        if width > 0.0 && width.is_finite() {
            self.states.current_mut().line_width = width;
        }
    }

    pub fn set_global_alpha(&mut self, alpha: f32) {
        self.states.current_mut().global_alpha = alpha.clamp(0.0, 1.0);
    }

    // 3. Path API
    pub fn begin_path(&mut self) {
        self.current_path.clear();
    }

    pub fn close_path(&mut self) {
        self.current_path.close_path();
    }

    pub fn move_to(&mut self, x: f64, y: f64) -> CanvasResult<()> {
        self.current_path.move_to(x, y)?;
        Ok(())
    }

    pub fn line_to(&mut self, x: f64, y: f64) -> CanvasResult<()> {
        self.current_path.line_to(x, y)?;
        Ok(())
    }

    pub fn quadratic_curve_to(&mut self, cx: f64, cy: f64, x: f64, y: f64) -> CanvasResult<()> {
        self.current_path.quadratic_curve_to(cx, cy, x, y)?;
        Ok(())
    }

    pub fn bezier_curve_to(
        &mut self,
        c1x: f64,
        c1y: f64,
        c2x: f64,
        c2y: f64,
        x: f64,
        y: f64,
    ) -> CanvasResult<()> {
        self.current_path.bezier_curve_to(c1x, c1y, c2x, c2y, x, y)?;
        Ok(())
    }

    pub fn arc(
        &mut self,
        cx: f64,
        cy: f64,
        radius: f64,
        start_angle: f64,
        end_angle: f64,
        anticlockwise: bool,
    ) -> CanvasResult<()> {
        self.current_path.arc(cx, cy, radius, start_angle, end_angle, anticlockwise)?;
        Ok(())
    }

    pub fn rect(&mut self, x: f64, y: f64, w: f64, h: f64) -> CanvasResult<()> {
        self.current_path.rect(x, y, w, h)?;
        Ok(())
    }

    // 4. Drawing Commands
    pub fn fill_rect(&mut self, x: f64, y: f64, w: f64, h: f64) -> CanvasResult<()> {
        let state = self.states.current();
        let brush = state.fill_style.to_brush();
        SoftwareRasterizer::fill_rect(
            self.buffer,
            x,
            y,
            w,
            h,
            &brush,
            &state.transform,
            state.global_alpha,
        )?;
        Ok(())
    }

    pub fn stroke_rect(&mut self, x: f64, y: f64, w: f64, h: f64) -> CanvasResult<()> {
        let state = self.states.current();
        let brush = state.stroke_style.to_brush();
        SoftwareRasterizer::stroke_rect(
            self.buffer,
            x,
            y,
            w,
            h,
            state.line_width,
            &brush,
            &state.transform,
            state.global_alpha,
        )?;
        Ok(())
    }

    pub fn clear_rect(&mut self, x: f64, y: f64, w: f64, h: f64) {
        let state = self.states.current();
        SoftwareRasterizer::clear_rect(self.buffer, x, y, w, h, &state.transform);
    }

    pub fn fill(&mut self) -> CanvasResult<()> {
        let state = self.states.current();
        let brush = state.fill_style.to_brush();
        SoftwareRasterizer::fill_path(
            self.buffer,
            &self.current_path,
            &brush,
            &state.transform,
            state.global_alpha,
        )?;
        Ok(())
    }

    pub fn stroke(&mut self) -> CanvasResult<()> {
        let state = self.states.current();
        let brush = state.stroke_style.to_brush();
        SoftwareRasterizer::stroke_path(
            self.buffer,
            &self.current_path,
            state.line_width,
            state.line_cap,
            state.line_join,
            &brush,
            &state.transform,
            state.global_alpha,
        )?;
        Ok(())
    }

    pub fn draw_image(&mut self, image: &PixelBuffer, dx: f64, dy: f64) -> CanvasResult<()> {
        let state = self.states.current();
        let (tx, ty) = state.transform.transform_point(dx, dy);
        let alpha = state.global_alpha;

        let bw = self.buffer.width() as i32;
        let bh = self.buffer.height() as i32;
        let iw = image.width() as i32;
        let ih = image.height() as i32;

        let start_x = (tx.round() as i32).max(0);
        let end_x = (start_x + iw).min(bw);
        let start_y = (ty.round() as i32).max(0);
        let end_y = (start_y + ih).min(bh);

        for y in start_y..end_y {
            let iy = (y - start_y) as u32;
            let img_row = image.row(iy)?;
            let buf_row = self.buffer.row_mut(y as u32)?;
            let (chunks, _) = buf_row.as_chunks_mut::<4>();

            for x in start_x..end_x {
                let ix = (x - start_x) as usize;
                let i_off = ix * 4;
                let src_a = (img_row[i_off + 3] as f32 / 255.0) * alpha;
                if src_a <= 0.0 {
                    continue;
                }

                let dst_px = &mut chunks[x as usize];
                let dst_a = dst_px[3] as f32 / 255.0;
                let out_a = src_a + dst_a * (1.0 - src_a);

                if out_a > 0.0 {
                    let r = (img_row[i_off] as f32 * src_a + dst_px[0] as f32 * dst_a * (1.0 - src_a)) / out_a;
                    let g = (img_row[i_off + 1] as f32 * src_a + dst_px[1] as f32 * dst_a * (1.0 - src_a)) / out_a;
                    let b = (img_row[i_off + 2] as f32 * src_a + dst_px[2] as f32 * dst_a * (1.0 - src_a)) / out_a;

                    dst_px[0] = r.round().clamp(0.0, 255.0) as u8;
                    dst_px[1] = g.round().clamp(0.0, 255.0) as u8;
                    dst_px[2] = b.round().clamp(0.0, 255.0) as u8;
                    dst_px[3] = (out_a * 255.0).round().clamp(0.0, 255.0) as u8;
                }
            }
        }

        Ok(())
    }

    pub fn create_linear_gradient(&self, x0: f64, y0: f64, x1: f64, y1: f64) -> CanvasGradient {
        CanvasGradient::Linear {
            x0,
            y0,
            x1,
            y1,
            stops: Vec::new(),
        }
    }

    pub fn create_radial_gradient(
        &self,
        x0: f64,
        y0: f64,
        r0: f64,
        x1: f64,
        y1: f64,
        r1: f64,
    ) -> CanvasGradient {
        CanvasGradient::Radial {
            x0,
            y0,
            r0,
            x1,
            y1,
            r1,
            stops: Vec::new(),
        }
    }
}
