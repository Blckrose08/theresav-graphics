pub mod buffer;
pub mod color_space;
pub mod context;
pub mod error;
pub mod format;
pub mod traits;

pub use buffer::PixelBuffer;
pub use color_space::ColorSpace;
pub use context::EngineContext;
pub use error::{GraphicsError, GraphicsResult};
pub use format::PixelFormat;
pub use traits::{CanvasRenderer, ImageOperation};

#[cfg(test)]
mod tests {
    use super::*;
    use graphics_security::SecurityProfile;

    #[test]
    fn test_pixel_buffer_creation_and_pixel_access() {
        let ctx = EngineContext::new(SecurityProfile::Standard, None);
        let mut buf = PixelBuffer::new(10, 10, PixelFormat::Rgba8, ctx.memory_manager())
            .expect("Alokasi PixelBuffer 10x10 berhasil");

        assert_eq!(buf.width(), 10);
        assert_eq!(buf.height(), 10);
        assert_eq!(buf.format(), PixelFormat::Rgba8);

        // Pixel awal harus zeroed
        let p0 = buf.get_pixel(0, 0).unwrap();
        assert_eq!(p0, &[0, 0, 0, 0]);

        // Set pixel (5, 5) ke warna merah RGBA [255, 0, 0, 255]
        buf.set_pixel(5, 5, &[255, 0, 0, 255]).unwrap();
        let p5 = buf.get_pixel(5, 5).unwrap();
        assert_eq!(p5, &[255, 0, 0, 255]);

        // Cek baris ke-5
        let row5 = buf.row(5).unwrap();
        assert_eq!(row5.len(), 10 * 4);
        assert_eq!(&row5[5 * 4..5 * 4 + 4], &[255, 0, 0, 255]);

        // Akses di luar batas harus mengembalikan OutOfBounds
        assert!(buf.get_pixel(10, 5).is_err());
        assert!(buf.get_pixel(5, 10).is_err());
    }

    #[test]
    fn test_pixel_buffer_memory_tracking_and_clone() {
        let ctx = EngineContext::new(SecurityProfile::Standard, Some(1024 * 1024)); // 1MB limit
        let mem = ctx.memory_manager();

        let initial_alloc = mem.allocated_bytes();
        assert_eq!(initial_alloc, 0);

        let buf = PixelBuffer::new(100, 100, PixelFormat::Rgba8, mem).unwrap();
        let buf_size = 100 * 100 * 4;
        assert_eq!(mem.allocated_bytes(), buf_size as u64);

        let buf_clone = buf.clone_in(mem).unwrap();
        assert_eq!(mem.allocated_bytes(), (buf_size * 2) as u64);

        drop(buf_clone);
        assert_eq!(mem.allocated_bytes(), buf_size as u64);

        drop(buf);
        assert_eq!(mem.allocated_bytes(), 0);
    }

    #[test]
    fn test_rayon_parallel_processing_and_bytemuck_cast() {
        let ctx = EngineContext::new(SecurityProfile::Standard, None);
        let mut buf = PixelBuffer::new(50, 50, PixelFormat::Rgba8, ctx.memory_manager()).unwrap();

        // Mutasi paralel setiap baris dengan warna biru RGBA [0, 0, 255, 255]
        buf.par_for_each_row_mut(|_y, row| {
            let (chunks, _) = row.as_chunks_mut::<4>();
            for pixel in chunks {
                pixel[0] = 0;
                pixel[1] = 0;
                pixel[2] = 255;
                pixel[3] = 255;
            }
        });

        // Verifikasi hasil dengan bytemuck cast ke array [u8; 4]
        let pixels: &[[u8; 4]] = buf.try_cast_pixels().unwrap();
        assert_eq!(pixels.len(), 50 * 50);
        assert_eq!(pixels[0], [0, 0, 255, 255]);
        assert_eq!(pixels[2499], [0, 0, 255, 255]);
    }
}
