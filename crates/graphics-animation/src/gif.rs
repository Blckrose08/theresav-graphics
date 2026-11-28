use std::io::Cursor;
use image::codecs::gif::{GifDecoder, GifEncoder};
use image::{AnimationDecoder, Frame, RgbaImage};
use graphics_core::{EngineContext, PixelBuffer, PixelFormat};
use crate::error::{AnimationError, AnimationResult};
use crate::frame::AnimationFrame;

pub struct AnimatedGif;

impl AnimatedGif {
    /// Melakukan decode seluruh frame GIF animasi secara aman dengan penegakan kuota frame keamanan
    pub fn decode_frames(data: &[u8], context: &EngineContext) -> AnimationResult<Vec<AnimationFrame>> {
        let cursor = Cursor::new(data);
        let decoder = GifDecoder::new(cursor).map_err(|e| AnimationError::GifCodecFailed(e.to_string()))?;

        let limits = context.security_limits();
        let raw_frames = decoder.into_frames().collect_frames()
            .map_err(|e| AnimationError::GifCodecFailed(e.to_string()))?;

        let total_frames = raw_frames.len() as u32;
        if total_frames > limits.max_animation_frames {
            return Err(AnimationError::TooManyFrames {
                frames: total_frames,
                limit: limits.max_animation_frames,
            });
        }

        let mut animation_frames = Vec::with_capacity(raw_frames.len());

        for f in raw_frames {
            let (num, denom) = f.delay().numer_denom_ms();
            let delay_ms = num.checked_div(denom).unwrap_or(100).clamp(10, limits.max_frame_duration_ms);

            let img = f.into_buffer();
            let (w, h) = (img.width(), img.height());

            limits.validate_dimensions(w, h)?;

            let mut pixel_buf = PixelBuffer::new(w, h, PixelFormat::Rgba8, context.memory_manager())?;
            pixel_buf.as_mut_slice().copy_from_slice(img.as_raw());

            animation_frames.push(AnimationFrame::new(pixel_buf, delay_ms));
        }

        Ok(animation_frames)
    }

    /// Melakukan encode kumpulan AnimationFrame ke format GIF animasi biner
    pub fn encode_frames(frames: &[AnimationFrame]) -> AnimationResult<Vec<u8>> {
        if frames.is_empty() {
            return Err(AnimationError::EmptyAnimation);
        }

        let mut output = Vec::new();
        {
            let mut encoder = GifEncoder::new(&mut output);
            encoder.set_repeat(image::codecs::gif::Repeat::Infinite)
                .map_err(|e| AnimationError::GifCodecFailed(e.to_string()))?;

            for af in frames {
                let w = af.buffer.width();
                let h = af.buffer.height();
                let rgba_img = RgbaImage::from_raw(w, h, af.buffer.as_slice().to_vec())
                    .ok_or_else(|| AnimationError::GifCodecFailed("Buffer piksel tidak valid".to_string()))?;

                let delay = image::Delay::from_numer_denom_ms(af.delay_ms, 1);
                let frame = Frame::from_parts(rgba_img, af.x, af.y, delay);

                encoder.encode_frame(frame)
                    .map_err(|e| AnimationError::GifCodecFailed(e.to_string()))?;
            }
        }

        Ok(output)
    }
}
