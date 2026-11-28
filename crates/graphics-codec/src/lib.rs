pub mod decoder;
pub mod encoder;
pub mod error;
pub mod format;
pub mod metadata;
pub mod traits;

pub use decoder::UnifiedDecoder;
pub use encoder::UnifiedEncoder;
pub use error::{CodecError, CodecResult};
pub use format::ImageFormat;
pub use metadata::ImageMetadata;
pub use traits::{EncodeOptions, ImageDecoder, ImageEncoder};

#[cfg(test)]
mod tests {
    use super::*;
    use graphics_core::{EngineContext, PixelBuffer, PixelFormat};
    use graphics_security::SecurityProfile;

    #[test]
    fn test_format_detection_and_mime() {
        assert_eq!(ImageFormat::from_mime("image/png"), Some(ImageFormat::Png));
        assert_eq!(ImageFormat::from_mime("image/jpeg"), Some(ImageFormat::Jpeg));
        assert_eq!(ImageFormat::from_extension("webp"), Some(ImageFormat::Webp));
        assert_eq!(ImageFormat::from_extension(".jpg"), Some(ImageFormat::Jpeg));

        let png_bytes = [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, 0, 0, 0, 0];
        assert_eq!(ImageFormat::detect_from_bytes(&png_bytes), Some(ImageFormat::Png));
    }

    #[test]
    fn test_png_roundtrip_encode_decode() {
        let ctx = EngineContext::new(SecurityProfile::Standard, None);
        let mut buf = PixelBuffer::new(4, 4, PixelFormat::Rgba8, ctx.memory_manager()).unwrap();

        // Isi pixel dengan pola warna
        buf.set_pixel(0, 0, &[255, 0, 0, 255]).unwrap();
        buf.set_pixel(1, 1, &[0, 255, 0, 255]).unwrap();
        buf.set_pixel(2, 2, &[0, 0, 255, 255]).unwrap();
        buf.set_pixel(3, 3, &[255, 255, 0, 255]).unwrap();

        // Enkode ke PNG
        let png_bytes = UnifiedEncoder::encode(&buf, ImageFormat::Png, &EncodeOptions::default())
            .expect("Enkode PNG berhasil");
        assert!(!png_bytes.is_empty());

        // Dekode kembali
        let (decoded_buf, meta) = UnifiedDecoder::decode(&png_bytes, &ctx)
            .expect("Dekode PNG berhasil");

        assert_eq!(meta.width, 4);
        assert_eq!(meta.height, 4);
        assert_eq!(meta.format, ImageFormat::Png);

        assert_eq!(decoded_buf.get_pixel(0, 0).unwrap(), &[255, 0, 0, 255]);
        assert_eq!(decoded_buf.get_pixel(1, 1).unwrap(), &[0, 255, 0, 255]);
        assert_eq!(decoded_buf.get_pixel(2, 2).unwrap(), &[0, 0, 255, 255]);
        assert_eq!(decoded_buf.get_pixel(3, 3).unwrap(), &[255, 255, 0, 255]);
    }

    #[test]
    fn test_jpeg_encode_decode() {
        let ctx = EngineContext::new(SecurityProfile::Standard, None);
        let mut buf = PixelBuffer::new(8, 8, PixelFormat::Rgba8, ctx.memory_manager()).unwrap();

        // Beri warna latar putih penuh
        for y in 0..8 {
            for x in 0..8 {
                buf.set_pixel(x, y, &[255, 255, 255, 255]).unwrap();
            }
        }

        let jpeg_bytes = UnifiedEncoder::encode(&buf, ImageFormat::Jpeg, &EncodeOptions {
            quality: 90,
            speed: 5,
            lossless: false,
        }).expect("Enkode JPEG berhasil");

        let (decoded_buf, meta) = UnifiedDecoder::decode(&jpeg_bytes, &ctx)
            .expect("Dekode JPEG berhasil");

        assert_eq!(meta.width, 8);
        assert_eq!(meta.height, 8);
        assert_eq!(meta.format, ImageFormat::Jpeg);
        assert_eq!(decoded_buf.width(), 8);
    }

    #[test]
    fn test_bmp_encode_decode() {
        let ctx = EngineContext::new(SecurityProfile::Standard, None);
        let mut buf = PixelBuffer::new(2, 2, PixelFormat::Rgba8, ctx.memory_manager()).unwrap();
        buf.set_pixel(0, 0, &[100, 150, 200, 255]).unwrap();

        let bmp_bytes = UnifiedEncoder::encode(&buf, ImageFormat::Bmp, &EncodeOptions::default())
            .expect("Enkode BMP berhasil");

        let (decoded_buf, meta) = UnifiedDecoder::decode(&bmp_bytes, &ctx)
            .expect("Dekode BMP berhasil");

        assert_eq!(meta.width, 2);
        assert_eq!(meta.height, 2);
        assert_eq!(decoded_buf.get_pixel(0, 0).unwrap()[0], 100);
        assert_eq!(decoded_buf.get_pixel(0, 0).unwrap()[1], 150);
        assert_eq!(decoded_buf.get_pixel(0, 0).unwrap()[2], 200);
    }

    #[test]
    fn test_security_limits_rejects_decompression_bomb() {
        // Buat konteks dengan profil Hardened (maks 4096x4096px, 16 Megapiksel)
        let ctx = EngineContext::new(SecurityProfile::Hardened, None);

        // Uji coba data palsu dengan dimensi besar atau korup
        let invalid_header = [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, 0, 0];
        let res = UnifiedDecoder::decode(&invalid_header, &ctx);
        assert!(res.is_err());
    }
}
