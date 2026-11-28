use graphics_core::PixelBuffer;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BlendMode {
    #[default]
    Normal,
    Multiply,
    Screen,
    Overlay,
    Darken,
    Lighten,
    Difference,
    Add,
    Subtract,
}

pub struct ImageCompositor;

impl ImageCompositor {
    #[inline]
    fn blend_channel(b: f32, s: f32, mode: BlendMode) -> f32 {
        match mode {
            BlendMode::Normal => s,
            BlendMode::Multiply => (b * s) / 255.0,
            BlendMode::Screen => 255.0 - ((255.0 - b) * (255.0 - s)) / 255.0,
            BlendMode::Overlay => {
                if b < 128.0 {
                    (2.0 * b * s) / 255.0
                } else {
                    255.0 - (2.0 * (255.0 - b) * (255.0 - s)) / 255.0
                }
            }
            BlendMode::Darken => b.min(s),
            BlendMode::Lighten => b.max(s),
            BlendMode::Difference => (b - s).abs(),
            BlendMode::Add => (b + s).min(255.0),
            BlendMode::Subtract => (b - s).max(0.0),
        }
    }

    /// Melakukan compositing overlay ke atas base PixelBuffer pada koordinat (dst_x, dst_y)
    pub fn composite(
        base: &mut PixelBuffer,
        overlay: &PixelBuffer,
        dst_x: i32,
        dst_y: i32,
        mode: BlendMode,
        opacity: f32,
    ) {
        let op = opacity.clamp(0.0, 1.0);
        if op <= 0.0 {
            return;
        }

        let bw = base.width() as i32;
        let bh = base.height() as i32;
        let ow = overlay.width() as i32;
        let oh = overlay.height() as i32;

        let start_y = dst_y.max(0);
        let end_y = (dst_y + oh).min(bh);
        let start_x = dst_x.max(0);
        let end_x = (dst_x + ow).min(bw);

        if start_y >= end_y || start_x >= end_x {
            return;
        }

        for y in start_y..end_y {
            let oy = (y - dst_y) as u32;
            let overlay_row = overlay.row(oy).unwrap();

            let base_row = base.row_mut(y as u32).unwrap();
            let (chunks, _) = base_row.as_chunks_mut::<4>();

            for x in start_x..end_x {
                let ox = (x - dst_x) as usize;
                let o_off = ox * 4;

                let src_r = overlay_row[o_off] as f32;
                let src_g = overlay_row[o_off + 1] as f32;
                let src_b = overlay_row[o_off + 2] as f32;
                let src_a = (overlay_row[o_off + 3] as f32 / 255.0) * op;

                if src_a <= 0.0 {
                    continue;
                }

                let dst_px = &mut chunks[x as usize];
                let dst_r = dst_px[0] as f32;
                let dst_g = dst_px[1] as f32;
                let dst_b = dst_px[2] as f32;
                let dst_a = dst_px[3] as f32 / 255.0;

                let blended_r = Self::blend_channel(dst_r, src_r, mode);
                let blended_g = Self::blend_channel(dst_g, src_g, mode);
                let blended_b = Self::blend_channel(dst_b, src_b, mode);

                let out_a = src_a + dst_a * (1.0 - src_a);
                if out_a > 0.0 {
                    let r = (blended_r * src_a + dst_r * dst_a * (1.0 - src_a)) / out_a;
                    let g = (blended_g * src_a + dst_g * dst_a * (1.0 - src_a)) / out_a;
                    let b = (blended_b * src_a + dst_b * dst_a * (1.0 - src_a)) / out_a;

                    dst_px[0] = r.round().clamp(0.0, 255.0) as u8;
                    dst_px[1] = g.round().clamp(0.0, 255.0) as u8;
                    dst_px[2] = b.round().clamp(0.0, 255.0) as u8;
                    dst_px[3] = (out_a * 255.0).round().clamp(0.0, 255.0) as u8;
                }
            }
        }
    }
}
