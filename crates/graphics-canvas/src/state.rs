use graphics_renderer::{LineCap, LineJoin, Transform2D};
use crate::error::{CanvasError, CanvasResult};
use crate::style::CanvasStyle;

#[derive(Debug, Clone, PartialEq)]
pub struct CanvasState {
    pub transform: Transform2D,
    pub fill_style: CanvasStyle,
    pub stroke_style: CanvasStyle,
    pub line_width: f64,
    pub line_cap: LineCap,
    pub line_join: LineJoin,
    pub global_alpha: f32,
    pub font: String,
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
            global_alpha: 1.0,
            font: "10px sans-serif".to_string(),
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
