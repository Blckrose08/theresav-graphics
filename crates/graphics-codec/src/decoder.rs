use std::io::Cursor;
use image::{ImageFormat as ImgFormat, ImageReader};
use graphics_core::{EngineContext, PixelBuffer, PixelFormat};
use graphics_memory::BufferLayout;
use graphics_security::SecurityLimits;

use crate::error::{CodecError, CodecResult};
use crate::format::ImageFormat;
use crate::metadata::ImageMetadata;

pub struct UnifiedDecoder;

impl UnifiedDecoder {
    /// Membaca metadata header tanpa melakukan dekompresi penuh citra ke memori.
    pub fn read_metadata(data: &[u8], limits: &SecurityLimits) -> CodecResult<ImageMetadata> {
        let detected = ImageFormat::detect_from_bytes(data)
            .ok_or_else(|| CodecError::UnsupportedFormat("Magic bytes tidak dikenali".to_string()))?;

        let cursor = Cursor::new(data);
        let reader = ImageReader::new(cursor)
            .with_guessed_format()
            .map_err(|e| CodecError::CorruptedHeader(e.to_string()))?;

        let (width, height) = reader
            .into_dimensions()
            .map_err(|e| CodecError::CorruptedHeader(format!("Gagal membaca dimensi header: {}", e)))?;

        // Validasi dimensi terhadap batas keamanan
        limits.validate_dimensions(width, height)?;

        Ok(ImageMetadata::new(width, height, detected))
    }

    /// Melakukan decode citra secara aman dengan proteksi dekompresi bom dan akuntansi memori terpusat.
    pub fn decode(data: &[u8], context: &EngineContext) -> CodecResult<(PixelBuffer, ImageMetadata)> {
        let metadata = Self::read_metadata(data, context.security_limits())?;
        let (width, height) = (metadata.width, metadata.height);

        // Validasi kebutuhan alokasi memori sebelum dekompresi
        let (_stride, total_size) = BufferLayout::validate_and_calculate_size(
            width,
            height,
            4, // Standar RGBA8
            1,
            Some(context.security_limits()),
        )?;

        // Alokasikan PixelBuffer melalui MemoryManager engine
        let mut pixel_buffer = PixelBuffer::new(width, height, PixelFormat::Rgba8, context.memory_manager())?;

        // Lakukan decode ke DynamicImage
        let cursor = Cursor::new(data);
        let dynamic_img = image::load(cursor, match metadata.format {
            ImageFormat::Png => ImgFormat::Png,
            ImageFormat::Jpeg => ImgFormat::Jpeg,
            ImageFormat::Webp => ImgFormat::WebP,
            ImageFormat::Gif => ImgFormat::Gif,
            ImageFormat::Bmp => ImgFormat::Bmp,
            ImageFormat::Tiff => ImgFormat::Tiff,
            _ => return Err(CodecError::UnsupportedFormat(format!("{:?}", metadata.format))),
        }).map_err(|e| CodecError::DecodeFailed {
            format: format!("{:?}", metadata.format),
            details: e.to_string(),
        })?;

        let rgba = dynamic_img.to_rgba8();
        let raw_pixels = rgba.as_raw();

        if raw_pixels.len() != total_size {
            return Err(CodecError::DecodeFailed {
                format: format!("{:?}", metadata.format),
                details: format!(
                    "Ukuran hasil decode ({} bytes) tidak sesuai kalkulasi buffer ({} bytes)",
                    raw_pixels.len(),
                    total_size
                ),
            });
        }

        // Salin data piksel RGBA8 ke buffer terkelola
        pixel_buffer.as_mut_slice().copy_from_slice(raw_pixels);

        Ok((pixel_buffer, metadata))
    }
}
