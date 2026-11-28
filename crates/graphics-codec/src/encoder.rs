use std::io::Cursor;
use image::{ExtendedColorType, ImageEncoder as _};
use image::codecs::bmp::BmpEncoder;
use image::codecs::jpeg::JpegEncoder;
use image::codecs::png::PngEncoder;
use image::codecs::tiff::TiffEncoder;
use image::codecs::webp::WebPEncoder;
use graphics_core::{PixelBuffer, PixelFormat};

use crate::error::{CodecError, CodecResult};
use crate::format::ImageFormat;
use crate::traits::EncodeOptions;

pub struct UnifiedEncoder;

impl UnifiedEncoder {
    pub fn encode(
        buffer: &PixelBuffer,
        format: ImageFormat,
        options: &EncodeOptions,
    ) -> CodecResult<Vec<u8>> {
        if buffer.format() != PixelFormat::Rgba8 {
            return Err(CodecError::EncodeFailed {
                format: format!("{:?}", format),
                details: "Saat ini encoding hanya mendukung PixelFormat::Rgba8".to_string(),
            });
        }

        let width = buffer.width();
        let height = buffer.height();
        let data = buffer.as_slice();

        let mut output = Vec::new();

        match format {
            ImageFormat::Png => {
                let encoder = PngEncoder::new(&mut output);
                encoder
                    .write_image(data, width, height, ExtendedColorType::Rgba8)
                    .map_err(|e| CodecError::EncodeFailed {
                        format: "PNG".to_string(),
                        details: e.to_string(),
                    })?;
            }
            ImageFormat::Jpeg => {
                let quality = options.quality.clamp(1, 100);
                let pixel_count = (width as usize)
                    .checked_mul(height as usize)
                    .ok_or(graphics_memory::MemoryError::CalculationOverflow)?;

                let mut rgb_data = Vec::with_capacity(pixel_count * 3);
                let (chunks, _) = data.as_chunks::<4>();
                for chunk in chunks {
                    let r = chunk[0] as u16;
                    let g = chunk[1] as u16;
                    let b = chunk[2] as u16;
                    let a = chunk[3] as u16;

                    if a == 255 {
                        rgb_data.push(r as u8);
                        rgb_data.push(g as u8);
                        rgb_data.push(b as u8);
                    } else if a == 0 {
                        rgb_data.push(255);
                        rgb_data.push(255);
                        rgb_data.push(255);
                    } else {
                        let inv_a = 255 - a;
                        let out_r = ((r * a + 255 * inv_a + 127) / 255) as u8;
                        let out_g = ((g * a + 255 * inv_a + 127) / 255) as u8;
                        let out_b = ((b * a + 255 * inv_a + 127) / 255) as u8;
                        rgb_data.push(out_r);
                        rgb_data.push(out_g);
                        rgb_data.push(out_b);
                    }
                }

                let mut encoder = JpegEncoder::new_with_quality(&mut output, quality);
                encoder
                    .encode(&rgb_data, width, height, ExtendedColorType::Rgb8)
                    .map_err(|e| CodecError::EncodeFailed {
                        format: "JPEG".to_string(),
                        details: e.to_string(),
                    })?;
            }
            ImageFormat::Bmp => {
                let mut encoder = BmpEncoder::new(&mut output);
                encoder
                    .encode(data, width, height, ExtendedColorType::Rgba8)
                    .map_err(|e| CodecError::EncodeFailed {
                        format: "BMP".to_string(),
                        details: e.to_string(),
                    })?;
            }
            ImageFormat::Tiff => {
                let encoder = TiffEncoder::new(Cursor::new(&mut output));
                encoder
                    .write_image(data, width, height, ExtendedColorType::Rgba8)
                    .map_err(|e| CodecError::EncodeFailed {
                        format: "TIFF".to_string(),
                        details: e.to_string(),
                    })?;
            }
            ImageFormat::Webp => {
                let encoder = WebPEncoder::new_lossless(&mut output);
                encoder
                    .encode(data, width, height, ExtendedColorType::Rgba8)
                    .map_err(|e| CodecError::EncodeFailed {
                        format: "WebP".to_string(),
                        details: e.to_string(),
                    })?;
            }
            _ => {
                return Err(CodecError::UnsupportedFormat(format!(
                    "Format {:?} belum didukung untuk encoding",
                    format
                )));
            }
        }

        Ok(output)
    }
}
