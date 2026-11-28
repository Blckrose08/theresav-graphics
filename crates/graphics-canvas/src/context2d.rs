use std::sync::Arc;
use graphics_core::PixelBuffer;
use graphics_font::{FontManager, TextLayout, TextMetrics};
use graphics_renderer::{LineCap, LineJoin, Path2D, SoftwareRasterizer, Transform2D};
use crate::error::CanvasResult;
use crate::state::{CanvasStateStack, TextAlign, TextBaseline};
use crate::style::{CanvasGradient, CanvasStyle};

pub struct CanvasRenderingContext2D<'a> {
    buffer: &'a mut PixelBuffer,
    states: &'a mut CanvasStateStack,
    current_path: &'a mut Path2D,
    font_manager: Arc<FontManager>,
}

impl<'a> CanvasRenderingContext2D<'a> {
    pub fn new(
        buffer: &'a mut PixelBuffer,
        states: &'a mut CanvasStateStack,
        current_path: &'a mut Path2D,
        font_manager: Arc<FontManager>,
    ) -> Self {
        Self {
            buffer,
            states,
            current_path,
            font_manager,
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

    pub fn set_line_cap_str(&mut self, cap: &str) {
        let c = match cap.trim().to_lowercase().as_str() {
            "round" => LineCap::Round,
            "square" => LineCap::Square,
            _ => LineCap::Butt,
        };
        self.states.current_mut().line_cap = c;
    }

    pub fn set_line_join_str(&mut self, join: &str) {
        let j = match join.trim().to_lowercase().as_str() {
            "round" => LineJoin::Round,
            "bevel" => LineJoin::Bevel,
            _ => LineJoin::Miter,
        };
        self.states.current_mut().line_join = j;
    }

    pub fn set_line_width(&mut self, width: f64) {
        if width > 0.0 && width.is_finite() {
            self.states.current_mut().line_width = width;
        }
    }

    pub fn set_global_alpha(&mut self, alpha: f32) {
        self.states.current_mut().global_alpha = alpha.clamp(0.0, 1.0);
    }

    // 3. Shadow API
    pub fn set_shadow_color(&mut self, color_str: &str) -> CanvasResult<()> {
        let color = CanvasStyle::parse_color(color_str)?;
        self.states.current_mut().shadow_color = color;
        Ok(())
    }

    pub fn set_shadow_blur(&mut self, blur: f64) {
        self.states.current_mut().shadow_blur = blur.max(0.0);
    }

    pub fn set_shadow_offset(&mut self, ox: f64, oy: f64) {
        self.states.current_mut().shadow_offset_x = ox;
        self.states.current_mut().shadow_offset_y = oy;
    }

    // 4. Text & Font API
    pub fn set_font(&mut self, font_str: &str) {
        let parts: Vec<&str> = font_str.split_whitespace().collect();
        for part in &parts {
            let clean = part.trim_matches(|c| c == '\'' || c == '"');
            if clean.ends_with("px") {
                if let Ok(size) = clean.trim_end_matches("px").parse::<f32>() {
                    self.states.current_mut().font_size = size;
                }
            } else if !clean.eq_ignore_ascii_case("bold") && !clean.eq_ignore_ascii_case("italic") {
                self.states.current_mut().font_family = clean.to_string();
            }
        }
    }

    pub fn set_text_align(&mut self, align: TextAlign) {
        self.states.current_mut().text_align = align;
    }

    pub fn set_text_align_str(&mut self, align: &str) {
        match align.trim().to_lowercase().as_str() {
            "center" => self.set_text_align(TextAlign::Center),
            "right" | "end" => self.set_text_align(TextAlign::Right),
            _ => self.set_text_align(TextAlign::Left),
        }
    }

    pub fn set_text_baseline(&mut self, baseline: TextBaseline) {
        self.states.current_mut().text_baseline = baseline;
    }

    pub fn set_text_baseline_str(&mut self, baseline: &str) {
        match baseline.trim().to_lowercase().as_str() {
            "top" | "hanging" => self.set_text_baseline(TextBaseline::Top),
            "middle" => self.set_text_baseline(TextBaseline::Middle),
            "bottom" | "ideographic" => self.set_text_baseline(TextBaseline::Bottom),
            _ => self.set_text_baseline(TextBaseline::Alphabetic),
        }
    }

    pub fn measure_text(&self, text: &str) -> CanvasResult<TextMetrics> {
        let state = self.states.current();
        let font = match self.font_manager.get(&state.font_family) {
            Ok(f) => f,
            Err(_) => {
                let w = text.len() as f64 * (state.font_size as f64 * 0.6);
                let a = state.font_size as f64 * 0.8;
                let d = state.font_size as f64 * 0.2;
                return Ok(TextMetrics {
                    width: w,
                    ascent: a,
                    descent: d,
                    height: a + d,
                });
            }
        };
        Ok(TextLayout::measure_text(&font, text, state.font_size))
    }

    pub fn fill_text(&mut self, text: &str, x: f64, y: f64) -> CanvasResult<()> {
        let state = self.states.current().clone();
        let font = match self.font_manager.get(&state.font_family) {
            Ok(f) => f,
            Err(_) => return Ok(()), // Abaikan gracefully jika font tidak ditemukan
        };

        let (metrics, glyphs) = TextLayout::layout_glyphs(&font, text, state.font_size);

        let x_offset = match state.text_align {
            TextAlign::Left => 0.0,
            TextAlign::Center => -metrics.width * 0.5,
            TextAlign::Right => -metrics.width,
        };

        let y_offset = match state.text_baseline {
            TextBaseline::Top => metrics.ascent,
            TextBaseline::Middle => metrics.ascent * 0.5,
            TextBaseline::Alphabetic => 0.0,
            TextBaseline::Bottom => -metrics.descent,
        };

        let brush = state.fill_style.to_brush();
        let color = brush.color_at(x, y);

        let bw = self.buffer.width() as i32;
        let bh = self.buffer.height() as i32;

        for g in glyphs {
            let gx = (x + x_offset + g.x + g.metrics.xmin as f64).round() as i32;
            let gy = (y + y_offset - g.metrics.height as f64 - g.metrics.ymin as f64).round() as i32;

            let gw = g.metrics.width as i32;
            let gh = g.metrics.height as i32;

            for r in 0..gh {
                let py = gy + r;
                if py < 0 || py >= bh {
                    continue;
                }

                let row = self.buffer.row_mut(py as u32)?;
                let (chunks, _) = row.as_chunks_mut::<4>();

                for c in 0..gw {
                    let px = gx + c;
                    if px < 0 || px >= bw {
                        continue;
                    }

                    let alpha_val = g.bitmap[(r * gw + c) as usize];
                    if alpha_val == 0 {
                        continue;
                    }

                    let glyph_alpha = (alpha_val as f32 / 255.0) * state.global_alpha;
                    let dst_px = &mut chunks[px as usize];

                    // Alpha blending
                    let src_a = (color[3] as f32 / 255.0) * glyph_alpha;
                    let dst_a = dst_px[3] as f32 / 255.0;
                    let out_a = src_a + dst_a * (1.0 - src_a);

                    if out_a > 0.0 {
                        let r_out = (color[0] as f32 * src_a + dst_px[0] as f32 * dst_a * (1.0 - src_a)) / out_a;
                        let g_out = (color[1] as f32 * src_a + dst_px[1] as f32 * dst_a * (1.0 - src_a)) / out_a;
                        let b_out = (color[2] as f32 * src_a + dst_px[2] as f32 * dst_a * (1.0 - src_a)) / out_a;

                        dst_px[0] = r_out.round().clamp(0.0, 255.0) as u8;
                        dst_px[1] = g_out.round().clamp(0.0, 255.0) as u8;
                        dst_px[2] = b_out.round().clamp(0.0, 255.0) as u8;
                        dst_px[3] = (out_a * 255.0).round().clamp(0.0, 255.0) as u8;
                    }
                }
            }
        }

        Ok(())
    }

    // 5. Path API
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
    ) -> CanvasResult<()> {
        self.current_path.ellipse(cx, cy, rx, ry, rotation, start_angle, end_angle, anticlockwise)?;
        Ok(())
    }

    pub fn round_rect(
        &mut self,
        x: f64,
        y: f64,
        w: f64,
        h: f64,
        r_tl: f64,
        r_tr: f64,
        r_br: f64,
        r_bl: f64,
    ) -> CanvasResult<()> {
        self.current_path.round_rect(x, y, w, h, r_tl, r_tr, r_br, r_bl)?;
        Ok(())
    }

    pub fn get_image_data(&self, sx: i32, sy: i32, sw: u32, sh: u32) -> CanvasResult<Vec<u8>> {
        let bw = self.buffer.width() as i32;
        let bh = self.buffer.height() as i32;
        let mut out = vec![0u8; (sw * sh * 4) as usize];

        for row in 0..sh as i32 {
            let py = sy + row;
            if py < 0 || py >= bh {
                continue;
            }
            let buf_row = self.buffer.row(py as u32)?;
            for col in 0..sw as i32 {
                let px = sx + col;
                if px < 0 || px >= bw {
                    continue;
                }
                let src_idx = px as usize * 4;
                let dst_idx = (row as usize * sw as usize + col as usize) * 4;
                out[dst_idx..dst_idx + 4].copy_from_slice(&buf_row[src_idx..src_idx + 4]);
            }
        }

        Ok(out)
    }

    pub fn put_image_data(&mut self, data: &[u8], dx: i32, dy: i32, dw: u32, dh: u32) -> CanvasResult<()> {
        let bw = self.buffer.width() as i32;
        let bh = self.buffer.height() as i32;

        for row in 0..dh as i32 {
            let py = dy + row;
            if py < 0 || py >= bh {
                continue;
            }
            let buf_row = self.buffer.row_mut(py as u32)?;
            let (chunks, _) = buf_row.as_chunks_mut::<4>();

            for col in 0..dw as i32 {
                let px = dx + col;
                if px < 0 || px >= bw {
                    continue;
                }
                let src_idx = (row as usize * dw as usize + col as usize) * 4;
                if src_idx + 4 <= data.len() {
                    chunks[px as usize].copy_from_slice(&data[src_idx..src_idx + 4]);
                }
            }
        }

        Ok(())
    }

    // 6. Drawing Commands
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

    pub fn draw_image(
        &mut self,
        image: &PixelBuffer,
        sx: f64,
        sy: f64,
        sw: f64,
        sh: f64,
        dx: f64,
        dy: f64,
        dw: f64,
        dh: f64,
    ) -> CanvasResult<()> {
        let state = self.states.current();
        let alpha = state.global_alpha;

        let bw = self.buffer.width() as i32;
        let bh = self.buffer.height() as i32;
        let iw = image.width() as i32;
        let ih = image.height() as i32;

        if dw <= 0.0 || dh <= 0.0 || sw <= 0.0 || sh <= 0.0 {
            return Ok(());
        }

        let start_dst_x = (dx.round() as i32).max(0);
        let end_dst_x = ((dx + dw).round() as i32).min(bw);
        let start_dst_y = (dy.round() as i32).max(0);
        let end_dst_y = ((dy + dh).round() as i32).min(bh);

        let scale_x = sw / dw;
        let scale_y = sh / dh;

        for y in start_dst_y..end_dst_y {
            let buf_row = self.buffer.row_mut(y as u32)?;
            let (chunks, _) = buf_row.as_chunks_mut::<4>();

            let src_y = (sy + (y as f64 - dy) * scale_y).floor() as i32;
            if src_y < 0 || src_y >= ih {
                continue;
            }
            let img_row = image.row(src_y as u32)?;

            for x in start_dst_x..end_dst_x {
                let src_x = (sx + (x as f64 - dx) * scale_x).floor() as i32;
                if src_x < 0 || src_x >= iw {
                    continue;
                }

                let i_off = src_x as usize * 4;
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
