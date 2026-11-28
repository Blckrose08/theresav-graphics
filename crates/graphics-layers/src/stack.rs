use graphics_core::{EngineContext, PixelBuffer, PixelFormat};
use graphics_image::{BlendMode, ImageCompositor};
use crate::error::{LayerError, LayerResult};
use crate::layer::Layer;

pub struct LayerStack {
    width: u32,
    height: u32,
    layers: Vec<Layer>,
    next_id: u64,
    context: EngineContext,
}

impl LayerStack {
    pub fn new(width: u32, height: u32, context: EngineContext) -> LayerResult<Self> {
        context.security_limits().validate_dimensions(width, height)?;
        Ok(Self {
            width,
            height,
            layers: Vec::new(),
            next_id: 1,
            context,
        })
    }

    pub fn width(&self) -> u32 {
        self.width
    }

    pub fn height(&self) -> u32 {
        self.height
    }

    pub fn layer_count(&self) -> usize {
        self.layers.len()
    }

    pub fn create_layer(&mut self, width: u32, height: u32, name: impl Into<String>) -> LayerResult<u64> {
        self.context.security_limits().validate_dimensions(width, height)?;
        let buf = PixelBuffer::new(width, height, PixelFormat::Rgba8, self.context.memory_manager())?;
        let id = self.next_id;
        self.next_id += 1;

        let layer = Layer::new(id, name, buf);
        self.layers.push(layer);
        Ok(id)
    }

    pub fn add_layer(&mut self, buffer: PixelBuffer, name: impl Into<String>) -> u64 {
        let id = self.next_id;
        self.next_id += 1;

        let layer = Layer::new(id, name, buffer);
        self.layers.push(layer);
        id
    }

    pub fn remove_layer(&mut self, id: u64) -> LayerResult<()> {
        let idx = self.find_index(id)?;
        self.layers.remove(idx);
        Ok(())
    }

    pub fn get_layer(&self, id: u64) -> Option<&Layer> {
        self.layers.iter().find(|l| l.id == id)
    }

    pub fn get_layer_mut(&mut self, id: u64) -> Option<&mut Layer> {
        self.layers.iter_mut().find(|l| l.id == id)
    }

    pub fn move_layer(&mut self, id: u64, x: i32, y: i32) -> LayerResult<()> {
        let layer = self.get_layer_mut(id).ok_or(LayerError::LayerNotFound(id))?;
        layer.set_position(x, y);
        Ok(())
    }

    pub fn reorder_layer(&mut self, id: u64, new_index: usize) -> LayerResult<()> {
        let current_idx = self.find_index(id)?;
        if new_index >= self.layers.len() {
            return Err(LayerError::InvalidLayerIndex {
                index: new_index,
                total: self.layers.len(),
            });
        }

        let layer = self.layers.remove(current_idx);
        self.layers.insert(new_index, layer);
        Ok(())
    }

    pub fn set_opacity(&mut self, id: u64, opacity: f32) -> LayerResult<()> {
        let layer = self.get_layer_mut(id).ok_or(LayerError::LayerNotFound(id))?;
        layer.set_opacity(opacity);
        Ok(())
    }

    pub fn set_blend_mode(&mut self, id: u64, mode: BlendMode) -> LayerResult<()> {
        let layer = self.get_layer_mut(id).ok_or(LayerError::LayerNotFound(id))?;
        layer.set_blend_mode(mode);
        Ok(())
    }

    pub fn hide_layer(&mut self, id: u64) -> LayerResult<()> {
        let layer = self.get_layer_mut(id).ok_or(LayerError::LayerNotFound(id))?;
        layer.set_visible(false);
        Ok(())
    }

    pub fn show_layer(&mut self, id: u64) -> LayerResult<()> {
        let layer = self.get_layer_mut(id).ok_or(LayerError::LayerNotFound(id))?;
        layer.set_visible(true);
        Ok(())
    }

    fn find_index(&self, id: u64) -> LayerResult<usize> {
        self.layers
            .iter()
            .position(|l| l.id == id)
            .ok_or(LayerError::LayerNotFound(id))
    }

    /// Meratakan seluruh layer menjadi satu PixelBuffer terpadu
    pub fn flatten(&self) -> LayerResult<PixelBuffer> {
        let mut base = PixelBuffer::new(self.width, self.height, PixelFormat::Rgba8, self.context.memory_manager())?;

        for layer in &self.layers {
            if !layer.visible || layer.opacity <= 0.0 {
                continue;
            }

            // Jika layer memiliki mask, aplikasikan salinan sementara
            if let Some(mask) = &layer.mask {
                let mut masked_buf = layer.buffer.clone_in(self.context.memory_manager())?;
                mask.apply(&mut masked_buf)?;
                ImageCompositor::composite(
                    &mut base,
                    &masked_buf,
                    layer.x,
                    layer.y,
                    layer.blend_mode,
                    layer.opacity,
                );
            } else {
                ImageCompositor::composite(
                    &mut base,
                    &layer.buffer,
                    layer.x,
                    layer.y,
                    layer.blend_mode,
                    layer.opacity,
                );
            }
        }

        Ok(base)
    }
}
