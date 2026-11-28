use graphics_canvas::CanvasStyle;
use graphics_renderer::Path2D;
use graphics_security::SecurityLimits;
use roxmltree::{Document, Node};
use crate::error::{SvgError, SvgResult};

#[derive(Debug, Clone)]
pub struct SvgElement {
    pub path: Path2D,
    pub fill: Option<[u8; 4]>,
    pub stroke: Option<[u8; 4]>,
    pub stroke_width: f64,
    pub opacity: f32,
}

#[derive(Debug, Clone)]
pub struct SvgDocument {
    pub width: u32,
    pub height: u32,
    pub elements: Vec<SvgElement>,
}

pub struct SvgParser;

impl SvgParser {
    pub fn parse(xml: &str, limits: &SecurityLimits) -> SvgResult<SvgDocument> {
        let doc = Document::parse(xml).map_err(|e| SvgError::XmlParseFailed(e.to_string()))?;
        let root = doc.root_element();

        if root.tag_name().name() != "svg" {
            return Err(SvgError::InvalidRootElement);
        }

        // Cek kedalaman rekursi nesting
        Self::check_nesting(&root, 1, limits.max_svg_nesting)?;

        // Ambil dimensi SVG
        let width = root.attribute("width")
            .and_then(|w| w.trim_end_matches("px").parse::<f64>().ok())
            .unwrap_or(300.0) as u32;

        let height = root.attribute("height")
            .and_then(|h| h.trim_end_matches("px").parse::<f64>().ok())
            .unwrap_or(150.0) as u32;

        limits.validate_dimensions(width, height)?;

        let mut elements = Vec::new();
        for node in root.descendants() {
            if !node.is_element() {
                continue;
            }

            let tag = node.tag_name().name();

            // Proteksi keamanan ketat: cegah script, foreignObject, dan event handlers
            if tag == "script" || tag == "foreignObject" {
                return Err(SvgError::ForbiddenContent(format!("Tag <{}> dilarang pada mode aman", tag)));
            }

            for attr in node.attributes() {
                let attr_name = attr.name().to_lowercase();
                if attr_name.starts_with("on") {
                    return Err(SvgError::ForbiddenContent(format!("Event handler '{}' dilarang pada SVG", attr_name)));
                }
                let val = attr.value().to_lowercase();
                if val.contains("javascript:") || val.contains("data:text/html") {
                    return Err(SvgError::ForbiddenContent("URI javascript dilarang".to_string()));
                }
            }

            if let Some(el) = Self::parse_element(&node, limits)? {
                elements.push(el);
            }
        }

        Ok(SvgDocument {
            width,
            height,
            elements,
        })
    }

    fn check_nesting(node: &Node, depth: usize, limit: usize) -> SvgResult<()> {
        if depth > limit {
            return Err(SvgError::Security(graphics_security::SecurityError::SvgNestingExceeded {
                depth,
                limit,
            }));
        }

        for child in node.children() {
            if child.is_element() {
                Self::check_nesting(&child, depth + 1, limit)?;
            }
        }

        Ok(())
    }

    fn parse_element(node: &Node, limits: &SecurityLimits) -> SvgResult<Option<SvgElement>> {
        let tag = node.tag_name().name();
        let mut path = Path2D::new();

        match tag {
            "rect" => {
                let x = node.attribute("x").and_then(|v| v.parse::<f64>().ok()).unwrap_or(0.0);
                let y = node.attribute("y").and_then(|v| v.parse::<f64>().ok()).unwrap_or(0.0);
                let w = node.attribute("width").and_then(|v| v.parse::<f64>().ok()).unwrap_or(0.0);
                let h = node.attribute("height").and_then(|v| v.parse::<f64>().ok()).unwrap_or(0.0);
                if w <= 0.0 || h <= 0.0 {
                    return Ok(None);
                }
                path.rect(x, y, w, h)?;
            }
            "circle" => {
                let cx = node.attribute("cx").and_then(|v| v.parse::<f64>().ok()).unwrap_or(0.0);
                let cy = node.attribute("cy").and_then(|v| v.parse::<f64>().ok()).unwrap_or(0.0);
                let r = node.attribute("r").and_then(|v| v.parse::<f64>().ok()).unwrap_or(0.0);
                if r <= 0.0 {
                    return Ok(None);
                }
                path.arc(cx, cy, r, 0.0, std::f64::consts::TAU, false)?;
                path.close_path();
            }
            "line" => {
                let x1 = node.attribute("x1").and_then(|v| v.parse::<f64>().ok()).unwrap_or(0.0);
                let y1 = node.attribute("y1").and_then(|v| v.parse::<f64>().ok()).unwrap_or(0.0);
                let x2 = node.attribute("x2").and_then(|v| v.parse::<f64>().ok()).unwrap_or(0.0);
                let y2 = node.attribute("y2").and_then(|v| v.parse::<f64>().ok()).unwrap_or(0.0);
                path.move_to(x1, y1)?;
                path.line_to(x2, y2)?;
            }
            "path" => {
                if let Some(d) = node.attribute("d") {
                    Self::parse_svg_path_data(d, &mut path, limits)?;
                } else {
                    return Ok(None);
                }
            }
            _ => return Ok(None),
        }

        // Parsing atribut warna & gaya
        let fill = if let Some(f) = node.attribute("fill") {
            if f.eq_ignore_ascii_case("none") {
                None
            } else {
                CanvasStyle::parse_color(f).ok()
            }
        } else {
            Some([0, 0, 0, 255]) // Default SVG fill adalah hitam
        };

        let stroke = if let Some(s) = node.attribute("stroke") {
            if s.eq_ignore_ascii_case("none") {
                None
            } else {
                CanvasStyle::parse_color(s).ok()
            }
        } else {
            None
        };

        let stroke_width = node.attribute("stroke-width")
            .and_then(|w| w.parse::<f64>().ok())
            .unwrap_or(1.0);

        let opacity = node.attribute("opacity")
            .and_then(|o| o.parse::<f32>().ok())
            .unwrap_or(1.0)
            .clamp(0.0, 1.0);

        Ok(Some(SvgElement {
            path,
            fill,
            stroke,
            stroke_width,
            opacity,
        }))
    }

    /// Parser path data SVG ("M 10 10 L 20 20 Z")
    fn parse_svg_path_data(d: &str, path: &mut Path2D, limits: &SecurityLimits) -> SvgResult<()> {
        let tokens: Vec<&str> = d.split(|c: char| c.is_whitespace() || c == ',')
            .filter(|s| !s.is_empty())
            .collect();

        if tokens.len() > limits.max_path_points {
            return Err(SvgError::Security(graphics_security::SecurityError::PathComplexityExceeded {
                count: tokens.len(),
                limit: limits.max_path_points,
            }));
        }

        let mut idx = 0;
        let mut curr_x = 0.0f64;
        let mut curr_y = 0.0f64;

        while idx < tokens.len() {
            let cmd = tokens[idx];
            idx += 1;

            match cmd {
                "M" => {
                    if idx + 1 < tokens.len() {
                        let x: f64 = tokens[idx].parse().map_err(|_| SvgError::InvalidPathData(d.to_string()))?;
                        let y: f64 = tokens[idx + 1].parse().map_err(|_| SvgError::InvalidPathData(d.to_string()))?;
                        idx += 2;
                        path.move_to(x, y)?;
                        curr_x = x;
                        curr_y = y;
                    }
                }
                "m" => {
                    if idx + 1 < tokens.len() {
                        let dx: f64 = tokens[idx].parse().map_err(|_| SvgError::InvalidPathData(d.to_string()))?;
                        let dy: f64 = tokens[idx + 1].parse().map_err(|_| SvgError::InvalidPathData(d.to_string()))?;
                        idx += 2;
                        curr_x += dx;
                        curr_y += dy;
                        path.move_to(curr_x, curr_y)?;
                    }
                }
                "L" => {
                    if idx + 1 < tokens.len() {
                        let x: f64 = tokens[idx].parse().map_err(|_| SvgError::InvalidPathData(d.to_string()))?;
                        let y: f64 = tokens[idx + 1].parse().map_err(|_| SvgError::InvalidPathData(d.to_string()))?;
                        idx += 2;
                        path.line_to(x, y)?;
                        curr_x = x;
                        curr_y = y;
                    }
                }
                "l" => {
                    if idx + 1 < tokens.len() {
                        let dx: f64 = tokens[idx].parse().map_err(|_| SvgError::InvalidPathData(d.to_string()))?;
                        let dy: f64 = tokens[idx + 1].parse().map_err(|_| SvgError::InvalidPathData(d.to_string()))?;
                        idx += 2;
                        curr_x += dx;
                        curr_y += dy;
                        path.line_to(curr_x, curr_y)?;
                    }
                }
                "Z" | "z" => {
                    path.close_path();
                }
                _ => {}
            }
        }

        Ok(())
    }
}
