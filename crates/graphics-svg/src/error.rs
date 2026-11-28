use thiserror::Error;
use graphics_core::GraphicsError;
use graphics_renderer::RenderError;
use graphics_canvas::CanvasError;
use graphics_security::SecurityError;
use graphics_memory::MemoryError;

#[derive(Error, Debug)]
pub enum SvgError {
    #[error("Gagal melakukan parsing XML SVG: {0}")]
    XmlParseFailed(String),

    #[error("Serangan atau konten dilarang terdeteksi pada SVG: {0}")]
    ForbiddenContent(String),

    #[error("Root element bukan <svg>")]
    InvalidRootElement,

    #[error("Path data 'd' tidak valid: {0}")]
    InvalidPathData(String),

    #[error("Kesalahan rendering SVG: {0}")]
    Render(#[from] RenderError),

    #[error("Kesalahan Canvas: {0}")]
    Canvas(#[from] CanvasError),

    #[error("Kesalahan core grafis: {0}")]
    Core(#[from] GraphicsError),

    #[error("Kesalahan keamanan SVG: {0}")]
    Security(#[from] SecurityError),

    #[error("Kesalahan memori: {0}")]
    Memory(#[from] MemoryError),
}

pub type SvgResult<T> = Result<T, SvgError>;
