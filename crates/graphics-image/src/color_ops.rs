use graphics_core::PixelBuffer;

pub struct ColorOps;

impl ColorOps {
    pub fn grayscale(buffer: &mut PixelBuffer) {
        buffer.par_for_each_row_mut(|_y, row| {
            let (chunks, _) = row.as_chunks_mut::<4>();
            for px in chunks {
                let gray = ((px[0] as u32 * 19595 + px[1] as u32 * 38470 + px[2] as u32 * 7471 + 32768) >> 16) as u8;
                px[0] = gray;
                px[1] = gray;
                px[2] = gray;
            }
        });
    }

    pub fn invert(buffer: &mut PixelBuffer) {
        buffer.par_for_each_row_mut(|_y, row| {
            let (chunks, _) = row.as_chunks_mut::<4>();
            for px in chunks {
                px[0] = 255 - px[0];
                px[1] = 255 - px[1];
                px[2] = 255 - px[2];
            }
        });
    }

    pub fn brightness(buffer: &mut PixelBuffer, factor: f32) {
        let f = factor.max(0.0);
        let mut lut = [0u8; 256];
        for (i, val) in lut.iter_mut().enumerate() {
            *val = (i as f32 * f).round().clamp(0.0, 255.0) as u8;
        }

        buffer.par_for_each_row_mut(|_y, row| {
            let (chunks, _) = row.as_chunks_mut::<4>();
            for px in chunks {
                px[0] = lut[px[0] as usize];
                px[1] = lut[px[1] as usize];
                px[2] = lut[px[2] as usize];
            }
        });
    }

    pub fn contrast(buffer: &mut PixelBuffer, factor: f32) {
        let f = factor.max(0.0);
        let mut lut = [0u8; 256];
        for (i, val) in lut.iter_mut().enumerate() {
            let adjusted = (i as f32 - 128.0) * f + 128.0;
            *val = adjusted.round().clamp(0.0, 255.0) as u8;
        }

        buffer.par_for_each_row_mut(|_y, row| {
            let (chunks, _) = row.as_chunks_mut::<4>();
            for px in chunks {
                px[0] = lut[px[0] as usize];
                px[1] = lut[px[1] as usize];
                px[2] = lut[px[2] as usize];
            }
        });
    }

    pub fn gamma(buffer: &mut PixelBuffer, factor: f32) {
        if factor <= 0.0 {
            return;
        }
        let inv_gamma = 1.0 / factor;
        let mut lut = [0u8; 256];
        for (i, val) in lut.iter_mut().enumerate() {
            let norm = i as f32 / 255.0;
            *val = (norm.powf(inv_gamma) * 255.0).round().clamp(0.0, 255.0) as u8;
        }

        buffer.par_for_each_row_mut(|_y, row| {
            let (chunks, _) = row.as_chunks_mut::<4>();
            for px in chunks {
                px[0] = lut[px[0] as usize];
                px[1] = lut[px[1] as usize];
                px[2] = lut[px[2] as usize];
            }
        });
    }

    pub fn tint(buffer: &mut PixelBuffer, r: u8, g: u8, b: u8) {
        let tr = r as f32 / 255.0;
        let tg = g as f32 / 255.0;
        let tb = b as f32 / 255.0;

        let mut lut_r = [0u8; 256];
        let mut lut_g = [0u8; 256];
        let mut lut_b = [0u8; 256];
        for i in 0..256 {
            lut_r[i] = (i as f32 * tr).round().clamp(0.0, 255.0) as u8;
            lut_g[i] = (i as f32 * tg).round().clamp(0.0, 255.0) as u8;
            lut_b[i] = (i as f32 * tb).round().clamp(0.0, 255.0) as u8;
        }

        buffer.par_for_each_row_mut(|_y, row| {
            let (chunks, _) = row.as_chunks_mut::<4>();
            for px in chunks {
                px[0] = lut_r[px[0] as usize];
                px[1] = lut_g[px[1] as usize];
                px[2] = lut_b[px[2] as usize];
            }
        });
    }

    pub fn opacity(buffer: &mut PixelBuffer, factor: f32) {
        let f = factor.clamp(0.0, 1.0);
        let mut lut = [0u8; 256];
        for (i, val) in lut.iter_mut().enumerate() {
            *val = (i as f32 * f).round().clamp(0.0, 255.0) as u8;
        }

        buffer.par_for_each_row_mut(|_y, row| {
            let (chunks, _) = row.as_chunks_mut::<4>();
            for px in chunks {
                px[3] = lut[px[3] as usize];
            }
        });
    }

    pub fn posterize(buffer: &mut PixelBuffer, levels: u8) {
        let l = levels.max(2) as f32;
        let step = 255.0 / (l - 1.0);
        let mut lut = [0u8; 256];
        for (i, val) in lut.iter_mut().enumerate() {
            *val = ((i as f32 / step).round() * step).round().clamp(0.0, 255.0) as u8;
        }

        buffer.par_for_each_row_mut(|_y, row| {
            let (chunks, _) = row.as_chunks_mut::<4>();
            for px in chunks {
                px[0] = lut[px[0] as usize];
                px[1] = lut[px[1] as usize];
                px[2] = lut[px[2] as usize];
            }
        });
    }

    #[allow(clippy::manual_checked_ops)]
    pub fn pixelate(buffer: &mut PixelBuffer, block_size: u32) {
        let size = block_size.max(1);
        if size <= 1 {
            return;
        }

        let w = buffer.width();
        let h = buffer.height();

        for by in (0..h).step_by(size as usize) {
            let block_h = size.min(h - by);
            for bx in (0..w).step_by(size as usize) {
                let block_w = size.min(w - bx);

                let mut r_sum = 0u64;
                let mut g_sum = 0u64;
                let mut b_sum = 0u64;
                let mut a_sum = 0u64;
                let mut count = 0u64;

                for py in by..(by + block_h) {
                    let row = buffer.row(py).unwrap();
                    let (chunks, _) = row.as_chunks::<4>();
                    for px in &chunks[bx as usize..(bx + block_w) as usize] {
                        r_sum += px[0] as u64;
                        g_sum += px[1] as u64;
                        b_sum += px[2] as u64;
                        a_sum += px[3] as u64;
                        count += 1;
                    }
                }

                if count > 0 {
                    let avg = [
                        (r_sum / count) as u8,
                        (g_sum / count) as u8,
                        (b_sum / count) as u8,
                        (a_sum / count) as u8,
                    ];

                    for py in by..(by + block_h) {
                        let row = buffer.row_mut(py).unwrap();
                        let (chunks, _) = row.as_chunks_mut::<4>();
                        for px in &mut chunks[bx as usize..(bx + block_w) as usize] {
                            *px = avg;
                        }
                    }
                }
            }
        }
    }
}
