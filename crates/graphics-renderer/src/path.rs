use graphics_security::SecurityValidator;
use crate::error::RenderResult;

#[derive(Debug, Clone, PartialEq)]
pub enum PathCommand {
    MoveTo(f64, f64),
    LineTo(f64, f64),
    QuadTo(f64, f64, f64, f64),
    CubicTo(f64, f64, f64, f64, f64, f64),
    Close,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Path2D {
    commands: Vec<PathCommand>,
}

impl Path2D {
    pub fn new() -> Self {
        Self {
            commands: Vec::new(),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.commands.is_empty()
    }

    pub fn clear(&mut self) {
        self.commands.clear();
    }

    pub fn commands(&self) -> &[PathCommand] {
        &self.commands
    }

    pub fn move_to(&mut self, x: f64, y: f64) -> RenderResult<()> {
        SecurityValidator::validate_finite(x, "moveTo x")?;
        SecurityValidator::validate_finite(y, "moveTo y")?;
        self.commands.push(PathCommand::MoveTo(x, y));
        Ok(())
    }

    pub fn line_to(&mut self, x: f64, y: f64) -> RenderResult<()> {
        SecurityValidator::validate_finite(x, "lineTo x")?;
        SecurityValidator::validate_finite(y, "lineTo y")?;
        self.commands.push(PathCommand::LineTo(x, y));
        Ok(())
    }

    pub fn quadratic_curve_to(&mut self, cx: f64, cy: f64, x: f64, y: f64) -> RenderResult<()> {
        SecurityValidator::validate_finite(cx, "quadraticCurveTo cx")?;
        SecurityValidator::validate_finite(cy, "quadraticCurveTo cy")?;
        SecurityValidator::validate_finite(x, "quadraticCurveTo x")?;
        SecurityValidator::validate_finite(y, "quadraticCurveTo y")?;
        self.commands.push(PathCommand::QuadTo(cx, cy, x, y));
        Ok(())
    }

    pub fn bezier_curve_to(
        &mut self,
        c1x: f64,
        c1y: f64,
        c2x: f64,
        c2y: f64,
        x: f64,
        y: f64,
    ) -> RenderResult<()> {
        SecurityValidator::validate_finite(c1x, "bezierCurveTo c1x")?;
        SecurityValidator::validate_finite(c1y, "bezierCurveTo c1y")?;
        SecurityValidator::validate_finite(c2x, "bezierCurveTo c2x")?;
        SecurityValidator::validate_finite(c2y, "bezierCurveTo c2y")?;
        SecurityValidator::validate_finite(x, "bezierCurveTo x")?;
        SecurityValidator::validate_finite(y, "bezierCurveTo y")?;
        self.commands.push(PathCommand::CubicTo(c1x, c1y, c2x, c2y, x, y));
        Ok(())
    }

    pub fn close_path(&mut self) {
        self.commands.push(PathCommand::Close);
    }

    pub fn rect(&mut self, x: f64, y: f64, w: f64, h: f64) -> RenderResult<()> {
        self.move_to(x, y)?;
        self.line_to(x + w, y)?;
        self.line_to(x + w, y + h)?;
        self.line_to(x, y + h)?;
        self.close_path();
        Ok(())
    }

    pub fn arc(
        &mut self,
        cx: f64,
        cy: f64,
        radius: f64,
        start_angle: f64,
        end_angle: f64,
        anticlockwise: bool,
    ) -> RenderResult<()> {
        SecurityValidator::validate_finite(cx, "arc cx")?;
        SecurityValidator::validate_finite(cy, "arc cy")?;
        SecurityValidator::validate_finite(radius, "arc radius")?;
        SecurityValidator::validate_finite(start_angle, "arc start_angle")?;
        SecurityValidator::validate_finite(end_angle, "arc end_angle")?;

        if radius <= 0.0 {
            return Ok(());
        }

        let mut diff = end_angle - start_angle;
        let two_pi = std::f64::consts::TAU;

        if !anticlockwise && diff < 0.0 {
            diff = diff.rem_euclid(two_pi);
        } else if anticlockwise && diff > 0.0 {
            diff = -((-diff).rem_euclid(two_pi));
        }

        let steps = ((diff.abs() / (std::f64::consts::PI / 16.0)).ceil() as usize).clamp(8, 128);
        let step_angle = diff / steps as f64;

        for i in 0..=steps {
            let angle = start_angle + step_angle * i as f64;
            let px = cx + radius * angle.cos();
            let py = cy + radius * angle.sin();
            if i == 0 && self.commands.is_empty() {
                self.move_to(px, py)?;
            } else {
                self.line_to(px, py)?;
            }
        }

        Ok(())
    }

    fn last_point(&self) -> Option<(f64, f64)> {
        for cmd in self.commands.iter().rev() {
            match *cmd {
                PathCommand::MoveTo(x, y)
                | PathCommand::LineTo(x, y)
                | PathCommand::QuadTo(_, _, x, y)
                | PathCommand::CubicTo(_, _, _, _, x, y) => return Some((x, y)),
                PathCommand::Close => continue,
            }
        }
        None
    }

    pub fn arc_to(&mut self, x1: f64, y1: f64, x2: f64, y2: f64, radius: f64) -> RenderResult<()> {
        SecurityValidator::validate_finite(x1, "arcTo x1")?;
        SecurityValidator::validate_finite(y1, "arcTo y1")?;
        SecurityValidator::validate_finite(x2, "arcTo x2")?;
        SecurityValidator::validate_finite(y2, "arcTo y2")?;
        SecurityValidator::validate_finite(radius, "arcTo radius")?;

        let (x0, y0) = match self.last_point() {
            Some(pt) => pt,
            None => {
                self.move_to(x1, y1)?;
                return Ok(());
            }
        };

        if radius <= 0.0 {
            self.line_to(x1, y1)?;
            return Ok(());
        }

        let dx0 = x0 - x1;
        let dy0 = y0 - y1;
        let dx2 = x2 - x1;
        let dy2 = y2 - y1;
        let len0 = (dx0 * dx0 + dy0 * dy0).sqrt();
        let len2 = (dx2 * dx2 + dy2 * dy2).sqrt();

        if len0 < 1e-6 || len2 < 1e-6 {
            self.line_to(x1, y1)?;
            return Ok(());
        }

        let u0x = dx0 / len0;
        let u0y = dy0 / len0;
        let u2x = dx2 / len2;
        let u2y = dy2 / len2;

        let cross = u0x * u2y - u0y * u2x;
        if cross.abs() < 1e-6 {
            self.line_to(x1, y1)?;
            return Ok(());
        }

        let dot = (u0x * u2x + u0y * u2y).clamp(-1.0, 1.0);
        let angle = dot.acos();
        let dist = radius / (angle * 0.5).tan();

        let t1x = x1 + u0x * dist;
        let t1y = y1 + u0y * dist;
        let t2x = x1 + u2x * dist;
        let t2y = y1 + u2y * dist;

        // Normal pointing toward circle center
        let sign = if cross > 0.0 { 1.0 } else { -1.0 };
        let nx = -u0y * sign;
        let ny = u0x * sign;
        let cx = t1x + nx * radius;
        let cy = t1y + ny * radius;

        let start_angle = (t1y - cy).atan2(t1x - cx);
        let end_angle = (t2y - cy).atan2(t2x - cx);
        let anticlockwise = cross > 0.0;

        self.line_to(t1x, t1y)?;
        self.arc(cx, cy, radius, start_angle, end_angle, anticlockwise)
    }

    pub fn ellipse(
        &mut self,
        cx: f64,
        cy: f64,
        rx: f64,
        ry: f64,
        rotation: f64,
        start_angle: f64,
        end_angle: f64,
        anticlockwise: bool,
    ) -> RenderResult<()> {
        SecurityValidator::validate_finite(cx, "ellipse cx")?;
        SecurityValidator::validate_finite(cy, "ellipse cy")?;
        SecurityValidator::validate_finite(rx, "ellipse rx")?;
        SecurityValidator::validate_finite(ry, "ellipse ry")?;
        SecurityValidator::validate_finite(rotation, "ellipse rotation")?;
        SecurityValidator::validate_finite(start_angle, "ellipse start_angle")?;
        SecurityValidator::validate_finite(end_angle, "ellipse end_angle")?;

        if rx <= 0.0 || ry <= 0.0 {
            return Ok(());
        }

        let mut diff = end_angle - start_angle;
        let two_pi = std::f64::consts::TAU;

        if !anticlockwise && diff < 0.0 {
            diff = diff.rem_euclid(two_pi);
        } else if anticlockwise && diff > 0.0 {
            diff = -((-diff).rem_euclid(two_pi));
        }

        let steps = ((diff.abs() / (std::f64::consts::PI / 16.0)).ceil() as usize).clamp(8, 128);
        let step_angle = diff / steps as f64;
        let cos_r = rotation.cos();
        let sin_r = rotation.sin();

        for i in 0..=steps {
            let angle = start_angle + step_angle * i as f64;
            let ex = rx * angle.cos();
            let ey = ry * angle.sin();
            let px = cx + ex * cos_r - ey * sin_r;
            let py = cy + ex * sin_r + ey * cos_r;
            if i == 0 && self.commands.is_empty() {
                self.move_to(px, py)?;
            } else {
                self.line_to(px, py)?;
            }
        }

        Ok(())
    }

    pub fn round_rect(
        &mut self,
        x: f64,
        y: f64,
        w: f64,
        h: f64,
        r_tl: f64,
        r_tr: f64,
        r_br: f64,
        r_bl: f64,
    ) -> RenderResult<()> {
        SecurityValidator::validate_finite(x, "roundRect x")?;
        SecurityValidator::validate_finite(y, "roundRect y")?;
        SecurityValidator::validate_finite(w, "roundRect w")?;
        SecurityValidator::validate_finite(h, "roundRect h")?;

        let max_r = (w.abs().min(h.abs())) * 0.5;
        let rtl = r_tl.clamp(0.0, max_r);
        let rtr = r_tr.clamp(0.0, max_r);
        let rbr = r_br.clamp(0.0, max_r);
        let rbl = r_bl.clamp(0.0, max_r);

        self.move_to(x + rtl, y)?;
        self.line_to(x + w - rtr, y)?;
        if rtr > 0.0 {
            self.quadratic_curve_to(x + w, y, x + w, y + rtr)?;
        }
        self.line_to(x + w, y + h - rbr)?;
        if rbr > 0.0 {
            self.quadratic_curve_to(x + w, y + h, x + w - rbr, y + h)?;
        }
        self.line_to(x + rbl, y + h)?;
        if rbl > 0.0 {
            self.quadratic_curve_to(x, y + h, x, y + h - rbl)?;
        }
        self.line_to(x, y + rtl)?;
        if rtl > 0.0 {
            self.quadratic_curve_to(x, y, x + rtl, y)?;
        }
        self.close_path();

        Ok(())
    }

    pub fn flatten(&self, tolerance: f64) -> Vec<Vec<(f64, f64)>> {
        let tol = tolerance.max(0.1);
        let mut subpaths = Vec::new();
        let mut current_subpath = Vec::new();
        let mut current_pt = (0.0, 0.0);
        let mut subpath_start = (0.0, 0.0);

        for cmd in &self.commands {
            match *cmd {
                PathCommand::MoveTo(x, y) => {
                    if !current_subpath.is_empty() {
                        subpaths.push(current_subpath);
                        current_subpath = Vec::new();
                    }
                    current_pt = (x, y);
                    subpath_start = (x, y);
                    current_subpath.push((x, y));
                }
                PathCommand::LineTo(x, y) => {
                    current_pt = (x, y);
                    current_subpath.push((x, y));
                }
                PathCommand::QuadTo(cx, cy, x, y) => {
                    Self::flatten_quadratic(current_pt, (cx, cy), (x, y), tol, &mut current_subpath);
                    current_pt = (x, y);
                }
                PathCommand::CubicTo(c1x, c1y, c2x, c2y, x, y) => {
                    Self::flatten_cubic(current_pt, (c1x, c1y), (c2x, c2y), (x, y), tol, &mut current_subpath);
                    current_pt = (x, y);
                }
                PathCommand::Close => {
                    if !current_subpath.is_empty() && current_pt != subpath_start {
                        current_subpath.push(subpath_start);
                        current_pt = subpath_start;
                    }
                }
            }
        }

        if !current_subpath.is_empty() {
            subpaths.push(current_subpath);
        }

        subpaths
    }

    fn flatten_quadratic(
        p0: (f64, f64),
        p1: (f64, f64),
        p2: (f64, f64),
        tol: f64,
        out: &mut Vec<(f64, f64)>,
    ) {
        // Estimasi kelengkungan
        let mid_x = (p0.0 + 2.0 * p1.0 + p2.0) * 0.25;
        let mid_y = (p0.1 + 2.0 * p1.1 + p2.1) * 0.25;
        let chord_mid_x = (p0.0 + p2.0) * 0.5;
        let chord_mid_y = (p0.1 + p2.1) * 0.5;

        let dx = mid_x - chord_mid_x;
        let dy = mid_y - chord_mid_y;
        let dist_sq = dx * dx + dy * dy;

        if dist_sq <= tol * tol {
            out.push(p2);
        } else {
            let p01 = ((p0.0 + p1.0) * 0.5, (p0.1 + p1.1) * 0.5);
            let p12 = ((p1.0 + p2.0) * 0.5, (p1.1 + p2.1) * 0.5);
            let p012 = ((p01.0 + p12.0) * 0.5, (p01.1 + p12.1) * 0.5);

            Self::flatten_quadratic(p0, p01, p012, tol, out);
            Self::flatten_quadratic(p012, p12, p2, tol, out);
        }
    }

    fn flatten_cubic(
        p0: (f64, f64),
        p1: (f64, f64),
        p2: (f64, f64),
        p3: (f64, f64),
        tol: f64,
        out: &mut Vec<(f64, f64)>,
    ) {
        let dx = p3.0 - p0.0;
        let dy = p3.1 - p0.1;

        let d1 = ((p1.0 - p3.0) * dy - (p1.1 - p3.1) * dx).abs();
        let d2 = ((p2.0 - p3.0) * dy - (p2.1 - p3.1) * dx).abs();

        if (d1 + d2) * (d1 + d2) <= tol * tol * (dx * dx + dy * dy) {
            out.push(p3);
        } else {
            let p01 = ((p0.0 + p1.0) * 0.5, (p0.1 + p1.1) * 0.5);
            let p12 = ((p1.0 + p2.0) * 0.5, (p1.1 + p2.1) * 0.5);
            let p23 = ((p2.0 + p3.0) * 0.5, (p2.1 + p3.1) * 0.5);

            let p012 = ((p01.0 + p12.0) * 0.5, (p01.1 + p12.1) * 0.5);
            let p123 = ((p12.0 + p23.0) * 0.5, (p12.1 + p23.1) * 0.5);
            let p0123 = ((p012.0 + p123.0) * 0.5, (p012.1 + p123.1) * 0.5);

            Self::flatten_cubic(p0, p01, p012, p0123, tol, out);
            Self::flatten_cubic(p0123, p123, p23, p3, tol, out);
        }
    }
}
