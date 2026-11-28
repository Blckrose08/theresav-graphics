pub mod audit;
pub mod error;
pub mod limits;
pub mod profile;
pub mod validator;

pub use audit::{AuditSeverity, SecurityAuditLog, SecurityEvent};
pub use error::SecurityError;
pub use limits::SecurityLimits;
pub use profile::SecurityProfile;
pub use validator::SecurityValidator;

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn test_security_profiles_and_limits() {
        let std_limits = SecurityProfile::Standard.default_limits();
        assert!(std_limits.validate_dimensions(1000, 1000).is_ok());
        assert!(std_limits.validate_dimensions(20_000, 1000).is_err());

        let strict_limits = SecurityProfile::Strict.default_limits();
        assert!(strict_limits.validate_dimensions(8000, 4000).is_ok());
        assert!(strict_limits.validate_dimensions(9000, 9000).is_err());

        let hardened_limits = SecurityProfile::Hardened.default_limits();
        assert!(hardened_limits.validate_dimensions(4000, 4000).is_ok());
        assert!(hardened_limits.validate_dimensions(5000, 5000).is_err());
    }

    #[test]
    fn test_path_traversal_prevention() {
        let limits = SecurityProfile::Standard.default_limits();
        assert!(SecurityValidator::validate_path(Path::new("images/photo.png"), &limits, false).is_ok());
        assert!(SecurityValidator::validate_path(Path::new("../secret.txt"), &limits, false).is_err());
        assert!(SecurityValidator::validate_path(Path::new("images/../../etc/passwd"), &limits, false).is_err());
    }

    #[test]
    fn test_finite_coordinate_validation() {
        assert!(SecurityValidator::validate_finite(100.5, "x").is_ok());
        assert!(SecurityValidator::validate_finite(f64::NAN, "x").is_err());
        assert!(SecurityValidator::validate_finite(f64::INFINITY, "x").is_err());
        assert!(SecurityValidator::validate_finite(f64::NEG_INFINITY, "x").is_err());
    }

    #[test]
    fn test_magic_bytes_detection() {
        let png = [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];
        assert_eq!(SecurityValidator::detect_format_magic_bytes(&png), Some("png"));

        let jpeg = [0xFF, 0xD8, 0xFF, 0xE0];
        assert_eq!(SecurityValidator::detect_format_magic_bytes(&jpeg), Some("jpeg"));

        let invalid = [0x00, 0x01, 0x02, 0x03];
        assert_eq!(SecurityValidator::detect_format_magic_bytes(&invalid), None);
    }
}
