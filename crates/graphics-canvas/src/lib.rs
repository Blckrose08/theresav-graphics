pub mod canvas;
pub mod context2d;
pub mod error;
pub mod state;
pub mod style;

pub use canvas::Canvas;
pub use context2d::CanvasRenderingContext2D;
pub use error::{CanvasError, CanvasResult};
pub use state::CanvasState;
pub use style::{CanvasGradient, CanvasStyle};

#[cfg(test)]
mod tests {
    use super::*;
    use graphics_codec::ImageFormat;
    use graphics_core::EngineContext;
    use graphics_security::SecurityProfile;

    #[test]
    fn test_canvas_creation_and_fill_rect() {
        let ctx = EngineContext::new(SecurityProfile::Standard, None);
        let mut canvas = Canvas::new(100, 100, ctx).unwrap();
        let mut ctx2d = canvas.get_context_2d();

        ctx2d.set_fill_color_str("#ff0000").unwrap();
        ctx2d.fill_rect(10.0, 10.0, 30.0, 30.0).unwrap();

        // Piksel di dalam persegi (20, 20) harus merah penuh
        assert_eq!(canvas.buffer().get_pixel(20, 20).unwrap(), &[255, 0, 0, 255]);
        // Piksel di luar persegi (5, 5) harus transparan
        assert_eq!(canvas.buffer().get_pixel(5, 5).unwrap(), &[0, 0, 0, 0]);
    }

    #[test]
    fn test_canvas_path_and_transform() {
        let ctx = EngineContext::new(SecurityProfile::Standard, None);
        let mut canvas = Canvas::new(100, 100, ctx).unwrap();
        let mut ctx2d = canvas.get_context_2d();

        ctx2d.save();
        ctx2d.translate(20.0, 20.0).unwrap();
        ctx2d.set_fill_color_str("rgb(0, 255, 0)").unwrap();

        ctx2d.begin_path();
        ctx2d.rect(0.0, 0.0, 20.0, 20.0).unwrap();
        ctx2d.fill().unwrap();
        ctx2d.restore().unwrap();

        // Titik lokal (10, 10) dengan translasi (20, 20) berada di (30, 30) pada canvas
        assert_eq!(canvas.buffer().get_pixel(30, 30).unwrap(), &[0, 255, 0, 255]);
    }

    #[test]
    fn test_canvas_linear_gradient() {
        let ctx = EngineContext::new(SecurityProfile::Standard, None);
        let mut canvas = Canvas::new(50, 50, ctx).unwrap();
        let mut ctx2d = canvas.get_context_2d();

        let mut grad = ctx2d.create_linear_gradient(0.0, 0.0, 49.0, 0.0);
        grad.add_color_stop(0.0, [255, 0, 0, 255]);
        grad.add_color_stop(1.0, [0, 0, 255, 255]);

        ctx2d.set_fill_style(CanvasStyle::Gradient(grad));
        ctx2d.fill_rect(0.0, 0.0, 50.0, 50.0).unwrap();

        // Ujung kiri merah, ujung kanan biru
        assert_eq!(canvas.buffer().get_pixel(0, 25).unwrap(), &[255, 0, 0, 255]);
        assert_eq!(canvas.buffer().get_pixel(49, 25).unwrap(), &[0, 0, 255, 255]);
    }

    #[test]
    fn test_canvas_export_png() {
        let ctx = EngineContext::new(SecurityProfile::Standard, None);
        let mut canvas = Canvas::new(64, 64, ctx).unwrap();
        let mut ctx2d = canvas.get_context_2d();

        ctx2d.set_fill_color_str("yellow").unwrap();
        ctx2d.fill_rect(0.0, 0.0, 64.0, 64.0).unwrap();

        let png = canvas.to_buffer(ImageFormat::Png, None).expect("Export PNG sukses");
        assert!(!png.is_empty());
    }
}
