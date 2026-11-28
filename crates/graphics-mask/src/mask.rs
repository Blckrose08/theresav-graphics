use graphics_core::PixelBuffer;
use crate::error::{MaskError, MaskResult};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MaskType {
    #[default]
    Alpha,
    Luminance,
}

#[derive(Debug)]
pub struct AlphaMask {
    buffer: PixelBuffer,
    mask_type: MaskType,
    invert: bool,
}

impl AlphaMask {
    pub fn new(buffer: PixelBuffer, mask_type: MaskType, invert: bool) -> Self {
        Self {
            buffer,
            mask_type,
            invert,
        }
    }

    pub fn buffer(&self) -> &PixelBuffer {
        &self.buffer
    }

    pub fn buffer_mut(&mut self) -> &mut PixelBuffer {
        &mut self.buffer
    }

    pub fn width(&self) -> u32 {
        self.buffer.width()
    }

    pub fn height(&self) -> u32 {
        self.buffer.height()
    }

    /// Menerapkan mask ke target PixelBuffer
    pub fn apply(&self, target: &mut PixelBuffer) -> MaskResult<()> {
        let mw = self.buffer.width();
        let mh = self.buffer.height();
        let tw = target.width();
        let th = target.height();

        if mw != tw || mh != th {
            return Err(MaskError::DimensionMismatch {
                mask_w: mw,
                mask_h: mh,
                target_w: tw,
                target_h: th,
            });
        }

        let mask_type = self.mask_type;
        let invert = self.invert;
        let mask_buf = &self.buffer;

        target.par_for_each_row_mut(|y, target_row| {
            let mask_row = mask_buf.row(y).unwrap();
            let (target_chunks, _) = target_row.as_chunks_mut::<4>();
            let (mask_chunks, _) = mask_row.as_chunks::<4>();

            for (x, target_px) in target_chunks.iter_mut().enumerate() {
                let mask_px = &mask_chunks[x];

                let raw_val = match mask_type {
                    MaskType::Alpha => mask_px[3] as f32 / 255.0,
                    MaskType::Luminance => {
                        (mask_px[0] as f32 * 0.299 + mask_px[1] as f32 * 0.587 + mask_px[2] as f32 * 0.114) / 255.0
                    }
                };

                let factor = if invert { 1.0 - raw_val } else { raw_val };
                let current_a = target_px[3] as f32;
                target_px[3] = (current_a * factor).round().clamp(0.0, 255.0) as u8;
            }
        });

        Ok(())
    }
}
