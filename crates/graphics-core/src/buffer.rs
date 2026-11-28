use std::sync::Arc;
use bytemuck::Pod;
use rayon::prelude::*;
use graphics_memory::{BufferLayout, ManagedBuffer, MemoryManager};
use crate::color_space::ColorSpace;
use crate::error::{GraphicsError, GraphicsResult};
use crate::format::PixelFormat;

#[derive(Debug)]
pub struct PixelBuffer {
    width: u32,
    height: u32,
    stride: usize,
    format: PixelFormat,
    color_space: ColorSpace,
    data: ManagedBuffer,
}

impl PixelBuffer {
    /// Membuat `PixelBuffer` baru dengan buffer nol (zero-initialized) melalui `MemoryManager`.
    pub fn new(
        width: u32,
        height: u32,
        format: PixelFormat,
        memory: &Arc<MemoryManager>,
    ) -> GraphicsResult<Self> {
        if width == 0 || height == 0 {
            return Err(GraphicsError::InvalidDimensions(width, height));
        }

        let stride = BufferLayout::calculate_stride(width, format.bytes_per_pixel(), 1)?;
        let total_size = BufferLayout::calculate_buffer_size(stride, height)?;

        let data = memory.allocate(total_size)?;

        Ok(Self {
            width,
            height,
            stride,
            format,
            color_space: ColorSpace::default(),
            data,
        })
    }

    /// Membuat `PixelBuffer` dari buffer yang telah dialokasikan sebelumnya.
    pub fn from_managed_buffer(
        width: u32,
        height: u32,
        format: PixelFormat,
        color_space: ColorSpace,
        data: ManagedBuffer,
        stride: Option<usize>,
    ) -> GraphicsResult<Self> {
        if width == 0 || height == 0 {
            return Err(GraphicsError::InvalidDimensions(width, height));
        }

        let min_stride = BufferLayout::calculate_stride(width, format.bytes_per_pixel(), 1)?;
        let effective_stride = stride.unwrap_or(min_stride);

        if effective_stride < min_stride {
            return Err(GraphicsError::Message(format!(
                "Stride yang diberikan ({}) lebih kecil dari minimum yang dibutuhkan ({})",
                effective_stride, min_stride
            )));
        }

        let expected_size = BufferLayout::calculate_buffer_size(effective_stride, height)?;
        if data.len() < expected_size {
            return Err(GraphicsError::BufferMismatch {
                expected: expected_size,
                actual: data.len(),
            });
        }

        Ok(Self {
            width,
            height,
            stride: effective_stride,
            format,
            color_space,
            data,
        })
    }

    #[inline]
    pub fn width(&self) -> u32 {
        self.width
    }

    #[inline]
    pub fn height(&self) -> u32 {
        self.height
    }

    #[inline]
    pub fn stride(&self) -> usize {
        self.stride
    }

    #[inline]
    pub fn format(&self) -> PixelFormat {
        self.format
    }

    #[inline]
    pub fn color_space(&self) -> ColorSpace {
        self.color_space
    }

    #[inline]
    pub fn set_color_space(&mut self, cs: ColorSpace) {
        self.color_space = cs;
    }

    #[inline]
    pub fn as_slice(&self) -> &[u8] {
        self.data.as_slice()
    }

    #[inline]
    pub fn as_mut_slice(&mut self) -> &mut [u8] {
        self.data.as_mut_slice()
    }

    /// Safe zero-copy cast ke slice tipe bertipe Pod (Plain Old Data) seperti [u8; 4] menggunakan bytemuck.
    pub fn try_cast_pixels<T: Pod>(&self) -> GraphicsResult<&[T]> {
        bytemuck::try_cast_slice(self.as_slice())
            .map_err(|e| GraphicsError::Message(format!("Gagal melakukan cast buffer ke tipe target: {:?}", e)))
    }

    /// Safe zero-copy mutable cast ke slice tipe bertipe Pod seperti [u8; 4] menggunakan bytemuck.
    pub fn try_cast_pixels_mut<T: Pod>(&mut self) -> GraphicsResult<&mut [T]> {
        bytemuck::try_cast_slice_mut(self.as_mut_slice())
            .map_err(|e| GraphicsError::Message(format!("Gagal melakukan mutable cast buffer ke tipe target: {:?}", e)))
    }

    #[inline]
    pub fn pixel_offset(&self, x: u32, y: u32) -> GraphicsResult<usize> {
        if x >= self.width || y >= self.height {
            return Err(GraphicsError::OutOfBounds {
                x,
                y,
                width: self.width,
                height: self.height,
            });
        }

        let bpp = self.format.bytes_per_pixel();
        let y_offset = (y as usize).checked_mul(self.stride).ok_or(graphics_memory::MemoryError::CalculationOverflow)?;
        let x_offset = (x as usize).checked_mul(bpp).ok_or(graphics_memory::MemoryError::CalculationOverflow)?;
        let offset = y_offset.checked_add(x_offset).ok_or(graphics_memory::MemoryError::CalculationOverflow)?;

        Ok(offset)
    }

    pub fn get_pixel(&self, x: u32, y: u32) -> GraphicsResult<&[u8]> {
        let offset = self.pixel_offset(x, y)?;
        let bpp = self.format.bytes_per_pixel();
        Ok(&self.data[offset..offset + bpp])
    }

    pub fn set_pixel(&mut self, x: u32, y: u32, pixel: &[u8]) -> GraphicsResult<()> {
        let bpp = self.format.bytes_per_pixel();
        if pixel.len() != bpp {
            return Err(GraphicsError::BufferMismatch {
                expected: bpp,
                actual: pixel.len(),
            });
        }
        let offset = self.pixel_offset(x, y)?;
        self.data[offset..offset + bpp].copy_from_slice(pixel);
        Ok(())
    }

    pub fn row(&self, y: u32) -> GraphicsResult<&[u8]> {
        if y >= self.height {
            return Err(GraphicsError::OutOfBounds {
                x: 0,
                y,
                width: self.width,
                height: self.height,
            });
        }
        let start = (y as usize).checked_mul(self.stride).ok_or(graphics_memory::MemoryError::CalculationOverflow)?;
        let row_bytes = (self.width as usize).checked_mul(self.format.bytes_per_pixel()).ok_or(graphics_memory::MemoryError::CalculationOverflow)?;
        Ok(&self.data[start..start + row_bytes])
    }

    pub fn row_mut(&mut self, y: u32) -> GraphicsResult<&mut [u8]> {
        if y >= self.height {
            return Err(GraphicsError::OutOfBounds {
                x: 0,
                y,
                width: self.width,
                height: self.height,
            });
        }
        let start = (y as usize).checked_mul(self.stride).ok_or(graphics_memory::MemoryError::CalculationOverflow)?;
        let row_bytes = (self.width as usize).checked_mul(self.format.bytes_per_pixel()).ok_or(graphics_memory::MemoryError::CalculationOverflow)?;
        Ok(&mut self.data[start..start + row_bytes])
    }

    /// Paralel mutasi baris citra menggunakan Rayon untuk throughput tinggi
    pub fn par_for_each_row_mut<F>(&mut self, f: F)
    where
        F: Fn(u32, &mut [u8]) + Sync + Send,
    {
        let stride = self.stride;
        let width_bytes = self.width as usize * self.format.bytes_per_pixel();
        let height = self.height;

        self.data
            .as_mut_slice()
            .par_chunks_exact_mut(stride)
            .take(height as usize)
            .enumerate()
            .for_each(|(y, chunk)| {
                f(y as u32, &mut chunk[..width_bytes]);
            });
    }

    pub fn clone_in(&self, memory: &Arc<MemoryManager>) -> GraphicsResult<Self> {
        let cloned_data = self.data.clone_in(memory)?;
        Ok(Self {
            width: self.width,
            height: self.height,
            stride: self.stride,
            format: self.format,
            color_space: self.color_space,
            data: cloned_data,
        })
    }
}
