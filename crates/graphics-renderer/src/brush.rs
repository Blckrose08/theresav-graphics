#[derive(Debug, Clone, PartialEq)]
pub enum Brush {
    Solid([u8; 4]),
    LinearGradient {
        x0: f64,
        y0: f64,
        x1: f64,
        y1: f64,
        stops: Vec<(f64, [u8; 4])>,
    },
    RadialGradient {
        x0: f64,
        y0: f64,
        r0: f64,
        x1: f64,
        y1: f64,
        r1: f64,
        stops: Vec<(f64, [u8; 4])>,
    },
}

impl Default for Brush {
    fn default() -> Self {
        Brush::Solid([0, 0, 0, 255])
    }
}

impl Brush {
    pub fn color_at(&self, x: f64, y: f64) -> [u8; 4] {
        match self {
            Brush::Solid(color) => *color,
            Brush::LinearGradient { x0, y0, x1, y1, stops } => {
                let dx = x1 - x0;
                let dy = y1 - y0;
                let len_sq = dx * dx + dy * dy;

                let t = if len_sq <= 1e-6 {
                    0.0
                } else {
                    let px = x - x0;
                    let py = y - y0;
                    ((px * dx + py * dy) / len_sq).clamp(0.0, 1.0)
                };

                Self::interpolate_stops(stops, t)
            }
            Brush::RadialGradient { x0, y0, r0, r1, stops, .. } => {
                let dx = x - x0;
                let dy = y - y0;
                let dist = (dx * dx + dy * dy).sqrt();

                let t = if (*r1 - *r0).abs() <= 1e-6 {
                    0.0
                } else {
                    ((dist - *r0) / (*r1 - *r0)).clamp(0.0, 1.0)
                };

                Self::interpolate_stops(stops, t)
            }
        }
    }

    pub fn build_lut(stops: &[(f64, [u8; 4])]) -> [[u8; 4]; 256] {
        let mut lut = [[0u8; 4]; 256];
        for (i, entry) in lut.iter_mut().enumerate() {
            let t = i as f64 / 255.0;
            *entry = Self::interpolate_stops(stops, t);
        }
        lut
    }

    fn interpolate_stops(stops: &[(f64, [u8; 4])], t: f64) -> [u8; 4] {
        if stops.is_empty() {
            return [0, 0, 0, 255];
        }
        if t <= stops[0].0 {
            return stops[0].1;
        }
        if t >= stops[stops.len() - 1].0 {
            return stops[stops.len() - 1].1;
        }

        for i in 0..stops.len() - 1 {
            let (t0, c0) = stops[i];
            let (t1, c1) = stops[i + 1];

            if t >= t0 && t <= t1 {
                let span = t1 - t0;
                let factor = if span <= 1e-6 { 0.0 } else { (t - t0) / span } as f32;
                let inv = 1.0 - factor;

                return [
                    (c0[0] as f32 * inv + c1[0] as f32 * factor).round() as u8,
                    (c0[1] as f32 * inv + c1[1] as f32 * factor).round() as u8,
                    (c0[2] as f32 * inv + c1[2] as f32 * factor).round() as u8,
                    (c0[3] as f32 * inv + c1[3] as f32 * factor).round() as u8,
                ];
            }
        }

        stops[stops.len() - 1].1
    }
}
