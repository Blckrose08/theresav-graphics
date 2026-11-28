use graphics_core::{EngineContext, PixelBuffer, PixelFormat};
use graphics_renderer::{Brush, LineCap, LineJoin, SoftwareRasterizer, Transform2D};
use crate::error::SvgResult;
use crate::parser::SvgDocument;

pub struct SvgRenderer;

impl SvgRenderer {
    pub fn render(doc: &SvgDocument, context: &EngineContext) -> SvgResult<PixelBuffer> {
        context.security_limits().validate_dimensions(doc.width, doc.height)?;
        let mut buffer = PixelBuffer::new(doc.width, doc.height, PixelFormat::Rgba8, context.memory_manager())?;

        let transform = Transform2D::identity();

        for el in &doc.elements {
            if el.opacity <= 0.0 {
                continue;
            }

            // Fill pass
            if let Some(fill_color) = el.fill {
                let brush = Brush::Solid(fill_color);
                SoftwareRasterizer::fill_path(&mut buffer, &el.path, &brush, &transform, el.opacity)?;
            }

            // Stroke pass
            if let Some(stroke_color) = el.stroke {
                let brush = Brush::Solid(stroke_color);
                SoftwareRasterizer::stroke_path(
                    &mut buffer,
                    &el.path,
                    el.stroke_width,
                    LineCap::Butt,
                    LineJoin::Miter,
                    &brush,
                    &transform,
                    el.opacity,
                )?;
            }
        }

        Ok(buffer)
    }
}
