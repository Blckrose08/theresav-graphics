use graphics_security::SecurityValidator;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ImageFormat {
    Png,
    Jpeg,
    Webp,
    Gif,
    Bmp,
    Tiff,
    Avif,
    Svg,
}

impl ImageFormat {
    pub fn detect_from_bytes(data: &[u8]) -> Option<Self> {
        if let Some(format_str) = SecurityValidator::detect_format_magic_bytes(data) {
            match format_str {
                "png" => Some(ImageFormat::Png),
                "jpeg" => Some(ImageFormat::Jpeg),
                "gif" => Some(ImageFormat::Gif),
                "webp" => Some(ImageFormat::Webp),
                "bmp" => Some(ImageFormat::Bmp),
                "tiff" => Some(ImageFormat::Tiff),
                "avif" => Some(ImageFormat::Avif),
                _ => None,
            }
        } else {
            // Check for SVG: <?xml or <svg
            let prefix = if data.len() > 256 { &data[..256] } else { data };
            let prefix_str = String::from_utf8_lossy(prefix).to_lowercase();
            if prefix_str.contains("<svg") || (prefix_str.contains("<?xml") && prefix_str.contains("<svg")) {
                Some(ImageFormat::Svg)
            } else {
                None
            }
        }
    }

    pub fn from_mime(mime: &str) -> Option<Self> {
        match mime.to_lowercase().as_str() {
            "image/png" => Some(ImageFormat::Png),
            "image/jpeg" | "image/jpg" => Some(ImageFormat::Jpeg),
            "image/webp" => Some(ImageFormat::Webp),
            "image/gif" => Some(ImageFormat::Gif),
            "image/bmp" | "image/x-ms-bmp" => Some(ImageFormat::Bmp),
            "image/tiff" => Some(ImageFormat::Tiff),
            "image/avif" => Some(ImageFormat::Avif),
            "image/svg+xml" => Some(ImageFormat::Svg),
            _ => None,
        }
    }

    pub fn from_extension(ext: &str) -> Option<Self> {
        let clean_ext = ext.trim_start_matches('.').to_lowercase();
        match clean_ext.as_str() {
            "png" => Some(ImageFormat::Png),
            "jpg" | "jpeg" | "jpe" => Some(ImageFormat::Jpeg),
            "webp" => Some(ImageFormat::Webp),
            "gif" => Some(ImageFormat::Gif),
            "bmp" => Some(ImageFormat::Bmp),
            "tif" | "tiff" => Some(ImageFormat::Tiff),
            "avif" => Some(ImageFormat::Avif),
            "svg" => Some(ImageFormat::Svg),
            _ => None,
        }
    }

    pub fn mime_type(&self) -> &'static str {
        match self {
            ImageFormat::Png => "image/png",
            ImageFormat::Jpeg => "image/jpeg",
            ImageFormat::Webp => "image/webp",
            ImageFormat::Gif => "image/gif",
            ImageFormat::Bmp => "image/bmp",
            ImageFormat::Tiff => "image/tiff",
            ImageFormat::Avif => "image/avif",
            ImageFormat::Svg => "image/svg+xml",
        }
    }

    pub fn default_extension(&self) -> &'static str {
        match self {
            ImageFormat::Png => "png",
            ImageFormat::Jpeg => "jpg",
            ImageFormat::Webp => "webp",
            ImageFormat::Gif => "gif",
            ImageFormat::Bmp => "bmp",
            ImageFormat::Tiff => "tiff",
            ImageFormat::Avif => "avif",
            ImageFormat::Svg => "svg",
        }
    }

    pub fn can_decode(&self) -> bool {
        matches!(
            self,
            ImageFormat::Png | ImageFormat::Jpeg | ImageFormat::Webp | ImageFormat::Bmp | ImageFormat::Gif | ImageFormat::Tiff
        )
    }

    pub fn can_encode(&self) -> bool {
        matches!(
            self,
            ImageFormat::Png | ImageFormat::Jpeg | ImageFormat::Webp | ImageFormat::Bmp | ImageFormat::Gif | ImageFormat::Tiff
        )
    }
}
