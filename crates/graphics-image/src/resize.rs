use std::sync::Arc;
use graphics_core::{PixelBuffer, PixelFormat};
use graphics_memory::MemoryManager;
use crate::error::{ImageProcessingError, ImageResult};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ResizeFilter {
    Nearest,
    #[default]
    Bilinear,
    Lanczos3,
}

pub struct ImageResizer;

impl ImageResizer {
    pub fn resize(
        src: &PixelBuffer,
        target_width: u32,
        target_height: u32,
        filter: ResizeFilter,
        memory: &Arc<MemoryManager>,
    ) -> ImageResult<PixelBuffer> {
        if target_width == 0 || target_height == 0 {
            return Err(ImageProcessingError::InvalidTargetDimensions {
                w: target_width,
                h: target_height,
            });
        }

        if src.format() != PixelFormat::Rgba8 {
            return Err(ImageProcessingError::InvalidParameter(
                "Resize saat ini dioptimalkan untuk PixelFormat::Rgba8".to_string(),
            ));
        }

        let mut dst = PixelBuffer::new(target_width, target_height, PixelFormat::Rgba8, memory)?;

        match filter {
            ResizeFilter::Nearest => Self::resize_nearest(src, &mut dst),
            ResizeFilter::Bilinear => Self::resize_bilinear(src, &mut dst),
            ResizeFilter::Lanczos3 => Self::resize_lanczos3(src, &mut dst),
        }

        Ok(dst)
    }

    fn resize_nearest(src: &PixelBuffer, dst: &mut PixelBuffer) {
        let sw = src.width();
        let sh = src.height();
        let dw = dst.width();

        let x_scale = sw as f64 / dw as f64;
        let y_scale = sh as f64 / dst.height() as f64;

        dst.par_for_each_row_mut(|y, row| {
            let src_y = ((y as f64 * y_scale).floor() as u32).min(sh - 1);
            let src_row = src.row(src_y).unwrap();

            let (chunks, _) = row.as_chunks_mut::<4>();
            for (x, dst_px) in chunks.iter_mut().enumerate() {
                let src_x = ((x as f64 * x_scale).floor() as u32).min(sw - 1);
                let src_offset = src_x as usize * 4;
                dst_px.copy_from_slice(&src_row[src_offset..src_offset + 4]);
            }
        });
    }

    fn resize_bilinear(src: &PixelBuffer, dst: &mut PixelBuffer) {
        let sw = src.width();
        let sh = src.height();
        let dw = dst.width();
        let dh = dst.height();

        let x_scale = if dw > 1 { (sw - 1) as f32 / (dw - 1) as f32 } else { 0.0 };
        let y_scale = if dh > 1 { (sh - 1) as f32 / (dh - 1) as f32 } else { 0.0 };

        struct XSample {
            off0: usize,
            off1: usize,
            wx0: f32,
            wx1: f32,
        }

        let mut x_samples = Vec::with_capacity(dw as usize);
        for x in 0..dw {
            let src_xf = x as f32 * x_scale;
            let x0 = src_xf.floor() as u32;
            let x1 = (x0 + 1).min(sw - 1);
            let wx1 = src_xf - x0 as f32;
            let wx0 = 1.0 - wx1;
            x_samples.push(XSample {
                off0: x0 as usize * 4,
                off1: x1 as usize * 4,
                wx0,
                wx1,
            });
        }

        dst.par_for_each_row_mut(|y, row| {
            let src_yf = y as f32 * y_scale;
            let y0 = src_yf.floor() as u32;
            let y1 = (y0 + 1).min(sh - 1);
            let wy1 = src_yf - y0 as f32;
            let wy0 = 1.0 - wy1;

            let row0 = src.row(y0).unwrap();
            let row1 = src.row(y1).unwrap();

            let (chunks, _) = row.as_chunks_mut::<4>();
            for (dst_px, sample) in chunks.iter_mut().zip(x_samples.iter()) {
                let off0 = sample.off0;
                let off1 = sample.off1;
                let wx0 = sample.wx0;
                let wx1 = sample.wx1;

                for c in 0..4 {
                    let p00 = row0[off0 + c] as f32;
                    let p10 = row1[off0 + c] as f32;
                    let p01 = row0[off1 + c] as f32;
                    let p11 = row1[off1 + c] as f32;

                    let top = p00 * wx0 + p01 * wx1;
                    let bot = p10 * wx0 + p11 * wx1;
                    dst_px[c] = (top * wy0 + bot * wy1).round().clamp(0.0, 255.0) as u8;
                }
            }
        });
    }

    fn lanczos_kernel(x: f32) -> f32 {
        if x.abs() < 1e-5 {
            return 1.0;
        }
        if x.abs() >= 3.0 {
            return 0.0;
        }
        let pi_x = std::f32::consts::PI * x;
        let pi_x_over_a = pi_x / 3.0;
        (pi_x.sin() / pi_x) * (pi_x_over_a.sin() / pi_x_over_a)
    }

    fn resize_lanczos3(src: &PixelBuffer, dst: &mut PixelBuffer) {
        let sw = src.width();
        let sh = src.height();
        let dw = dst.width();
        let dh = dst.height();

        let x_scale = sw as f32 / dw as f32;
        let y_scale = sh as f32 / dh as f32;

        let a = 3i32;

        dst.par_for_each_row_mut(|y, row| {
            let center_y = (y as f32 + 0.5) * y_scale - 0.5;
            let start_y = (center_y.floor() as i32 - a + 1).max(0);
            let end_y = (center_y.floor() as i32 + a).min(sh as i32 - 1);

            let (chunks, _) = row.as_chunks_mut::<4>();
            for (x, dst_px) in chunks.iter_mut().enumerate() {
                let center_x = (x as f32 + 0.5) * x_scale - 0.5;
                let start_x = (center_x.floor() as i32 - a + 1).max(0);
                let end_x = (center_x.floor() as i32 + a).min(sw as i32 - 1);

                let mut total_weight = 0.0f32;
                let mut acc = [0.0f32; 4];

                for sy in start_y..=end_y {
                    let wy = Self::lanczos_kernel(center_y - sy as f32);
                    if wy == 0.0 {
                        continue;
                    }
                    let src_row = src.row(sy as u32).unwrap();

                    for sx in start_x..=end_x {
                        let wx = Self::lanczos_kernel(center_x - sx as f32);
                        let w = wx * wy;
                        if w == 0.0 {
                            continue;
                        }

                        let off = sx as usize * 4;
                        for c in 0..4 {
                            acc[c] += src_row[off + c] as f32 * w;
                        }
                        total_weight += w;
                    }
                }

                if total_weight > 0.0 {
                    for c in 0..4 {
                        dst_px[c] = (acc[c] / total_weight).round().clamp(0.0, 255.0) as u8;
                    }
                }
            }
        });
    }
}
