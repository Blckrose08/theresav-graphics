use graphics_core::PixelBuffer;
use crate::brush::Brush;
use crate::error::RenderResult;
use crate::path::Path2D;
use crate::transform::Transform2D;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LineCap {
    #[default]
    Butt,
    Round,
    Square,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LineJoin {
    #[default]
    Miter,
    Round,
    Bevel,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CompositeOperation {
    #[default]
    SourceOver,
    SourceIn,
    SourceOut,
    SourceAtop,
    DestinationOver,
    DestinationIn,
    DestinationOut,
    DestinationAtop,
    Lighter,
    Copy,
    Xor,
}

impl CompositeOperation {
    pub fn from_str_name(s: &str) -> Self {
        match s.trim().to_lowercase().as_str() {
            "source-in" => Self::SourceIn,
            "source-out" => Self::SourceOut,
            "source-atop" => Self::SourceAtop,
            "destination-over" => Self::DestinationOver,
            "destination-in" => Self::DestinationIn,
            "destination-out" => Self::DestinationOut,
            "destination-atop" => Self::DestinationAtop,
            "lighter" | "plus-lighter" => Self::Lighter,
            "copy" => Self::Copy,
            "xor" => Self::Xor,
            _ => Self::SourceOver,
        }
    }
}

struct ActiveEdge {
    min_y: f64,
    max_y: f64,
    p1: (f64, f64),
    p2: (f64, f64),
}

pub struct SoftwareRasterizer;

impl SoftwareRasterizer {
    #[inline(always)]
    pub fn blend_pixel_op(
        dst: &mut [u8],
        src: [u8; 4],
        alpha_mul: f32,
        op: CompositeOperation,
    ) {
        if op == CompositeOperation::SourceOver {
            Self::blend_pixel(dst, src, alpha_mul);
            return;
        }

        let sa = ((src[3] as f32 / 255.0) * alpha_mul).clamp(0.0, 1.0);
        let da = dst[3] as f32 / 255.0;

        let sr = src[0] as f32 / 255.0;
        let sg = src[1] as f32 / 255.0;
        let sb = src[2] as f32 / 255.0;

        let dr = dst[0] as f32 / 255.0;
        let dg = dst[1] as f32 / 255.0;
        let db = dst[2] as f32 / 255.0;

        let (fa, fb) = match op {
            CompositeOperation::SourceOver => (1.0, 1.0 - sa),
            CompositeOperation::SourceIn => (da, 0.0),
            CompositeOperation::SourceOut => (1.0 - da, 0.0),
            CompositeOperation::SourceAtop => (da, 1.0 - sa),
            CompositeOperation::DestinationOver => (1.0 - da, 1.0),
            CompositeOperation::DestinationIn => (0.0, sa),
            CompositeOperation::DestinationOut => (0.0, 1.0 - sa),
            CompositeOperation::DestinationAtop => (1.0 - da, sa),
            CompositeOperation::Lighter => (1.0, 1.0),
            CompositeOperation::Copy => (1.0, 0.0),
            CompositeOperation::Xor => (1.0 - da, 1.0 - sa),
        };

        let out_a = (sa * fa + da * fb).clamp(0.0, 1.0);
        if out_a <= 1e-6 {
            dst[0] = 0;
            dst[1] = 0;
            dst[2] = 0;
            dst[3] = 0;
            return;
        }

        let inv_out_a = 1.0 / out_a;
        let out_r = ((sr * sa * fa + dr * da * fb) * inv_out_a).clamp(0.0, 1.0);
        let out_g = ((sg * sa * fa + dg * da * fb) * inv_out_a).clamp(0.0, 1.0);
        let out_b = ((sb * sa * fa + db * da * fb) * inv_out_a).clamp(0.0, 1.0);

        dst[0] = (out_r * 255.0).round() as u8;
        dst[1] = (out_g * 255.0).round() as u8;
        dst[2] = (out_b * 255.0).round() as u8;
        dst[3] = (out_a * 255.0).round() as u8;
    }

    pub fn rasterize_clip_mask(
        width: u32,
        height: u32,
        path: &Path2D,
        transform: &Transform2D,
        existing: Option<&[u8]>,
    ) -> Vec<u8> {
        let len = (width as usize) * (height as usize);
        let mut mask = vec![0u8; len];
        if path.is_empty() {
            return mask;
        }

        let subpaths = path.flatten(0.5);
        let bw = width as i32;
        let bh = height as i32;
        let mut intersections = Vec::with_capacity(32);

        for subpath in subpaths {
            let n = subpath.len();
            if n < 3 {
                continue;
            }
            let transformed: Vec<(f64, f64)> = subpath
                .iter()
                .map(|&(px, py)| transform.transform_point(px, py))
                .collect();

            let mut min_y = f64::MAX;
            let mut max_y = f64::MIN;
            for pt in &transformed {
                min_y = min_y.min(pt.1);
                max_y = max_y.max(pt.1);
            }

            let start_scan_y = (min_y.floor() as i32).clamp(0, bh);
            let end_scan_y = (max_y.ceil() as i32).clamp(0, bh);

            let mut edges = Vec::with_capacity(n);
            for i in 0..n {
                let p1 = transformed[i];
                let p2 = transformed[(i + 1) % n];
                edges.push(ActiveEdge {
                    min_y: p1.1.min(p2.1),
                    max_y: p1.1.max(p2.1),
                    p1,
                    p2,
                });
            }

            for scan_y in start_scan_y..end_scan_y {
                let y_f = scan_y as f64 + 0.5;
                intersections.clear();
                for edge in &edges {
                    if edge.min_y <= y_f && edge.max_y > y_f {
                        let dy = edge.p2.1 - edge.p1.1;
                        if dy.abs() > 1e-6 {
                            let t = (y_f - edge.p1.1) / dy;
                            intersections.push(edge.p1.0 + t * (edge.p2.0 - edge.p1.0));
                        }
                    }
                }
                intersections.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
                let row_offset = (scan_y as usize) * (width as usize);
                let (pairs, _) = intersections.as_chunks::<2>();
                for pair in pairs {
                    let start_x = (pair[0].floor() as i32).clamp(0, bw) as usize;
                    let end_x = (pair[1].ceil() as i32).clamp(0, bw) as usize;
                    if start_x < end_x {
                        mask[row_offset + start_x..row_offset + end_x].fill(255);
                    }
                }
            }
        }

        if let Some(prev) = existing {
            if prev.len() == mask.len() {
                for (m, &p) in mask.iter_mut().zip(prev.iter()) {
                    *m = ((*m as u16 * p as u16 + 128) >> 8) as u8;
                }
            }
        }

        mask
    }

    #[inline(always)]
    fn blend_pixel(dst: &mut [u8], src: [u8; 4], alpha_mul: f32) {
        if alpha_mul >= 0.999 && src[3] == 255 {
            dst[0] = src[0];
            dst[1] = src[1];
            dst[2] = src[2];
            dst[3] = src[3];
            return;
        }

        let src_a = ((src[3] as u32 * (alpha_mul * 255.0).round() as u32) + 128) >> 8;
        if src_a == 0 {
            return;
        }
        if src_a >= 255 {
            dst[0] = src[0];
            dst[1] = src[1];
            dst[2] = src[2];
            dst[3] = 255;
            return;
        }

        let dst_a = dst[3] as u32;
        let inv_src_a = 255 - src_a;
        let out_a = src_a + ((dst_a * inv_src_a + 128) >> 8);

        if out_a > 0 {
            let r = (src[0] as u32 * src_a + dst[0] as u32 * inv_src_a + 128) >> 8;
            let g = (src[1] as u32 * src_a + dst[1] as u32 * inv_src_a + 128) >> 8;
            let b = (src[2] as u32 * src_a + dst[2] as u32 * inv_src_a + 128) >> 8;

            dst[0] = r.min(255) as u8;
            dst[1] = g.min(255) as u8;
            dst[2] = b.min(255) as u8;
            dst[3] = out_a.min(255) as u8;
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn fill_rect(
        buffer: &mut PixelBuffer,
        x: f64,
        y: f64,
        w: f64,
        h: f64,
        brush: &Brush,
        transform: &Transform2D,
        alpha: f32,
    ) -> RenderResult<()> {
        Self::fill_rect_with_options(buffer, x, y, w, h, brush, transform, alpha, None, CompositeOperation::SourceOver)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn fill_rect_with_options(
        buffer: &mut PixelBuffer,
        x: f64,
        y: f64,
        w: f64,
        h: f64,
        brush: &Brush,
        transform: &Transform2D,
        alpha: f32,
        clip_mask: Option<&[u8]>,
        op: CompositeOperation,
    ) -> RenderResult<()> {
        if alpha <= 0.0 || w <= 0.0 || h <= 0.0 {
            return Ok(());
        }

        // Fast-path: Axis-aligned rectangular fill (no rotation or shear)
        if transform.b == 0.0 && transform.c == 0.0 && transform.a > 0.0 && transform.d > 0.0 {
            let bw = buffer.width() as i32;
            let bh = buffer.height() as i32;

            let rx0 = x * transform.a + transform.e;
            let ry0 = y * transform.d + transform.f;
            let rx1 = (x + w) * transform.a + transform.e;
            let ry1 = (y + h) * transform.d + transform.f;

            let min_x = rx0.min(rx1);
            let max_x = rx0.max(rx1);
            let min_y = ry0.min(ry1);
            let max_y = ry0.max(ry1);

            let start_x = (min_x.floor() as i32).clamp(0, bw);
            let end_x = (max_x.ceil() as i32).clamp(0, bw);
            let start_y = (min_y.floor() as i32).clamp(0, bh);
            let end_y = (max_y.ceil() as i32).clamp(0, bh);

            if start_x >= end_x || start_y >= end_y {
                return Ok(());
            }

            let bw_usize = bw as usize;

            match brush {
                Brush::Solid(color) => {
                    if clip_mask.is_none() && op == CompositeOperation::SourceOver && alpha >= 0.999 && color[3] == 255 {
                        for py in start_y..end_y {
                            let row = buffer.row_mut(py as u32).unwrap();
                            let (chunks, _) = row.as_chunks_mut::<4>();
                            chunks[start_x as usize..end_x as usize].fill(*color);
                        }
                    } else {
                        for py in start_y..end_y {
                            let row = buffer.row_mut(py as u32).unwrap();
                            let (chunks, _) = row.as_chunks_mut::<4>();
                            let mask_row = clip_mask.map(|m| &m[py as usize * bw_usize..]);
                            for px in start_x..end_x {
                                let m = mask_row.map(|mr| mr[px as usize] as f32 / 255.0).unwrap_or(1.0);
                                if m > 0.0 {
                                    Self::blend_pixel_op(&mut chunks[px as usize], *color, alpha * m, op);
                                }
                            }
                        }
                    }
                    return Ok(());
                }
                Brush::LinearGradient { x0, y0, x1, y1, stops } => {
                    let lut = Brush::build_lut(stops);
                    let dx = x1 - x0;
                    let dy = y1 - y0;
                    let len_sq = dx * dx + dy * dy;
                    if len_sq > 1e-6 {
                        let inv_len_sq = 1.0 / len_sq;
                        let d_step = dx * inv_len_sq;

                        for py in start_y..end_y {
                            let row = buffer.row_mut(py as u32).unwrap();
                            let (chunks, _) = row.as_chunks_mut::<4>();
                            let mask_row = clip_mask.map(|m| &m[py as usize * bw_usize..]);

                            let y_f = py as f64;
                            let base_t = ((start_x as f64 - x0) * dx + (y_f - y0) * dy) * inv_len_sq;

                            if clip_mask.is_none() && op == CompositeOperation::SourceOver && alpha >= 0.999 {
                                for px in start_x..end_x {
                                    let offset = (px - start_x) as f64;
                                    let t = (base_t + offset * d_step).clamp(0.0, 1.0);
                                    let idx = (t * 255.0).round() as usize;
                                    chunks[px as usize] = lut[idx];
                                }
                            } else {
                                for px in start_x..end_x {
                                    let m = mask_row.map(|mr| mr[px as usize] as f32 / 255.0).unwrap_or(1.0);
                                    if m > 0.0 {
                                        let offset = (px - start_x) as f64;
                                        let t = (base_t + offset * d_step).clamp(0.0, 1.0);
                                        let idx = (t * 255.0).round() as usize;
                                        Self::blend_pixel_op(&mut chunks[px as usize], lut[idx], alpha * m, op);
                                    }
                                }
                            }
                        }
                        return Ok(());
                    }
                }
                _ => {}
            }
        }

        // General path fallback
        let mut path = Path2D::new();
        path.rect(x, y, w, h)?;
        Self::fill_path_with_options(buffer, &path, brush, transform, alpha, clip_mask, op)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn stroke_rect(
        buffer: &mut PixelBuffer,
        x: f64,
        y: f64,
        w: f64,
        h: f64,
        line_width: f64,
        brush: &Brush,
        transform: &Transform2D,
        alpha: f32,
    ) -> RenderResult<()> {
        let mut path = Path2D::new();
        path.rect(x, y, w, h)?;
        Self::stroke_path(buffer, &path, line_width, LineCap::Butt, LineJoin::Miter, brush, transform, alpha)
    }

    pub fn clear_rect(
        buffer: &mut PixelBuffer,
        x: f64,
        y: f64,
        w: f64,
        h: f64,
        _transform: &Transform2D,
    ) {
        let bw = buffer.width() as i32;
        let bh = buffer.height() as i32;

        let start_x = (x.floor() as i32).clamp(0, bw);
        let end_x = ((x + w).ceil() as i32).clamp(0, bw);
        let start_y = (y.floor() as i32).clamp(0, bh);
        let end_y = ((y + h).ceil() as i32).clamp(0, bh);

        if start_x >= end_x || start_y >= end_y {
            return;
        }

        for py in start_y..end_y {
            let row = buffer.row_mut(py as u32).unwrap();
            let (chunks, _) = row.as_chunks_mut::<4>();
            chunks[start_x as usize..end_x as usize].fill([0, 0, 0, 0]);
        }
    }

    pub fn fill_path(
        buffer: &mut PixelBuffer,
        path: &Path2D,
        brush: &Brush,
        transform: &Transform2D,
        alpha: f32,
    ) -> RenderResult<()> {
        Self::fill_path_with_options(buffer, path, brush, transform, alpha, None, CompositeOperation::SourceOver)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn fill_path_with_options(
        buffer: &mut PixelBuffer,
        path: &Path2D,
        brush: &Brush,
        transform: &Transform2D,
        alpha: f32,
        clip_mask: Option<&[u8]>,
        op: CompositeOperation,
    ) -> RenderResult<()> {
        if path.is_empty() || alpha <= 0.0 {
            return Ok(());
        }

        let subpaths = path.flatten(0.5);
        let bw = buffer.width() as i32;
        let bh = buffer.height() as i32;
        let bw_usize = bw as usize;

        let grad_lut = if let Brush::LinearGradient { stops, .. } = brush {
            Some(Brush::build_lut(stops))
        } else {
            None
        };

        let mut intersections = Vec::with_capacity(32);

        for subpath in subpaths {
            let n = subpath.len();
            if n < 3 {
                continue;
            }

            let transformed: Vec<(f64, f64)> = subpath
                .iter()
                .map(|&(px, py)| transform.transform_point(px, py))
                .collect();

            let mut min_y = f64::MAX;
            let mut max_y = f64::MIN;
            for pt in &transformed {
                min_y = min_y.min(pt.1);
                max_y = max_y.max(pt.1);
            }

            let start_scan_y = (min_y.floor() as i32).clamp(0, bh);
            let end_scan_y = (max_y.ceil() as i32).clamp(0, bh);

            // Pre-collect active edges with bounding box
            let mut edges = Vec::with_capacity(n);
            for i in 0..n {
                let p1 = transformed[i];
                let p2 = transformed[(i + 1) % n];
                edges.push(ActiveEdge {
                    min_y: p1.1.min(p2.1),
                    max_y: p1.1.max(p2.1),
                    p1,
                    p2,
                });
            }

            for scan_y in start_scan_y..end_scan_y {
                let y_f = scan_y as f64 + 0.5;
                intersections.clear();

                for edge in &edges {
                    if edge.min_y <= y_f && edge.max_y > y_f {
                        let dy = edge.p2.1 - edge.p1.1;
                        if dy.abs() > 1e-6 {
                            let t = (y_f - edge.p1.1) / dy;
                            let inter_x = edge.p1.0 + t * (edge.p2.0 - edge.p1.0);
                            intersections.push(inter_x);
                        }
                    }
                }

                intersections.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));

                let row = buffer.row_mut(scan_y as u32).unwrap();
                let (chunks, _) = row.as_chunks_mut::<4>();
                let mask_row = clip_mask.map(|m| &m[scan_y as usize * bw_usize..]);

                let (pairs, _) = intersections.as_chunks::<2>();
                for pair in pairs {
                    let start_x = (pair[0].floor() as i32).clamp(0, bw);
                    let end_x = (pair[1].ceil() as i32).clamp(0, bw);
                    if start_x >= end_x {
                        continue;
                    }

                    match brush {
                        Brush::Solid(color) => {
                            if clip_mask.is_none() && op == CompositeOperation::SourceOver && alpha >= 0.999 && color[3] == 255 {
                                chunks[start_x as usize..end_x as usize].fill(*color);
                            } else {
                                for px in start_x..end_x {
                                    let m = mask_row.map(|mr| mr[px as usize] as f32 / 255.0).unwrap_or(1.0);
                                    if m > 0.0 {
                                        Self::blend_pixel_op(&mut chunks[px as usize], *color, alpha * m, op);
                                    }
                                }
                            }
                        }
                        Brush::LinearGradient { x0, y0, x1, y1, .. } => {
                            if let Some(lut) = &grad_lut {
                                let dx = x1 - x0;
                                let dy = y1 - y0;
                                let len_sq = dx * dx + dy * dy;
                                if len_sq > 1e-6 {
                                    let inv_len_sq = 1.0 / len_sq;
                                    let d_step = dx * inv_len_sq;
                                    let base_t = ((start_x as f64 - x0) * dx + (scan_y as f64 - y0) * dy) * inv_len_sq;

                                    if clip_mask.is_none() && op == CompositeOperation::SourceOver && alpha >= 0.999 {
                                        for px in start_x..end_x {
                                            let offset = (px - start_x) as f64;
                                            let t = (base_t + offset * d_step).clamp(0.0, 1.0);
                                            let idx = (t * 255.0).round() as usize;
                                            chunks[px as usize] = lut[idx];
                                        }
                                    } else {
                                        for px in start_x..end_x {
                                            let m = mask_row.map(|mr| mr[px as usize] as f32 / 255.0).unwrap_or(1.0);
                                            if m > 0.0 {
                                                let offset = (px - start_x) as f64;
                                                let t = (base_t + offset * d_step).clamp(0.0, 1.0);
                                                let idx = (t * 255.0).round() as usize;
                                                Self::blend_pixel_op(&mut chunks[px as usize], lut[idx], alpha * m, op);
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        _ => {
                            for px in start_x..end_x {
                                let m = mask_row.map(|mr| mr[px as usize] as f32 / 255.0).unwrap_or(1.0);
                                if m > 0.0 {
                                    let color = brush.color_at(px as f64, scan_y as f64);
                                    Self::blend_pixel_op(&mut chunks[px as usize], color, alpha * m, op);
                                }
                            }
                        }
                    }
                }
            }
        }

        Ok(())
    }

    #[allow(clippy::too_many_arguments)]
    pub fn stroke_path(
        buffer: &mut PixelBuffer,
        path: &Path2D,
        line_width: f64,
        cap: LineCap,
        join: LineJoin,
        brush: &Brush,
        transform: &Transform2D,
        alpha: f32,
    ) -> RenderResult<()> {
        Self::stroke_path_with_options(buffer, path, line_width, cap, join, brush, transform, alpha, None, CompositeOperation::SourceOver)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn stroke_path_with_options(
        buffer: &mut PixelBuffer,
        path: &Path2D,
        line_width: f64,
        _cap: LineCap,
        _join: LineJoin,
        brush: &Brush,
        transform: &Transform2D,
        alpha: f32,
        clip_mask: Option<&[u8]>,
        op: CompositeOperation,
    ) -> RenderResult<()> {
        if path.is_empty() || line_width <= 0.0 || alpha <= 0.0 {
            return Ok(());
        }

        let half_w = line_width * 0.5;
        let subpaths = path.flatten(0.5);

        for subpath in subpaths {
            if subpath.len() < 2 {
                continue;
            }

            let pts: Vec<(f64, f64)> = subpath
                .iter()
                .map(|&(x, y)| transform.transform_point(x, y))
                .collect();

            for i in 0..pts.len() - 1 {
                let p1 = pts[i];
                let p2 = pts[i + 1];

                let dx = p2.0 - p1.0;
                let dy = p2.1 - p1.1;
                let len = (dx * dx + dy * dy).sqrt();
                if len <= 1e-6 {
                    continue;
                }

                let nx = -dy / len * half_w;
                let ny = dx / len * half_w;

                let mut seg_path = Path2D::new();
                seg_path.move_to(p1.0 + nx, p1.1 + ny)?;
                seg_path.line_to(p2.0 + nx, p2.1 + ny)?;
                seg_path.line_to(p2.0 - nx, p2.1 - ny)?;
                seg_path.line_to(p1.0 - nx, p1.1 - ny)?;
                seg_path.close_path();

                Self::fill_path_with_options(buffer, &seg_path, brush, &Transform2D::identity(), alpha, clip_mask, op)?;
            }
        }

        Ok(())
    }
}
