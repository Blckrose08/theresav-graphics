pub mod color_ops;
pub mod composite;
pub mod error;
pub mod filter;
pub mod geometry;
pub mod pipeline;
pub mod resize;

pub use color_ops::ColorOps;
pub use composite::{BlendMode, ImageCompositor};
pub use error::{ImageProcessingError, ImageResult};
pub use filter::ImageFilter;
pub use geometry::ImageGeometry;
pub use pipeline::Image;
pub use resize::{ImageResizer, ResizeFilter};

#[cfg(test)]
mod tests {
    use super::*;
    use graphics_codec::ImageFormat;
    use graphics_core::EngineContext;
    use graphics_security::SecurityProfile;

    #[test]
    fn test_image_creation_and_resize() {
        let ctx = EngineContext::new(SecurityProfile::Standard, None);
        let mut img = Image::new(100, 100, ctx).unwrap();
        img.buffer_mut().set_pixel(50, 50, &[255, 0, 0, 255]).unwrap();

        // Resize bilinear ke 50x50
        let resized = img.resize(50, 50, ResizeFilter::Bilinear).unwrap();
        assert_eq!(resized.width(), 50);
        assert_eq!(resized.height(), 50);
    }

    #[test]
    fn test_crop_and_flip_flop() {
        let ctx = EngineContext::new(SecurityProfile::Standard, None);
        let mut img = Image::new(10, 10, ctx).unwrap();
        img.buffer_mut().set_pixel(2, 2, &[10, 20, 30, 255]).unwrap();

        let cropped = img.crop(2, 2, 4, 4).unwrap();
        assert_eq!(cropped.width(), 4);
        assert_eq!(cropped.height(), 4);
        assert_eq!(cropped.buffer().get_pixel(0, 0).unwrap(), &[10, 20, 30, 255]);

        let mut test_flip = cropped;
        test_flip.flip();
        test_flip.flop();
        assert_eq!(test_flip.width(), 4);
    }

    #[test]
    fn test_rotate90_180_270() {
        let ctx = EngineContext::new(SecurityProfile::Standard, None);
        let mut img = Image::new(4, 2, ctx).unwrap();
        img.buffer_mut().set_pixel(0, 0, &[1, 2, 3, 255]).unwrap();

        let rot90 = img.rotate90().unwrap();
        assert_eq!(rot90.width(), 2);
        assert_eq!(rot90.height(), 4);

        let rot180 = rot90.rotate180().unwrap();
        assert_eq!(rot180.width(), 2);
        assert_eq!(rot180.height(), 4);
    }

    #[test]
    fn test_color_operations() {
        let ctx = EngineContext::new(SecurityProfile::Standard, None);
        let mut img = Image::new(2, 2, ctx).unwrap();
        img.buffer_mut().set_pixel(0, 0, &[100, 150, 200, 255]).unwrap();

        img.grayscale();
        let gray_val = img.buffer().get_pixel(0, 0).unwrap()[0];
        // R, G, B harus bernilai identik setelah grayscale
        assert_eq!(img.buffer().get_pixel(0, 0).unwrap()[1], gray_val);
        assert_eq!(img.buffer().get_pixel(0, 0).unwrap()[2], gray_val);

        img.invert();
        assert_eq!(img.buffer().get_pixel(0, 0).unwrap()[0], 255 - gray_val);

        img.brightness(1.2);
        img.contrast(1.1);
        img.gamma(1.0);
        img.opacity(0.8);
    }

    #[test]
    fn test_gaussian_blur_and_sharpen() {
        let ctx = EngineContext::new(SecurityProfile::Standard, None);
        let mut img = Image::new(20, 20, ctx).unwrap();

        // Buat pola kontras
        for y in 5..15 {
            for x in 5..15 {
                img.buffer_mut().set_pixel(x, y, &[255, 255, 255, 255]).unwrap();
            }
        }

        let blurred = img.blur(1.5).unwrap();
        assert_eq!(blurred.width(), 20);
        assert_eq!(blurred.height(), 20);

        let sharpened = blurred.sharpen(1.0, 1.5).unwrap();
        assert_eq!(sharpened.width(), 20);
    }

    #[test]
    fn test_composite_and_pipeline() {
        let ctx = EngineContext::new(SecurityProfile::Standard, None);
        let mut base = Image::new(20, 20, ctx.clone()).unwrap();
        let mut overlay = Image::new(10, 10, ctx).unwrap();

        for y in 0..10 {
            for x in 0..10 {
                overlay.buffer_mut().set_pixel(x, y, &[255, 0, 0, 128]).unwrap();
            }
        }

        base.composite(overlay.buffer(), 5, 5, BlendMode::Normal, 1.0);

        // Eksekusi pipeline fluent Jimp/Sharp
        let png_bytes = base
            .grayscale()
            .brightness(1.05)
            .to_buffer(ImageFormat::Png, None)
            .expect("Pipeline to_buffer PNG sukses");

        assert!(!png_bytes.is_empty());
    }
}
