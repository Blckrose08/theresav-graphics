pub mod error;
pub mod parser;
pub mod renderer;

pub use error::{SvgError, SvgResult};
pub use parser::{SvgDocument, SvgElement, SvgParser};
pub use renderer::SvgRenderer;

#[cfg(test)]
mod tests {
    use super::*;
    use graphics_core::EngineContext;
    use graphics_security::SecurityProfile;

    #[test]
    fn test_svg_parsing_and_rendering() {
        let svg_data = r##"
            <svg width="100" height="100">
                <rect x="10" y="10" width="40" height="40" fill="#0000ff" />
                <circle cx="50" cy="50" r="20" fill="red" />
            </svg>
        "##;

        let ctx = EngineContext::new(SecurityProfile::Standard, None);
        let doc = SvgParser::parse(svg_data, ctx.security_limits()).expect("Parse SVG berhasil");

        assert_eq!(doc.width, 100);
        assert_eq!(doc.height, 100);
        assert_eq!(doc.elements.len(), 2);

        let buf = SvgRenderer::render(&doc, &ctx).expect("Render SVG berhasil");
        assert_eq!(buf.width(), 100);
        assert_eq!(buf.height(), 100);

        // Piksel di dalam rect (15, 15) harus berwarna biru
        let px_rect = buf.get_pixel(15, 15).unwrap();
        assert_eq!(px_rect, &[0, 0, 255, 255]);
    }

    #[test]
    fn test_svg_security_rejection_of_scripts() {
        let malicious_svg = r#"
            <svg width="100" height="100">
                <script>alert('pwned')</script>
                <rect x="0" y="0" width="10" height="10" />
            </svg>
        "#;

        let ctx = EngineContext::new(SecurityProfile::Standard, None);
        let res = SvgParser::parse(malicious_svg, ctx.security_limits());
        assert!(res.is_err(), "Script di dalam SVG harus ditolak secara mutlak");
    }

    #[test]
    fn test_svg_security_rejection_of_event_handlers() {
        let malicious_svg = r#"
            <svg width="100" height="100">
                <rect x="0" y="0" width="10" height="10" onload="alert(1)" />
            </svg>
        "#;

        let ctx = EngineContext::new(SecurityProfile::Standard, None);
        let res = SvgParser::parse(malicious_svg, ctx.security_limits());
        assert!(res.is_err(), "Event handler onload harus ditolak");
    }
}
