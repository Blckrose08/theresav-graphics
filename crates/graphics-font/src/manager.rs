use std::collections::HashMap;
use std::sync::{Arc, OnceLock, RwLock};
use crate::error::{FontError, FontResult};
use crate::font::Font;

static GLOBAL_FONT_MANAGER: OnceLock<FontManager> = OnceLock::new();

pub fn global_font_manager() -> &'static FontManager {
    GLOBAL_FONT_MANAGER.get_or_init(|| {
        let mgr = FontManager::new();
        let default_paths = [
            "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
            "/usr/share/fonts/truetype/freefont/FreeSans.ttf",
            "/usr/share/fonts/truetype/ubuntu/Ubuntu-R.ttf",
        ];
        for p in default_paths {
            let path = std::path::Path::new(p);
            if path.exists() {
                if let Ok(bytes) = std::fs::read(path) {
                    let name = path.file_stem().and_then(|s| s.to_str()).unwrap_or("default");
                    let _ = mgr.register_from_bytes(name, &bytes);
                }
            }
        }
        mgr
    })
}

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
        if let Ok(lock) = self.fonts.read() {
            for candidate in name.split(',') {
                let clean = candidate.trim().trim_matches(|c| c == '"' || c == '\'').to_lowercase();
                if clean.is_empty() {
                    continue;
                }
                if let Some(font) = lock.get(&clean) {
                    return Ok(Arc::clone(font));
                }
            }
            if let Some(first) = lock.values().next() {
                return Ok(Arc::clone(first));
            }
        }
        Err(FontError::NotFound(name.to_string()))
    }
}
