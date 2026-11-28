use std::collections::HashMap;
use std::sync::{Arc, RwLock};
use crate::error::{FontError, FontResult};
use crate::font::Font;

#[derive(Clone, Default)]
pub struct FontManager {
    fonts: Arc<RwLock<HashMap<String, Arc<Font>>>>,
}

impl FontManager {
    pub fn new() -> Self {
        Self {
            fonts: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    pub fn register(&self, name: impl Into<String>, font: Font) {
        let key = name.into().to_lowercase();
        if let Ok(mut lock) = self.fonts.write() {
            lock.insert(key, Arc::new(font));
        }
    }

    pub fn register_from_bytes(&self, name: impl Into<String>, data: &[u8]) -> FontResult<()> {
        let n = name.into();
        let font = Font::from_bytes(data, &n)?;
        self.register(n, font);
        Ok(())
    }

    pub fn get(&self, name: &str) -> FontResult<Arc<Font>> {
        let clean = name.trim().to_lowercase();
        if let Ok(lock) = self.fonts.read() {
            if let Some(font) = lock.get(&clean) {
                return Ok(Arc::clone(font));
            }
            // Coba ambil font apa saja yang ada sebagai fallback
            if let Some(first) = lock.values().next() {
                return Ok(Arc::clone(first));
            }
        }
        Err(FontError::NotFound(name.to_string()))
    }
}
