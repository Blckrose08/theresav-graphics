use graphics_core::PixelBuffer;

pub struct ColorOps;

impl ColorOps {
    /// Mengubah citra ke skala abu-abu (grayscale / greyscale) menggunakan bobot luminansi ITU-R BT.601
    pub fn grayscale(buffer: &mut PixelBuffer) {
        buffer.par_for_each_row_mut(|_y, row| {
            let (chunks, _) = row.as_chunks_mut::<4>();
            for px in chunks {
                // Y = 0.299*R + 0.587*G + 0.114*B
                let gray = (px[0] as f32 * 0.299 + px[1] as f32 * 0.587 + px[2] as f32 * 0.114)
                    .round()
                    .clamp(0.0, 255.0) as u8;
                px[0] = gray;
                px[1] = gray;
                px[2] = gray;
            }
        });
    }

    /// Membalikkan warna citra (invert)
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

    /// Mengatur kecerahan (brightness) citra dengan faktor pengali
    pub fn brightness(buffer: &mut PixelBuffer, factor: f32) {
        let f = factor.max(0.0);
        buffer.par_for_each_row_mut(|_y, row| {
            let (chunks, _) = row.as_chunks_mut::<4>();
            for px in chunks {
                px[0] = (px[0] as f32 * f).round().clamp(0.0, 255.0) as u8;
                px[1] = (px[1] as f32 * f).round().clamp(0.0, 255.0) as u8;
                px[2] = (px[2] as f32 * f).round().clamp(0.0, 255.0) as u8;
            }
        });
    }

    /// Mengatur kontras citra
    pub fn contrast(buffer: &mut PixelBuffer, factor: f32) {
        let f = factor.max(0.0);
        buffer.par_for_each_row_mut(|_y, row| {
            let (chunks, _) = row.as_chunks_mut::<4>();
            for px in chunks {
                for channel in px.iter_mut().take(3) {
                    let v = *channel as f32;
                    let adjusted = (v - 128.0) * f + 128.0;
                    *channel = adjusted.round().clamp(0.0, 255.0) as u8;
                }
            }
        });
    }

    /// Koreksi gamma
    pub fn gamma(buffer: &mut PixelBuffer, factor: f32) {
        if factor <= 0.0 {
            return;
        }
        let inv_gamma = 1.0 / factor;
        // Buat lookup table 256 nilai untuk kecepatan tinggi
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

    /// Memberikan efek tint warna (r, g, b dalam skala 0..255)
    pub fn tint(buffer: &mut PixelBuffer, r: u8, g: u8, b: u8) {
        let tr = r as f32 / 255.0;
        let tg = g as f32 / 255.0;
        let tb = b as f32 / 255.0;

        buffer.par_for_each_row_mut(|_y, row| {
            let (chunks, _) = row.as_chunks_mut::<4>();
            for px in chunks {
                px[0] = (px[0] as f32 * tr).round().clamp(0.0, 255.0) as u8;
                px[1] = (px[1] as f32 * tg).round().clamp(0.0, 255.0) as u8;
                px[2] = (px[2] as f32 * tb).round().clamp(0.0, 255.0) as u8;
            }
        });
    }

    /// Mengatur transparansi keseluruhan citra (opacity)
    pub fn opacity(buffer: &mut PixelBuffer, factor: f32) {
        let f = factor.clamp(0.0, 1.0);
        buffer.par_for_each_row_mut(|_y, row| {
            let (chunks, _) = row.as_chunks_mut::<4>();
            for px in chunks {
                px[3] = (px[3] as f32 * f).round().clamp(0.0, 255.0) as u8;
            }
        });
    }

    /// Mengurangi kedalaman warna (posterize)
    pub fn posterize(buffer: &mut PixelBuffer, levels: u8) {
        let l = levels.max(2) as f32;
        let step = 255.0 / (l - 1.0);

        buffer.par_for_each_row_mut(|_y, row| {
            let (chunks, _) = row.as_chunks_mut::<4>();
            for px in chunks {
                for channel in px.iter_mut().take(3) {
                    let v = *channel as f32;
                    *channel = ((v / step).round() * step).clamp(0.0, 255.0) as u8;
                }
            }
        });
    }

    /// Memberikan efek mosaik piksel (pixelate)
    pub fn pixelate(buffer: &mut PixelBuffer, size: u32) {
        let block_size = size.max(1);
        if block_size <= 1 {
            return;
        }

        let w = buffer.width();
        let h = buffer.height();

        for by in (0..h).step_by(block_size as usize) {
            let bh = block_size.min(h - by);
            for bx in (0..w).step_by(block_size as usize) {
                let bw = block_size.min(w - bx);

                // Hitung rata-rata warna blok
                let mut sum = [0u64; 4];
                let count = (bw * bh) as u64;

                for y in by..by + bh {
                    for x in bx..bx + bw {
                        let px = buffer.get_pixel(x, y).unwrap();
                        for c in 0..4 {
                            sum[c] += px[c] as u64;
                        }
                    }
                }

                let avg = [
                    (sum[0] / count) as u8,
                    (sum[1] / count) as u8,
                    (sum[2] / count) as u8,
                    (sum[3] / count) as u8,
                ];

                for y in by..by + bh {
                    for x in bx..bx + bw {
                        buffer.set_pixel(x, y, &avg).unwrap();
                    }
                }
            }
        }
    }
}
