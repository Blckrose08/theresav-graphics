pub mod error;
pub mod font;
pub mod layout;
pub mod manager;

pub use error::{FontError, FontResult};
pub use font::Font;
pub use layout::{PositionedGlyph, TextLayout, TextMetrics};
pub use manager::FontManager;

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::Path;

    #[test]
    fn test_font_loading_and_rasterization() {
        let font_path = Path::new("/usr/share/fonts/truetype/freefont/FreeMonoOblique.ttf");
        if !font_path.exists() {
            return;
        }

        let bytes = fs::read(font_path).expect("Membaca font sistem berhasil");
        let font = Font::from_bytes(&bytes, "FreeMono").expect("Parsing font berhasil");

        assert_eq!(font.name(), "FreeMono");

        // Rasterisasi karakter 'A' pada ukuran 24px
        let (metrics, bitmap) = font.rasterize('A', 24.0);
        assert!(metrics.width > 0);
        assert!(metrics.height > 0);
        assert_eq!(bitmap.len(), metrics.width * metrics.height);

        // Uji layout teks
        let (text_metrics, glyphs) = TextLayout::layout_glyphs(&font, "TheresaV", 24.0);
        assert!(text_metrics.width > 0.0);
        assert_eq!(glyphs.len(), 8);

        // Registry font
        let manager = FontManager::new();
        manager.register("FreeMono", font);
        assert!(manager.get("FreeMono").is_ok());
        assert!(manager.get("freemono").is_ok()); // case-insensitive
    }
}
