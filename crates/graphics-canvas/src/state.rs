use std::sync::Arc;
use graphics_renderer::{CompositeOperation, LineCap, LineJoin, Transform2D};
use crate::error::{CanvasError, CanvasResult};
use crate::style::CanvasStyle;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TextAlign {
    #[default]
    Left,
    Center,
    Right,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TextBaseline {
    Top,
    Middle,
    #[default]
    Alphabetic,
    Bottom,
}

#[derive(Debug, Clone, PartialEq)]
pub struct CanvasState {
    pub transform: Transform2D,
    pub fill_style: CanvasStyle,
    pub stroke_style: CanvasStyle,
    pub line_width: f64,
    pub line_cap: LineCap,
    pub line_join: LineJoin,
    pub miter_limit: f64,
    pub global_alpha: f32,
    pub composite_op: CompositeOperation,
    pub clip_mask: Option<Arc<Vec<u8>>>,
    pub font_size: f32,
    pub font_family: String,
    pub text_align: TextAlign,
    pub text_baseline: TextBaseline,
    pub shadow_color: [u8; 4],
    pub shadow_blur: f64,
    pub shadow_offset_x: f64,
    pub shadow_offset_y: f64,
}

impl Default for CanvasState {
    fn default() -> Self {
        Self {
            transform: Transform2D::identity(),
            fill_style: CanvasStyle::Color([0, 0, 0, 255]),
            stroke_style: CanvasStyle::Color([0, 0, 0, 255]),
            line_width: 1.0,
            line_cap: LineCap::Butt,
            line_join: LineJoin::Miter,
            miter_limit: 10.0,
            global_alpha: 1.0,
            composite_op: CompositeOperation::SourceOver,
            clip_mask: None,
            font_size: 16.0,
            font_family: "sans-serif".to_string(),
            text_align: TextAlign::default(),
            text_baseline: TextBaseline::default(),
            shadow_color: [0, 0, 0, 0],
            shadow_blur: 0.0,
            shadow_offset_x: 0.0,
            shadow_offset_y: 0.0,
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct CanvasStateStack {
    current: CanvasState,
    stack: Vec<CanvasState>,
}

impl CanvasStateStack {
    pub fn new() -> Self {
        Self {
            current: CanvasState::default(),
            stack: Vec::new(),
        }
    }

    pub fn current(&self) -> &CanvasState {
        &self.current
    }

    pub fn current_mut(&mut self) -> &mut CanvasState {
        &mut self.current
    }

    pub fn save(&mut self) {
        self.stack.push(self.current.clone());
    }

    pub fn restore(&mut self) -> CanvasResult<()> {
        if let Some(state) = self.stack.pop() {
            self.current = state;
            Ok(())
        } else {
            Err(CanvasError::EmptyStateStack)
        }
    }
}
