use std::path::Path;
use crate::error::SecurityError;
use crate::limits::SecurityLimits;

pub struct SecurityValidator;

impl SecurityValidator {
    pub fn validate_path(path: &Path, limits: &SecurityLimits, for_write: bool) -> Result<(), SecurityError> {
        let path_str = path.to_string_lossy();

        if for_write && !limits.allow_filesystem_write {
            return Err(SecurityError::FilesystemAccessRestricted {
                path: path_str.to_string(),
            });
        }

        if !for_write && !limits.allow_filesystem_read {
            return Err(SecurityError::FilesystemAccessRestricted {
                path: path_str.to_string(),
            });
        }

        // Cek path traversal komponen: ".."
        for component in path.components() {
            if let std::path::Component::ParentDir = component {
                return Err(SecurityError::PathTraversalDetected {
                    path: path_str.to_string(),
                });
            }
        }

        // Cek null bytes
        if path_str.contains('\0') {
            return Err(SecurityError::PathTraversalDetected {
                path: "Path contains null byte".to_string(),
            });
        }

        Ok(())
    }

    pub fn validate_finite(value: f64, context: &str) -> Result<(), SecurityError> {
        if value.is_finite() {
            Ok(())
        } else {
            Err(SecurityError::NonFiniteCoordinate {
                details: format!("{}: {}", context, value),
            })
        }
    }

    pub fn validate_matrix(matrix: &[f64; 6]) -> Result<(), SecurityError> {
        for (idx, &val) in matrix.iter().enumerate() {
            if !val.is_finite() {
                return Err(SecurityError::NonFiniteCoordinate {
                    details: format!("Matrix component [{}] is not finite: {}", idx, val),
                });
            }
        }
        Ok(())
    }

    pub fn detect_format_magic_bytes(header: &[u8]) -> Option<&'static str> {
        if header.len() < 4 {
            return None;
        }

        // PNG: 89 50 4E 47 0D 0A 1A 0A
        if header.starts_with(&[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]) {
            return Some("png");
        }

        // JPEG: FF D8 FF
        if header.starts_with(&[0xFF, 0xD8, 0xFF]) {
            return Some("jpeg");
        }

        // GIF: GIF87a atau GIF89a
        if header.starts_with(b"GIF87a") || header.starts_with(b"GIF89a") {
            return Some("gif");
        }

        // WebP: RIFF .... WEBP
        if header.len() >= 12 && &header[0..4] == b"RIFF" && &header[8..12] == b"WEBP" {
            return Some("webp");
        }

        // BMP: BM
        if header.starts_with(b"BM") {
            return Some("bmp");
        }

        // TIFF: II (little-endian) atau MM (big-endian)
        if header.starts_with(&[0x49, 0x49, 0x2A, 0x00]) || header.starts_with(&[0x4D, 0x4D, 0x00, 0x2A]) {
            return Some("tiff");
        }

        // AVIF: ftypavif atau ftypmif1
        if header.len() >= 12 && &header[4..8] == b"ftyp" {
            let brand = &header[8..12];
            if brand == b"avif" || brand == b"avis" || brand == b"mif1" {
                return Some("avif");
            }
        }

        None
    }
}
