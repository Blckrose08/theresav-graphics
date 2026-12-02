use std::sync::Arc;
use graphics_core::PixelBuffer;
use graphics_font::{FontManager, TextLayout, TextMetrics};
use graphics_renderer::{CompositeOperation, LineCap, LineJoin, Path2D, SoftwareRasterizer, Transform2D};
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

    pub fn transform(&mut self, a: f64, b: f64, c: f64, d: f64, e: f64, f: f64) -> CanvasResult<()> {
        let t = Transform2D::new(a, b, c, d, e, f)?;
        let state = self.states.current_mut();
        state.transform = state.transform.multiply(&t);
        Ok(())
    }

    pub fn reset_transform(&mut self) {
        self.states.current_mut().transform = Transform2D::identity();
    }

    pub fn clip(&mut self) {
        let bw = self.buffer.width();
        let bh = self.buffer.height();
        let state = self.states.current();
        let existing = state.clip_mask.as_deref().map(|v| v.as_slice());
        let mask = SoftwareRasterizer::rasterize_clip_mask(
            bw,
            bh,
            self.current_path,
            &state.transform,
            existing,
        );
        self.states.current_mut().clip_mask = Some(Arc::new(mask));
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

    pub fn set_miter_limit(&mut self, limit: f64) {
        if limit > 0.0 && limit.is_finite() {
            self.states.current_mut().miter_limit = limit;
        }
    }

    pub fn set_global_alpha(&mut self, alpha: f32) {
        self.states.current_mut().global_alpha = alpha.clamp(0.0, 1.0);
    }

    pub fn set_global_composite_operation(&mut self, op: &str) {
        self.states.current_mut().composite_op = CompositeOperation::from_str_name(op);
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

    pub fn set_shadow_offset_x(&mut self, ox: f64) {
        self.states.current_mut().shadow_offset_x = ox;
    }

    pub fn set_shadow_offset_y(&mut self, oy: f64) {
        self.states.current_mut().shadow_offset_y = oy;
    }

    // 4. Text & Font API
    pub fn set_font(&mut self, font_str: &str) {
        let mut family_parts: Vec<&str> = Vec::new();
        let mut found_size = false;
        for part in font_str.split_whitespace() {
            let clean = part.trim_matches(|c| c == '\'' || c == '"');
            if !found_size && clean.ends_with("px") {
                if let Ok(size) = clean.trim_end_matches("px").parse::<f32>() {
                    self.states.current_mut().font_size = size;
                    found_size = true;
                    continue;
                }
            }
            if !found_size
                && (clean.eq_ignore_ascii_case("bold")
                    || clean.eq_ignore_ascii_case("italic")
                    || clean.eq_ignore_ascii_case("normal")
                    || clean.chars().all(|c| c.is_ascii_digit()))
            {
                continue;
            }
            family_parts.push(part);
        }
        if !family_parts.is_empty() {
            self.states.current_mut().font_family = family_parts.join(" ");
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

        let bw = self.buffer.width() as i32;
        let bh = self.buffer.height() as i32;
        let bw_usize = bw as usize;
        let is_identity = state.transform == Transform2D::identity();

        for g in glyphs {
            let local_gx = x + x_offset + g.x + g.metrics.xmin as f64;
            let local_gy = y + y_offset - g.metrics.height as f64 - g.metrics.ymin as f64;

            let gw = g.metrics.width as i32;
            let gh = g.metrics.height as i32;

            if is_identity {
                let gx = local_gx.round() as i32;
                let gy = local_gy.round() as i32;

                for r in 0..gh {
                    let py = gy + r;
                    if py < 0 || py >= bh {
                        continue;
                    }

                    let row = self.buffer.row_mut(py as u32)?;
                    let (chunks, _) = row.as_chunks_mut::<4>();
                    let mask_row = state.clip_mask.as_deref().map(|m| &m[py as usize * bw_usize..]);

                    for c in 0..gw {
                        let px = gx + c;
                        if px < 0 || px >= bw {
                            continue;
                        }

                        let alpha_val = g.bitmap[(r * gw + c) as usize];
                        if alpha_val == 0 {
                            continue;
                        }

                        let clip_m = mask_row.map(|mr| mr[px as usize] as f32 / 255.0).unwrap_or(1.0);
                        if clip_m <= 0.0 {
                            continue;
                        }

                        let color = brush.color_at(px as f64, py as f64);
                        let glyph_alpha = (alpha_val as f32 / 255.0) * state.global_alpha * clip_m;
                        SoftwareRasterizer::blend_pixel_op(&mut chunks[px as usize], color, glyph_alpha, state.composite_op);
                    }
                }
            } else {
                for r in 0..gh {
                    for c in 0..gw {
                        let alpha_val = g.bitmap[(r * gw + c) as usize];
                        if alpha_val == 0 {
                            continue;
                        }
                        let lx = local_gx + c as f64;
                        let ly = local_gy + r as f64;
                        let (tx, ty) = state.transform.transform_point(lx, ly);
                        let px = tx.round() as i32;
                        let py = ty.round() as i32;
                        if px < 0 || px >= bw || py < 0 || py >= bh {
                            continue;
                        }
                        let clip_m = state
                            .clip_mask
                            .as_deref()
                            .map(|m| m[py as usize * bw_usize + px as usize] as f32 / 255.0)
                            .unwrap_or(1.0);
                        if clip_m <= 0.0 {
                            continue;
                        }
                        let color = brush.color_at(lx, ly);
                        let glyph_alpha = (alpha_val as f32 / 255.0) * state.global_alpha * clip_m;
                        let row = self.buffer.row_mut(py as u32)?;
                        let (chunks, _) = row.as_chunks_mut::<4>();
                        SoftwareRasterizer::blend_pixel_op(&mut chunks[px as usize], color, glyph_alpha, state.composite_op);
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

    pub fn arc_to(&mut self, x1: f64, y1: f64, x2: f64, y2: f64, radius: f64) -> CanvasResult<()> {
        self.current_path.arc_to(x1, y1, x2, y2, radius)?;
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
        SoftwareRasterizer::fill_rect_with_options(
            self.buffer,
            x,
            y,
            w,
            h,
            &brush,
            &state.transform,
            state.global_alpha,
            state.clip_mask.as_deref().map(|v| v.as_slice()),
            state.composite_op,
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
        SoftwareRasterizer::fill_path_with_options(
            self.buffer,
            self.current_path,
            &brush,
            &state.transform,
            state.global_alpha,
            state.clip_mask.as_deref().map(|v| v.as_slice()),
            state.composite_op,
        )?;
        Ok(())
    }

    pub fn stroke(&mut self) -> CanvasResult<()> {
        let state = self.states.current();
        let brush = state.stroke_style.to_brush();
        SoftwareRasterizer::stroke_path_with_options(
            self.buffer,
            self.current_path,
            state.line_width,
            state.line_cap,
            state.line_join,
            &brush,
            &state.transform,
            state.global_alpha,
            state.clip_mask.as_deref().map(|v| v.as_slice()),
            state.composite_op,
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
        let state = self.states.current().clone();
        let alpha = state.global_alpha;

        let bw = self.buffer.width() as i32;
        let bh = self.buffer.height() as i32;
        let bw_usize = bw as usize;
        let iw = image.width() as i32;
        let ih = image.height() as i32;

        if dw <= 0.0 || dh <= 0.0 || sw <= 0.0 || sh <= 0.0 {
            return Ok(());
        }

        let (tdx, tdy) = state.transform.transform_point(dx, dy);
        let tdw = dw * state.transform.a.hypot(state.transform.b);
        let tdh = dh * state.transform.c.hypot(state.transform.d);

        let start_dst_x = (tdx.round() as i32).max(0);
        let end_dst_x = ((tdx + tdw).round() as i32).min(bw);
        let start_dst_y = (tdy.round() as i32).max(0);
        let end_dst_y = ((tdy + tdh).round() as i32).min(bh);

        let scale_x = sw / tdw.max(1e-6);
        let scale_y = sh / tdh.max(1e-6);

        for y in start_dst_y..end_dst_y {
            let buf_row = self.buffer.row_mut(y as u32)?;
            let (chunks, _) = buf_row.as_chunks_mut::<4>();
            let mask_row = state.clip_mask.as_deref().map(|m| &m[y as usize * bw_usize..]);

            let src_y = (sy + (y as f64 - tdy) * scale_y).floor() as i32;
            if src_y < 0 || src_y >= ih {
                continue;
            }
            let img_row = image.row(src_y as u32)?;

            for x in start_dst_x..end_dst_x {
                let clip_m = mask_row.map(|mr| mr[x as usize] as f32 / 255.0).unwrap_or(1.0);
                if clip_m <= 0.0 {
                    continue;
                }

                let src_x = (sx + (x as f64 - tdx) * scale_x).floor() as i32;
                if src_x < 0 || src_x >= iw {
                    continue;
                }

                let i_off = src_x as usize * 4;
                let src_px = [
                    img_row[i_off],
                    img_row[i_off + 1],
                    img_row[i_off + 2],
                    img_row[i_off + 3],
                ];
                SoftwareRasterizer::blend_pixel_op(
                    &mut chunks[x as usize],
                    src_px,
                    alpha * clip_m,
                    state.composite_op,
                );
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
