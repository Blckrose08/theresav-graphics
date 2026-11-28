pub mod error;
pub mod frame;
pub mod gif;

pub use error::{AnimationError, AnimationResult};
pub use frame::AnimationFrame;
pub use gif::AnimatedGif;

#[cfg(test)]
mod tests {
    use super::*;
    use graphics_core::{EngineContext, PixelBuffer, PixelFormat};
    use graphics_security::SecurityProfile;

    #[test]
    fn test_animated_gif_encode_and_decode() {
        let ctx = EngineContext::new(SecurityProfile::Standard, None);

        // Buat 2 frame animasi
        let mut f1_buf = PixelBuffer::new(10, 10, PixelFormat::Rgba8, ctx.memory_manager()).unwrap();
        f1_buf.set_pixel(0, 0, &[255, 0, 0, 255]).unwrap();

        let mut f2_buf = PixelBuffer::new(10, 10, PixelFormat::Rgba8, ctx.memory_manager()).unwrap();
        f2_buf.set_pixel(0, 0, &[0, 255, 0, 255]).unwrap();

        let frames = vec![
            AnimationFrame::new(f1_buf, 100),
            AnimationFrame::new(f2_buf, 200),
        ];

        // Enkode ke GIF animasi
        let gif_bytes = AnimatedGif::encode_frames(&frames).expect("Enkode GIF animasi sukses");
        assert!(!gif_bytes.is_empty());

        // Dekode kembali
        let decoded_frames = AnimatedGif::decode_frames(&gif_bytes, &ctx)
            .expect("Dekode GIF animasi sukses");

        assert_eq!(decoded_frames.len(), 2);
        assert_eq!(decoded_frames[0].buffer.width(), 10);
        assert_eq!(decoded_frames[0].buffer.height(), 10);
    }
}
