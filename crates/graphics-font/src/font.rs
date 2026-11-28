use std::fs;
use std::path::Path;
use fontdue::{Font as InnerFont, FontSettings, Metrics};
use graphics_security::{SecurityLimits, SecurityValidator};
use crate::error::{FontError, FontResult};

pub struct Font {
    inner: InnerFont,
    name: String,
}

impl Font {
    pub fn from_bytes(data: &[u8], name: impl Into<String>) -> FontResult<Self> {
        let settings = FontSettings::default();
        let inner = InnerFont::from_bytes(data, settings)
            .map_err(|e| FontError::ParseFailed(e.to_string()))?;

        Ok(Self {
            inner,
            name: name.into(),
        })
    }

    pub fn from_file(path: impl AsRef<Path>, limits: &SecurityLimits) -> FontResult<Self> {
        let path_ref = path.as_ref();
        SecurityValidator::validate_path(path_ref, limits, false)?;

        let bytes = fs::read(path_ref)?;
        let name = path_ref
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("CustomFont");

        Self::from_bytes(&bytes, name)
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn inner(&self) -> &InnerFont {
        &self.inner
    }

    pub fn rasterize(&self, c: char, px: f32) -> (Metrics, Vec<u8>) {
        self.inner.rasterize(c, px)
    }
}
