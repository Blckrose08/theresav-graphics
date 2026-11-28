use crate::error::SecurityError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SecurityLimits {
    pub max_width: u32,
    pub max_height: u32,
    pub max_pixels: u64,
    pub max_memory_bytes: u64,
    pub max_animation_frames: u32,
    pub max_frame_duration_ms: u32,
    pub max_svg_nesting: usize,
    pub max_path_points: usize,
    pub max_gradient_stops: usize,
    pub max_metadata_bytes: usize,
    pub max_icc_bytes: usize,
    pub allow_filesystem_read: bool,
    pub allow_filesystem_write: bool,
    pub allow_external_resources: bool,
    pub max_canvas_draw_ops: usize,
}

impl SecurityLimits {
    pub fn validate_dimensions(&self, width: u32, height: u32) -> Result<(), SecurityError> {
        if width > self.max_width || height > self.max_height {
            return Err(SecurityError::DimensionsExceeded {
                width,
                height,
                max_width: self.max_width,
                max_height: self.max_height,
            });
        }

        let total_pixels = (width as u64).checked_mul(height as u64).ok_or(
            SecurityError::PixelCountExceeded {
                pixels: u64::MAX,
                max_pixels: self.max_pixels,
            },
        )?;

        if total_pixels > self.max_pixels {
            return Err(SecurityError::PixelCountExceeded {
                pixels: total_pixels,
                max_pixels: self.max_pixels,
            });
        }

        Ok(())
    }

    pub fn validate_memory_request(&self, requested_bytes: u64) -> Result<(), SecurityError> {
        if requested_bytes > self.max_memory_bytes {
            Err(SecurityError::MemoryLimitExceeded {
                requested: requested_bytes,
                limit: self.max_memory_bytes,
            })
        } else {
            Ok(())
        }
    }

    pub fn validate_animation(&self, frames: u32, duration_ms: u32) -> Result<(), SecurityError> {
        if frames > self.max_animation_frames {
            return Err(SecurityError::AnimationFramesExceeded {
                frames,
                limit: self.max_animation_frames,
            });
        }
        if duration_ms > self.max_frame_duration_ms {
            return Err(SecurityError::FrameDurationExceeded {
                duration_ms,
                limit_ms: self.max_frame_duration_ms,
            });
        }
        Ok(())
    }
}
