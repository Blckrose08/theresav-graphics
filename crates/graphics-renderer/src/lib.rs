pub mod brush;
pub mod error;
pub mod path;
pub mod rasterizer;
pub mod transform;

pub use brush::Brush;
pub use error::{RenderError, RenderResult};
pub use path::{Path2D, PathCommand};
pub use rasterizer::{LineCap, LineJoin, SoftwareRasterizer};
pub use transform::Transform2D;

#[cfg(test)]
mod tests {
    use super::*;
    use graphics_core::{EngineContext, PixelBuffer, PixelFormat};
    use graphics_security::SecurityProfile;

    #[test]
    fn test_transform_matrix_multiplication_and_inversion() {
        let t1 = Transform2D::identity().translate(10.0, 20.0).unwrap();
        let (x, y) = t1.transform_point(5.0, 5.0);
        assert_eq!((x, y), (15.0, 25.0));

        let inv = t1.invert().expect("Inversi berhasil");
        let (ix, iy) = inv.transform_point(15.0, 25.0);
        assert!((ix - 5.0).abs() < 1e-6);
        assert!((iy - 5.0).abs() < 1e-6);
    }

    #[test]
    fn test_path_flatten_and_curves() {
        let mut path = Path2D::new();
        path.move_to(0.0, 0.0).unwrap();
        path.quadratic_curve_to(50.0, 100.0, 100.0, 0.0).unwrap();
        path.close_path();

        let subpaths = path.flatten(1.0);
        assert_eq!(subpaths.len(), 1);
        assert!(subpaths[0].len() > 3);
    }

    #[test]
    fn test_fill_and_stroke_rect() {
        let ctx = EngineContext::new(SecurityProfile::Standard, None);
        let mut buf = PixelBuffer::new(50, 50, PixelFormat::Rgba8, ctx.memory_manager()).unwrap();

        let red_brush = Brush::Solid([255, 0, 0, 255]);
        SoftwareRasterizer::fill_rect(
            &mut buf,
            10.0,
            10.0,
            20.0,
            20.0,
            &red_brush,
            &Transform2D::identity(),
            1.0,
        ).unwrap();

        // Titik (15, 15) di dalam kotak harus berwarna merah
        assert_eq!(buf.get_pixel(15, 15).unwrap(), &[255, 0, 0, 255]);
        // Titik (5, 5) di luar kotak harus transparan
        assert_eq!(buf.get_pixel(5, 5).unwrap(), &[0, 0, 0, 0]);
    }
}
