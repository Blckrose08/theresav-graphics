pub mod error;
pub mod layer;
pub mod stack;

pub use error::{LayerError, LayerResult};
pub use layer::Layer;
pub use stack::LayerStack;

#[cfg(test)]
mod tests {
    use super::*;
    use graphics_core::EngineContext;
    use graphics_image::BlendMode;
    use graphics_security::SecurityProfile;

    #[test]
    fn test_layer_stack_lifecycle_and_flatten() {
        let ctx = EngineContext::new(SecurityProfile::Standard, None);
        let mut stack = LayerStack::new(50, 50, ctx).unwrap();

        // Buat layer 1 (Background biru)
        let l1 = stack.create_layer(50, 50, "Background").unwrap();
        let layer1 = stack.get_layer_mut(l1).unwrap();
        for y in 0..50 {
            for x in 0..50 {
                layer1.buffer.set_pixel(x, y, &[0, 0, 255, 255]).unwrap();
            }
        }

        // Buat layer 2 (Overlay merah di tengah dengan opacity 50%)
        let l2 = stack.create_layer(20, 20, "Overlay").unwrap();
        stack.move_layer(l2, 15, 15).unwrap();
        stack.set_opacity(l2, 0.5).unwrap();
        stack.set_blend_mode(l2, BlendMode::Normal).unwrap();

        let layer2 = stack.get_layer_mut(l2).unwrap();
        for y in 0..20 {
            for x in 0..20 {
                layer2.buffer.set_pixel(x, y, &[255, 0, 0, 255]).unwrap();
            }
        }

        // Flatten seluruh stack
        let final_buf = stack.flatten().expect("Flatten layer stack sukses");

        // Di luar overlay (0, 0) tetap biru murni [0, 0, 255, 255]
        assert_eq!(final_buf.get_pixel(0, 0).unwrap(), &[0, 0, 255, 255]);

        // Di dalam overlay (20, 20) terjadi blending merah 50% + biru 50%
        let blend_px = final_buf.get_pixel(20, 20).unwrap();
        assert!(blend_px[0] > 100); // Komponen merah
        assert!(blend_px[2] > 100); // Komponen biru
    }
}
