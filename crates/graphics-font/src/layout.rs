use fontdue::Metrics;
use crate::font::Font;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TextMetrics {
    pub width: f64,
    pub ascent: f64,
    pub descent: f64,
    pub height: f64,
}

#[derive(Debug, Clone)]
pub struct PositionedGlyph {
    pub c: char,
    pub x: f64,
    pub y: f64,
    pub metrics: Metrics,
    pub bitmap: Vec<u8>,
}

pub struct TextLayout;

impl TextLayout {
    pub fn measure_text(font: &Font, text: &str, size_px: f32) -> TextMetrics {
        let mut total_width = 0.0f64;
        let mut max_ascent = 0.0f64;
        let mut max_descent = 0.0f64;

        for c in text.chars() {
            let metrics = font.inner().metrics(c, size_px);
            total_width += metrics.advance_width as f64;
            max_ascent = max_ascent.max(metrics.bounds.height as f64);
            max_descent = max_descent.max(metrics.bounds.ymin.abs() as f64);
        }

        TextMetrics {
            width: total_width,
            ascent: max_ascent,
            descent: max_descent,
            height: max_ascent + max_descent,
        }
    }

    pub fn layout_glyphs(font: &Font, text: &str, size_px: f32) -> (TextMetrics, Vec<PositionedGlyph>) {
        let mut current_x = 0.0f64;
        let mut glyphs = Vec::with_capacity(text.len());
        let mut max_ascent = 0.0f64;
        let mut max_descent = 0.0f64;

        for c in text.chars() {
            let (metrics, bitmap) = font.rasterize(c, size_px);
            max_ascent = max_ascent.max(metrics.bounds.height as f64);
            max_descent = max_descent.max(metrics.bounds.ymin.abs() as f64);

            glyphs.push(PositionedGlyph {
                c,
                x: current_x,
                y: 0.0,
                metrics,
                bitmap,
            });

            current_x += metrics.advance_width as f64;
        }

        let metrics = TextMetrics {
            width: current_x,
            ascent: max_ascent,
            descent: max_descent,
            height: max_ascent + max_descent,
        };

        (metrics, glyphs)
    }
}
