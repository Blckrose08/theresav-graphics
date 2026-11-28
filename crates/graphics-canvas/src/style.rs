use graphics_renderer::Brush;
use crate::error::{CanvasError, CanvasResult};

#[derive(Debug, Clone, PartialEq)]
pub enum CanvasStyle {
    Color([u8; 4]),
    Gradient(CanvasGradient),
}

impl Default for CanvasStyle {
    fn default() -> Self {
        CanvasStyle::Color([0, 0, 0, 255])
    }
}

impl CanvasStyle {
    pub fn to_brush(&self) -> Brush {
        match self {
            CanvasStyle::Color(c) => Brush::Solid(*c),
            CanvasStyle::Gradient(g) => g.to_brush(),
        }
    }

    pub fn parse_color(s: &str) -> CanvasResult<[u8; 4]> {
        let clean = s.trim().to_lowercase();

        // 1. Named colors
        match clean.as_str() {
            "black" => return Ok([0, 0, 0, 255]),
            "white" => return Ok([255, 255, 255, 255]),
            "red" => return Ok([255, 0, 0, 255]),
            "green" => return Ok([0, 128, 0, 255]),
            "blue" => return Ok([0, 0, 255, 255]),
            "yellow" => return Ok([255, 255, 0, 255]),
            "cyan" => return Ok([0, 255, 255, 255]),
            "magenta" => return Ok([255, 0, 255, 255]),
            "transparent" => return Ok([0, 0, 0, 0]),
            "gray" | "grey" => return Ok([128, 128, 128, 255]),
            _ => {}
        }

        // 2. Hex format (#rgb, #rgba, #rrggbb, #rrggbbaa)
        if let Some(hex) = clean.strip_prefix('#') {
            match hex.len() {
                3 => {
                    let r = u8::from_str_radix(&hex[0..1], 16).map_err(|_| CanvasError::InvalidColor(s.to_string()))? * 17;
                    let g = u8::from_str_radix(&hex[1..2], 16).map_err(|_| CanvasError::InvalidColor(s.to_string()))? * 17;
                    let b = u8::from_str_radix(&hex[2..3], 16).map_err(|_| CanvasError::InvalidColor(s.to_string()))? * 17;
                    return Ok([r, g, b, 255]);
                }
                4 => {
                    let r = u8::from_str_radix(&hex[0..1], 16).map_err(|_| CanvasError::InvalidColor(s.to_string()))? * 17;
                    let g = u8::from_str_radix(&hex[1..2], 16).map_err(|_| CanvasError::InvalidColor(s.to_string()))? * 17;
                    let b = u8::from_str_radix(&hex[2..3], 16).map_err(|_| CanvasError::InvalidColor(s.to_string()))? * 17;
                    let a = u8::from_str_radix(&hex[3..4], 16).map_err(|_| CanvasError::InvalidColor(s.to_string()))? * 17;
                    return Ok([r, g, b, a]);
                }
                6 => {
                    let r = u8::from_str_radix(&hex[0..2], 16).map_err(|_| CanvasError::InvalidColor(s.to_string()))?;
                    let g = u8::from_str_radix(&hex[2..4], 16).map_err(|_| CanvasError::InvalidColor(s.to_string()))?;
                    let b = u8::from_str_radix(&hex[4..6], 16).map_err(|_| CanvasError::InvalidColor(s.to_string()))?;
                    return Ok([r, g, b, 255]);
                }
                8 => {
                    let r = u8::from_str_radix(&hex[0..2], 16).map_err(|_| CanvasError::InvalidColor(s.to_string()))?;
                    let g = u8::from_str_radix(&hex[2..4], 16).map_err(|_| CanvasError::InvalidColor(s.to_string()))?;
                    let b = u8::from_str_radix(&hex[4..6], 16).map_err(|_| CanvasError::InvalidColor(s.to_string()))?;
                    let a = u8::from_str_radix(&hex[6..8], 16).map_err(|_| CanvasError::InvalidColor(s.to_string()))?;
                    return Ok([r, g, b, a]);
                }
                _ => return Err(CanvasError::InvalidColor(s.to_string())),
            }
        }

        // 3. rgb(r, g, b) or rgba(r, g, b, a)
        if clean.starts_with("rgb") {
            let start = clean.find('(').ok_or_else(|| CanvasError::InvalidColor(s.to_string()))?;
            let end = clean.find(')').ok_or_else(|| CanvasError::InvalidColor(s.to_string()))?;
            let inner = &clean[start + 1..end];
            let parts: Vec<&str> = inner.split(',').map(|p| p.trim()).collect();

            if parts.len() == 3 {
                let r: u8 = parts[0].parse().map_err(|_| CanvasError::InvalidColor(s.to_string()))?;
                let g: u8 = parts[1].parse().map_err(|_| CanvasError::InvalidColor(s.to_string()))?;
                let b: u8 = parts[2].parse().map_err(|_| CanvasError::InvalidColor(s.to_string()))?;
                return Ok([r, g, b, 255]);
            } else if parts.len() == 4 {
                let r: u8 = parts[0].parse().map_err(|_| CanvasError::InvalidColor(s.to_string()))?;
                let g: u8 = parts[1].parse().map_err(|_| CanvasError::InvalidColor(s.to_string()))?;
                let b: u8 = parts[2].parse().map_err(|_| CanvasError::InvalidColor(s.to_string()))?;
                let a_f: f32 = parts[3].parse().map_err(|_| CanvasError::InvalidColor(s.to_string()))?;
                let a = (a_f.clamp(0.0, 1.0) * 255.0).round() as u8;
                return Ok([r, g, b, a]);
            }
        }

        Err(CanvasError::InvalidColor(s.to_string()))
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum CanvasGradient {
    Linear {
        x0: f64,
        y0: f64,
        x1: f64,
        y1: f64,
        stops: Vec<(f64, [u8; 4])>,
    },
    Radial {
        x0: f64,
        y0: f64,
        r0: f64,
        x1: f64,
        y1: f64,
        r1: f64,
        stops: Vec<(f64, [u8; 4])>,
    },
}

impl CanvasGradient {
    pub fn add_color_stop(&mut self, offset: f64, color: [u8; 4]) {
        let off = offset.clamp(0.0, 1.0);
        match self {
            CanvasGradient::Linear { stops, .. } | CanvasGradient::Radial { stops, .. } => {
                stops.push((off, color));
                stops.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
            }
        }
    }

    pub fn to_brush(&self) -> Brush {
        match self {
            CanvasGradient::Linear { x0, y0, x1, y1, stops } => Brush::LinearGradient {
                x0: *x0,
                y0: *y0,
                x1: *x1,
                y1: *y1,
                stops: stops.clone(),
            },
            CanvasGradient::Radial { x0, y0, r0, x1, y1, r1, stops } => Brush::RadialGradient {
                x0: *x0,
                y0: *y0,
                r0: *r0,
                x1: *x1,
                y1: *y1,
                r1: *r1,
                stops: stops.clone(),
            },
        }
    }
}
