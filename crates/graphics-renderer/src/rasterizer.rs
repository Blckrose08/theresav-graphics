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

struct ActiveEdge {
    min_y: f64,
    max_y: f64,
    p1: (f64, f64),
    p2: (f64, f64),
}

pub struct SoftwareRasterizer;

impl SoftwareRasterizer {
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

            match brush {
                Brush::Solid(color) => {
                    if alpha >= 0.999 && color[3] == 255 {
                        for py in start_y..end_y {
                            let row = buffer.row_mut(py as u32).unwrap();
                            let (chunks, _) = row.as_chunks_mut::<4>();
                            chunks[start_x as usize..end_x as usize].fill(*color);
                        }
                    } else {
                        for py in start_y..end_y {
                            let row = buffer.row_mut(py as u32).unwrap();
                            let (chunks, _) = row.as_chunks_mut::<4>();
                            for px in start_x..end_x {
                                Self::blend_pixel(&mut chunks[px as usize], *color, alpha);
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

                            let y_f = py as f64 + 0.5;
                            let base_t = ((start_x as f64 + 0.5 - x0) * dx + (y_f - y0) * dy) * inv_len_sq;

                            if alpha >= 0.999 {
                                for px in start_x..end_x {
                                    let offset = (px - start_x) as f64;
                                    let t = (base_t + offset * d_step).clamp(0.0, 1.0);
                                    let idx = (t * 255.0).round() as usize;
                                    chunks[px as usize] = lut[idx];
                                }
                            } else {
                                for px in start_x..end_x {
                                    let offset = (px - start_x) as f64;
                                    let t = (base_t + offset * d_step).clamp(0.0, 1.0);
                                    let idx = (t * 255.0).round() as usize;
                                    Self::blend_pixel(&mut chunks[px as usize], lut[idx], alpha);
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
        Self::fill_path(buffer, &path, brush, transform, alpha)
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
        if path.is_empty() || alpha <= 0.0 {
            return Ok(());
        }

        let subpaths = path.flatten(0.5);
        let bw = buffer.width() as i32;
        let bh = buffer.height() as i32;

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

                let (pairs, _) = intersections.as_chunks::<2>();
                for pair in pairs {
                    let start_x = (pair[0].floor() as i32).clamp(0, bw);
                    let end_x = (pair[1].ceil() as i32).clamp(0, bw);
                    if start_x >= end_x {
                        continue;
                    }

                    match brush {
                        Brush::Solid(color) => {
                            if alpha >= 0.999 && color[3] == 255 {
                                chunks[start_x as usize..end_x as usize].fill(*color);
                            } else {
                                for px in start_x..end_x {
                                    Self::blend_pixel(&mut chunks[px as usize], *color, alpha);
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
                                    let base_t = ((start_x as f64 + 0.5 - x0) * dx + (y_f - y0) * dy) * inv_len_sq;

                                    if alpha >= 0.999 {
                                        for px in start_x..end_x {
                                            let offset = (px - start_x) as f64;
                                            let t = (base_t + offset * d_step).clamp(0.0, 1.0);
                                            let idx = (t * 255.0).round() as usize;
                                            chunks[px as usize] = lut[idx];
                                        }
                                    } else {
                                        for px in start_x..end_x {
                                            let offset = (px - start_x) as f64;
                                            let t = (base_t + offset * d_step).clamp(0.0, 1.0);
                                            let idx = (t * 255.0).round() as usize;
                                            Self::blend_pixel(&mut chunks[px as usize], lut[idx], alpha);
                                        }
                                    }
                                }
                            }
                        }
                        _ => {
                            for px in start_x..end_x {
                                let color = brush.color_at(px as f64, scan_y as f64);
                                Self::blend_pixel(&mut chunks[px as usize], color, alpha);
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
        _cap: LineCap,
        _join: LineJoin,
        brush: &Brush,
        transform: &Transform2D,
        alpha: f32,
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

                Self::fill_path(buffer, &seg_path, brush, &Transform2D::identity(), alpha)?;
            }
        }

        Ok(())
    }
}
