use std::sync::Arc;
use graphics_core::PixelBuffer;
use graphics_memory::MemoryManager;
use crate::error::{ImageProcessingError, ImageResult};

pub struct ImageGeometry;

impl ImageGeometry {
    /// Memotong area citra tertentu (crop / extract)
    pub fn crop(
        src: &PixelBuffer,
        x: u32,
        y: u32,
        width: u32,
        height: u32,
        memory: &Arc<MemoryManager>,
    ) -> ImageResult<PixelBuffer> {
        let sw = src.width();
        let sh = src.height();

        if width == 0 || height == 0 {
            return Err(ImageProcessingError::InvalidTargetDimensions { w: width, h: height });
        }

        let max_x = x.checked_add(width).ok_or(ImageProcessingError::InvalidCropBounds {
            x, y, w: width, h: height, img_w: sw, img_h: sh,
        })?;
        let max_y = y.checked_add(height).ok_or(ImageProcessingError::InvalidCropBounds {
            x, y, w: width, h: height, img_w: sw, img_h: sh,
        })?;

        if max_x > sw || max_y > sh {
            return Err(ImageProcessingError::InvalidCropBounds {
                x, y, w: width, h: height, img_w: sw, img_h: sh,
            });
        }

        let mut dst = PixelBuffer::new(width, height, src.format(), memory)?;
        let bpp = src.format().bytes_per_pixel();
        let row_bytes = width as usize * bpp;

        dst.par_for_each_row_mut(|dy, dst_row| {
            let sy = y + dy;
            let src_row = src.row(sy).unwrap();
            let start = x as usize * bpp;
            dst_row[..row_bytes].copy_from_slice(&src_row[start..start + row_bytes]);
        });

        Ok(dst)
    }

    /// Membalik citra secara vertikal (flip)
    pub fn flip(buffer: &mut PixelBuffer) {
        let h = buffer.height();
        let half_h = h / 2;

        for y in 0..half_h {
            let opp_y = h - 1 - y;
            let row_bytes = buffer.width() as usize * buffer.format().bytes_per_pixel();

            // Lakukan swap baris dengan copy sementara
            let mut tmp = vec![0u8; row_bytes];
            tmp.copy_from_slice(buffer.row(y).unwrap());

            let opp_data = buffer.row(opp_y).unwrap().to_vec();
            buffer.row_mut(y).unwrap().copy_from_slice(&opp_data);
            buffer.row_mut(opp_y).unwrap().copy_from_slice(&tmp);
        }
    }

    /// Membalik citra secara horizontal (flop)
    pub fn flop(buffer: &mut PixelBuffer) {
        let bpp = buffer.format().bytes_per_pixel();
        buffer.par_for_each_row_mut(|_y, row| {
            let width = row.len() / bpp;
            let half_w = width / 2;
            for x in 0..half_w {
                let opp_x = width - 1 - x;
                let off1 = x * bpp;
                let off2 = opp_x * bpp;
                for c in 0..bpp {
                    row.swap(off1 + c, off2 + c);
                }
            }
        });
    }

    /// Memutar citra 90 derajat searah jarum jam
    pub fn rotate90(src: &PixelBuffer, memory: &Arc<MemoryManager>) -> ImageResult<PixelBuffer> {
        let sw = src.width();
        let sh = src.height();
        let mut dst = PixelBuffer::new(sh, sw, src.format(), memory)?;
        let bpp = src.format().bytes_per_pixel();

        dst.par_for_each_row_mut(|dy, dst_row| {
            // dy di dst berkorespondensi dengan x di src
            let sx = dy;
            for (dx, chunk) in dst_row.chunks_exact_mut(bpp).enumerate() {
                let sy = sh - 1 - dx as u32;
                let src_px = src.get_pixel(sx, sy).unwrap();
                chunk.copy_from_slice(src_px);
            }
        });

        Ok(dst)
    }

    /// Memutar citra 180 derajat
    pub fn rotate180(src: &PixelBuffer, memory: &Arc<MemoryManager>) -> ImageResult<PixelBuffer> {
        let mut dst = src.clone_in(memory)?;
        Self::flip(&mut dst);
        Self::flop(&mut dst);
        Ok(dst)
    }

    /// Memutar citra 270 derajat searah jarum jam
    pub fn rotate270(src: &PixelBuffer, memory: &Arc<MemoryManager>) -> ImageResult<PixelBuffer> {
        let sw = src.width();
        let sh = src.height();
        let mut dst = PixelBuffer::new(sh, sw, src.format(), memory)?;
        let bpp = src.format().bytes_per_pixel();

        dst.par_for_each_row_mut(|dy, dst_row| {
            let sx = sw - 1 - dy;
            for (dx, chunk) in dst_row.chunks_exact_mut(bpp).enumerate() {
                let sy = dx as u32;
                let src_px = src.get_pixel(sx, sy).unwrap();
                chunk.copy_from_slice(src_px);
            }
        });

        Ok(dst)
    }
}
