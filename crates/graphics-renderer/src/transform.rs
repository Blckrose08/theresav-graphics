use graphics_security::SecurityValidator;
use crate::error::{RenderError, RenderResult};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Transform2D {
    pub a: f64,
    pub b: f64,
    pub c: f64,
    pub d: f64,
    pub e: f64,
    pub f: f64,
}

impl Default for Transform2D {
    fn default() -> Self {
        Self::identity()
    }
}

impl Transform2D {
    pub fn identity() -> Self {
        Self {
            a: 1.0,
            b: 0.0,
            c: 0.0,
            d: 1.0,
            e: 0.0,
            f: 0.0,
        }
    }

    pub fn new(a: f64, b: f64, c: f64, d: f64, e: f64, f: f64) -> RenderResult<Self> {
        let t = Self { a, b, c, d, e, f };
        t.validate()?;
        Ok(t)
    }

    pub fn validate(&self) -> RenderResult<()> {
        SecurityValidator::validate_finite(self.a, "matrix a")?;
        SecurityValidator::validate_finite(self.b, "matrix b")?;
        SecurityValidator::validate_finite(self.c, "matrix c")?;
        SecurityValidator::validate_finite(self.d, "matrix d")?;
        SecurityValidator::validate_finite(self.e, "matrix e")?;
        SecurityValidator::validate_finite(self.f, "matrix f")?;
        Ok(())
    }

    pub fn translate(&self, tx: f64, ty: f64) -> RenderResult<Self> {
        SecurityValidator::validate_finite(tx, "translate tx")?;
        SecurityValidator::validate_finite(ty, "translate ty")?;
        Ok(self.multiply(&Self {
            a: 1.0,
            b: 0.0,
            c: 0.0,
            d: 1.0,
            e: tx,
            f: ty,
        }))
    }

    pub fn scale(&self, sx: f64, sy: f64) -> RenderResult<Self> {
        SecurityValidator::validate_finite(sx, "scale sx")?;
        SecurityValidator::validate_finite(sy, "scale sy")?;
        Ok(self.multiply(&Self {
            a: sx,
            b: 0.0,
            c: 0.0,
            d: sy,
            e: 0.0,
            f: 0.0,
        }))
    }

    pub fn rotate(&self, angle_rad: f64) -> RenderResult<Self> {
        SecurityValidator::validate_finite(angle_rad, "rotate angle")?;
        let cos = angle_rad.cos();
        let sin = angle_rad.sin();
        Ok(self.multiply(&Self {
            a: cos,
            b: sin,
            c: -sin,
            d: cos,
            e: 0.0,
            f: 0.0,
        }))
    }

    pub fn multiply(&self, other: &Self) -> Self {
        Self {
            a: self.a * other.a + self.c * other.b,
            b: self.b * other.a + self.d * other.b,
            c: self.a * other.c + self.c * other.d,
            d: self.b * other.c + self.d * other.d,
            e: self.a * other.e + self.c * other.f + self.e,
            f: self.b * other.e + self.d * other.f + self.f,
        }
    }

    pub fn invert(&self) -> Result<Self, RenderError> {
        let det = self.a * self.d - self.b * self.c;
        if det.abs() < 1e-12 || !det.is_finite() {
            return Err(RenderError::SingularMatrix(format!(
                "Determinant matrix adalah 0 atau non-finite: {}",
                det
            )));
        }

        let inv_det = 1.0 / det;
        Ok(Self {
            a: self.d * inv_det,
            b: -self.b * inv_det,
            c: -self.c * inv_det,
            d: self.a * inv_det,
            e: (self.c * self.f - self.d * self.e) * inv_det,
            f: (self.b * self.e - self.a * self.f) * inv_det,
        })
    }

    #[inline]
    pub fn transform_point(&self, x: f64, y: f64) -> (f64, f64) {
        let px = self.a * x + self.c * y + self.e;
        let py = self.b * x + self.d * y + self.f;
        (px, py)
    }
}
