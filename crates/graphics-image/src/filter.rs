use std::sync::Arc;
use graphics_core::{PixelBuffer, PixelFormat};
use graphics_memory::MemoryManager;
use crate::error::ImageResult;

pub struct ImageFilter;

impl ImageFilter {
    fn make_gaussian_kernel(sigma: f32) -> Vec<f32> {
        let s = sigma.max(0.1);
        let radius = (s * 3.0).ceil() as i32;
        let size = radius * 2 + 1;
        let mut kernel = Vec::with_capacity(size as usize);
        let two_sigma_sq = 2.0 * s * s;

        let mut sum = 0.0f32;
        for i in -radius..=radius {
            let val = (-((i * i) as f32) / two_sigma_sq).exp();
            kernel.push(val);
            sum += val;
        }

        for val in &mut kernel {
            *val /= sum;
        }

        kernel
    }

    pub fn blur(
        src: &PixelBuffer,
        sigma: f32,
        memory: &Arc<MemoryManager>,
    ) -> ImageResult<PixelBuffer> {
        if sigma <= 0.0 {
            return src.clone_in(memory).map_err(Into::into);
        }

        let kernel = Self::make_gaussian_kernel(sigma);
        let radius = (kernel.len() / 2) as i32;
        let r_usize = radius as usize;
        let w = src.width();
        let h = src.height();

        let mut temp = PixelBuffer::new(w, h, PixelFormat::Rgba8, memory)?;

        temp.par_for_each_row_mut(|y, row| {
            let src_row = src.row(y).unwrap();
            let (chunks, _) = row.as_chunks_mut::<4>();
            let end_interior = (w as usize).saturating_sub(r_usize);

            for (x, dst_px) in chunks.iter_mut().enumerate() {
                let mut acc0 = 0.0f32;
                let mut acc1 = 0.0f32;
                let mut acc2 = 0.0f32;
                let mut acc3 = 0.0f32;

                if x >= r_usize && x < end_interior {
                    // Fast path interior tanpa percabangan / boundary clamp
                    for (k_idx, &weight) in kernel.iter().enumerate() {
                        let sx = x + k_idx - r_usize;
                        let off = sx * 4;
                        acc0 += src_row[off] as f32 * weight;
                        acc1 += src_row[off + 1] as f32 * weight;
                        acc2 += src_row[off + 2] as f32 * weight;
                        acc3 += src_row[off + 3] as f32 * weight;
                    }
                } else {
                    for (k_idx, &weight) in kernel.iter().enumerate() {
                        let k_offset = k_idx as i32 - radius;
                        let sx = (x as i32 + k_offset).clamp(0, w as i32 - 1) as usize;
                        let off = sx * 4;
                        acc0 += src_row[off] as f32 * weight;
                        acc1 += src_row[off + 1] as f32 * weight;
                        acc2 += src_row[off + 2] as f32 * weight;
                        acc3 += src_row[off + 3] as f32 * weight;
                    }
                }

                dst_px[0] = acc0.round().clamp(0.0, 255.0) as u8;
                dst_px[1] = acc1.round().clamp(0.0, 255.0) as u8;
                dst_px[2] = acc2.round().clamp(0.0, 255.0) as u8;
                dst_px[3] = acc3.round().clamp(0.0, 255.0) as u8;
            }
        });

        let mut dst = PixelBuffer::new(w, h, PixelFormat::Rgba8, memory)?;

        dst.par_for_each_row_mut(|y, row| {
            let row_len = row.len();
            let mut acc = vec![0.0f32; row_len];

            for (k_idx, &weight) in kernel.iter().enumerate() {
                let k_offset = k_idx as i32 - radius;
                let sy = (y as i32 + k_offset).clamp(0, h as i32 - 1) as u32;
                let temp_row = temp.row(sy).unwrap();

                for (a, &b) in acc.iter_mut().zip(temp_row.iter()) {
                    *a += b as f32 * weight;
                }
            }

            for (dst_b, &a) in row.iter_mut().zip(acc.iter()) {
                *dst_b = a.round().clamp(0.0, 255.0) as u8;
            }
        });

        Ok(dst)
    }

    pub fn sharpen(
        src: &PixelBuffer,
        sigma: f32,
        amount: f32,
        memory: &Arc<MemoryManager>,
    ) -> ImageResult<PixelBuffer> {
        let s = if sigma <= 0.0 { 1.0 } else { sigma };
        let amt = if amount <= 0.0 { 1.5 } else { amount };

        let blurred = Self::blur(src, s, memory)?;
        let mut dst = PixelBuffer::new(src.width(), src.height(), PixelFormat::Rgba8, memory)?;

        dst.par_for_each_row_mut(|y, row| {
            let src_row = src.row(y).unwrap();
            let blurred_row = blurred.row(y).unwrap();
            let (dst_chunks, _) = row.as_chunks_mut::<4>();
            let (src_chunks, _) = src_row.as_chunks::<4>();
            let (blur_chunks, _) = blurred_row.as_chunks::<4>();

            for i in 0..dst_chunks.len() {
                let orig = &src_chunks[i];
                let blur = &blur_chunks[i];
                let out = &mut dst_chunks[i];

                for c in 0..3 {
                    let o = orig[c] as f32;
                    let b = blur[c] as f32;
                    let diff = o - b;
                    out[c] = (o + amt * diff).round().clamp(0.0, 255.0) as u8;
                }
                out[3] = orig[3];
            }
        });

        Ok(dst)
    }
}
