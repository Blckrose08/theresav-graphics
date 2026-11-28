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

pub struct SoftwareRasterizer;

impl SoftwareRasterizer {
    #[inline(always)]
    fn blend_pixel(dst: &mut [u8], src: [u8; 4], alpha_mul: f32) {
        let src_a = (src[3] as f32 / 255.0) * alpha_mul;
        if src_a <= 0.0 {
            return;
        }
        if src_a >= 0.999 {
            dst.copy_from_slice(&src);
            return;
        }

        let dst_r = dst[0] as f32;
        let dst_g = dst[1] as f32;
        let dst_b = dst[2] as f32;
        let dst_a = dst[3] as f32 / 255.0;

        let out_a = src_a + dst_a * (1.0 - src_a);
        if out_a > 0.0 {
            let inv_out_a = 1.0 / out_a;
            let weight_dst = dst_a * (1.0 - src_a);
            let r = (src[0] as f32 * src_a + dst_r * weight_dst) * inv_out_a;
            let g = (src[1] as f32 * src_a + dst_g * weight_dst) * inv_out_a;
            let b = (src[2] as f32 * src_a + dst_b * weight_dst) * inv_out_a;

            dst[0] = r.round().clamp(0.0, 255.0) as u8;
            dst[1] = g.round().clamp(0.0, 255.0) as u8;
            dst[2] = b.round().clamp(0.0, 255.0) as u8;
            dst[3] = (out_a * 255.0).round().clamp(0.0, 255.0) as u8;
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

        let subpaths = path.flatten(0.25);
        let bw = buffer.width() as i32;
        let bh = buffer.height() as i32;

        for subpath in subpaths {
            if subpath.len() < 3 {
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

            for scan_y in start_scan_y..end_scan_y {
                let y_f = scan_y as f64 + 0.5;
                let mut intersections = Vec::new();

                let n = transformed.len();
                for i in 0..n {
                    let p1 = transformed[i];
                    let p2 = transformed[(i + 1) % n];

                    if (p1.1 <= y_f && p2.1 > y_f) || (p2.1 <= y_f && p1.1 > y_f) {
                        let t = (y_f - p1.1) / (p2.1 - p1.1);
                        let inter_x = p1.0 + t * (p2.0 - p1.0);
                        intersections.push(inter_x);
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
                                // Fast path: pure opaque solid fill (SIMD memset/fill)
                                chunks[start_x as usize..end_x as usize].fill(*color);
                            } else {
                                for px in start_x..end_x {
                                    Self::blend_pixel(&mut chunks[px as usize], *color, alpha);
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
        let subpaths = path.flatten(0.25);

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
