use crate::limits::SecurityLimits;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SecurityProfile {
    #[default]
    Standard,
    Strict,
    Hardened,
}

impl SecurityProfile {
    pub fn default_limits(&self) -> SecurityLimits {
        match self {
            SecurityProfile::Standard => SecurityLimits {
                max_width: 16_384,
                max_height: 16_384,
                max_pixels: 67_108_864, // 64 MegaPixels
                max_memory_bytes: 512 * 1024 * 1024, // 512 MB
                max_animation_frames: 1_000,
                max_frame_duration_ms: 60_000, // 60 seconds
                max_svg_nesting: 128,
                max_path_points: 100_000,
                max_gradient_stops: 256,
                max_metadata_bytes: 10 * 1024 * 1024, // 10 MB
                max_icc_bytes: 5 * 1024 * 1024, // 5 MB
                allow_filesystem_read: true,
                allow_filesystem_write: true,
                allow_external_resources: false,
                max_canvas_draw_ops: 500_000,
            },
            SecurityProfile::Strict => SecurityLimits {
                max_width: 8_192,
                max_height: 8_192,
                max_pixels: 33_554_432, // 32 MegaPixels
                max_memory_bytes: 256 * 1024 * 1024, // 256 MB
                max_animation_frames: 300,
                max_frame_duration_ms: 30_000,
                max_svg_nesting: 64,
                max_path_points: 50_000,
                max_gradient_stops: 128,
                max_metadata_bytes: 2 * 1024 * 1024, // 2 MB
                max_icc_bytes: 1024 * 1024, // 1 MB
                allow_filesystem_read: true,
                allow_filesystem_write: false,
                allow_external_resources: false,
                max_canvas_draw_ops: 200_000,
            },
            SecurityProfile::Hardened => SecurityLimits {
                max_width: 4_096,
                max_height: 4_096,
                max_pixels: 16_777_216, // 16 MegaPixels
                max_memory_bytes: 128 * 1024 * 1024, // 128 MB
                max_animation_frames: 100,
                max_frame_duration_ms: 10_000,
                max_svg_nesting: 32,
                max_path_points: 20_000,
                max_gradient_stops: 64,
                max_metadata_bytes: 512 * 1024, // 512 KB
                max_icc_bytes: 256 * 1024, // 256 KB
                allow_filesystem_read: false,
                allow_filesystem_write: false,
                allow_external_resources: false,
                max_canvas_draw_ops: 50_000,
            },
        }
    }
}
