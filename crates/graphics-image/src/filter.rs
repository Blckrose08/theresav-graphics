use std::sync::Arc;
use graphics_core::{PixelBuffer, PixelFormat};
use graphics_memory::MemoryManager;
use crate::error::ImageResult;

pub struct ImageFilter;

impl ImageFilter {
    /// Membuat kernel 1D Gaussian berdasarkan sigma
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

        // Normalisasi kernel agar total bobot = 1.0
        for val in &mut kernel {
            *val /= sum;
        }

        kernel
    }

    /// Melakukan Gaussian Blur berkinerja tinggi menggunakan separable convolution 2-pass (horizontal & vertikal)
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
        let w = src.width();
        let h = src.height();

        // Pass 1: Horizontal Blur ke buffer sementara
        let mut temp = PixelBuffer::new(w, h, PixelFormat::Rgba8, memory)?;

        temp.par_for_each_row_mut(|y, row| {
            let src_row = src.row(y).unwrap();
            let (chunks, _) = row.as_chunks_mut::<4>();

            for (x, dst_px) in chunks.iter_mut().enumerate() {
                let mut acc = [0.0f32; 4];
                for (k_idx, &weight) in kernel.iter().enumerate() {
                    let k_offset = k_idx as i32 - radius;
                    let sx = (x as i32 + k_offset).clamp(0, w as i32 - 1) as usize;
                    let off = sx * 4;

                    for c in 0..4 {
                        acc[c] += src_row[off + c] as f32 * weight;
                    }
                }

                for c in 0..4 {
                    dst_px[c] = acc[c].round().clamp(0.0, 255.0) as u8;
                }
            }
        });

        // Pass 2: Vertikal Blur dari buffer sementara ke buffer hasil
        let mut dst = PixelBuffer::new(w, h, PixelFormat::Rgba8, memory)?;

        dst.par_for_each_row_mut(|y, row| {
            let (chunks, _) = row.as_chunks_mut::<4>();

            for (x, dst_px) in chunks.iter_mut().enumerate() {
                let mut acc = [0.0f32; 4];
                for (k_idx, &weight) in kernel.iter().enumerate() {
                    let k_offset = k_idx as i32 - radius;
                    let sy = (y as i32 + k_offset).clamp(0, h as i32 - 1) as u32;
                    let temp_row = temp.row(sy).unwrap();
                    let off = x * 4;

                    for c in 0..4 {
                        acc[c] += temp_row[off + c] as f32 * weight;
                    }
                }

                for c in 0..4 {
                    dst_px[c] = acc[c].round().clamp(0.0, 255.0) as u8;
                }
            }
        });

        Ok(dst)
    }

    /// Penajaman citra (Sharpen) menggunakan unsharp mask
    pub fn sharpen(
        src: &PixelBuffer,
        sigma: f32,
        amount: f32,
        memory: &Arc<MemoryManager>,
    ) -> ImageResult<PixelBuffer> {
        let s = if sigma <= 0.0 { 1.0 } else { sigma };
        let amt = if amount <= 0.0 { 1.5 } else { amount };

        let blurred = Self::blur(src, s, memory)?;
        let mut dst = src.clone_in(memory)?;

        dst.par_for_each_row_mut(|y, row| {
            let blurred_row = blurred.row(y).unwrap();
            let (chunks, _) = row.as_chunks_mut::<4>();

            for (x, dst_px) in chunks.iter_mut().enumerate() {
                let off = x * 4;
                for c in 0..3 {
                    let orig = dst_px[c] as f32;
                    let blur_val = blurred_row[off + c] as f32;
                    let diff = orig - blur_val;
                    let sharp = orig + amt * diff;
                    dst_px[c] = sharp.round().clamp(0.0, 255.0) as u8;
                }
            }
        });

        Ok(dst)
    }
}
