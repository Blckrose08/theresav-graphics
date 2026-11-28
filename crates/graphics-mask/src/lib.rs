pub mod error;
pub mod mask;

pub use error::{MaskError, MaskResult};
pub use mask::{AlphaMask, MaskType};

#[cfg(test)]
mod tests {
    use super::*;
    use graphics_core::{EngineContext, PixelBuffer, PixelFormat};
    use graphics_security::SecurityProfile;

    #[test]
    fn test_alpha_mask_application() {
        let ctx = EngineContext::new(SecurityProfile::Standard, None);
        let mut target = PixelBuffer::new(10, 10, PixelFormat::Rgba8, ctx.memory_manager()).unwrap();
        // Target: merah penuh alpha 255
        target.set_pixel(0, 0, &[255, 0, 0, 255]).unwrap();

        let mut mask_buf = PixelBuffer::new(10, 10, PixelFormat::Rgba8, ctx.memory_manager()).unwrap();
        // Mask: alpha 128 (50% transparansi)
        mask_buf.set_pixel(0, 0, &[0, 0, 0, 128]).unwrap();

        let mask = AlphaMask::new(mask_buf, MaskType::Alpha, false);
        mask.apply(&mut target).expect("Masking berhasil");

        // Alpha target harus berubah menjadi ~128
        let final_px = target.get_pixel(0, 0).unwrap();
        assert_eq!(final_px[0], 255);
        assert!((final_px[3] as i32 - 128).abs() <= 1);
    }
}
