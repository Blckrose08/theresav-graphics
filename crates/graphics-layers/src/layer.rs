use graphics_core::PixelBuffer;
use graphics_image::BlendMode;
use graphics_mask::AlphaMask;

#[derive(Debug)]
pub struct Layer {
    pub id: u64,
    pub name: String,
    pub buffer: PixelBuffer,
    pub x: i32,
    pub y: i32,
    pub opacity: f32,
    pub visible: bool,
    pub blend_mode: BlendMode,
    pub mask: Option<AlphaMask>,
}

impl Layer {
    pub fn new(id: u64, name: impl Into<String>, buffer: PixelBuffer) -> Self {
        Self {
            id,
            name: name.into(),
            buffer,
            x: 0,
            y: 0,
            opacity: 1.0,
            visible: true,
            blend_mode: BlendMode::Normal,
            mask: None,
        }
    }

    pub fn set_position(&mut self, x: i32, y: i32) {
        self.x = x;
        self.y = y;
    }

    pub fn set_opacity(&mut self, opacity: f32) {
        self.opacity = opacity.clamp(0.0, 1.0);
    }

    pub fn set_visible(&mut self, visible: bool) {
        self.visible = visible;
    }

    pub fn set_blend_mode(&mut self, mode: BlendMode) {
        self.blend_mode = mode;
    }

    pub fn set_mask(&mut self, mask: AlphaMask) {
        self.mask = Some(mask);
    }
}
