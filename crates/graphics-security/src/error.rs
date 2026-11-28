use thiserror::Error;

#[derive(Error, Debug, Clone, PartialEq, Eq)]
pub enum SecurityError {
    #[error("Dimensi citra ({width}x{height}) melebihi batas maksimum profil keamanan ({max_width}x{max_height})")]
    DimensionsExceeded {
        width: u32,
        height: u32,
        max_width: u32,
        max_height: u32,
    },

    #[error("Total piksel citra ({pixels}) melebihi batas maksimum ({max_pixels})")]
    PixelCountExceeded {
        pixels: u64,
        max_pixels: u64,
    },

    #[error("Alokasi memori ({requested} bytes) melebihi batas kuota keamanan ({limit} bytes)")]
    MemoryLimitExceeded {
        requested: u64,
        limit: u64,
    },

    #[error("Path file tidak aman atau terindikasi path traversal: {path}")]
    PathTraversalDetected {
        path: String,
    },

    #[error("Akses filesystem dibatasi pada profil keamanan saat ini: {path}")]
    FilesystemAccessRestricted {
        path: String,
    },

    #[error("Magic bytes header tidak sesuai dengan format yang diharapkan atau terindikasi polyglot: {detected:?}")]
    InvalidMagicBytes {
        detected: String,
    },

    #[error("Ukuran metadata ({size} bytes) melebihi batas maksimum ({limit} bytes)")]
    MetadataSizeExceeded {
        size: usize,
        limit: usize,
    },

    #[error("Ukuran ICC profile ({size} bytes) melebihi batas maksimum ({limit} bytes)")]
    IccProfileSizeExceeded {
        size: usize,
        limit: usize,
    },

    #[error("Jumlah frame animasi ({frames}) melebihi batas maksimum ({limit})")]
    AnimationFramesExceeded {
        frames: u32,
        limit: u32,
    },

    #[error("Durasi frame animasi ({duration_ms} ms) melebihi batas maksimum ({limit_ms} ms)")]
    FrameDurationExceeded {
        duration_ms: u32,
        limit_ms: u32,
    },

    #[error("Kedalaman nesting SVG ({depth}) melebihi batas aman ({limit})")]
    SvgNestingExceeded {
        depth: usize,
        limit: usize,
    },

    #[error("Kompleksitas path SVG ({count} titik/perintah) melebihi batas ({limit})")]
    PathComplexityExceeded {
        count: usize,
        limit: usize,
    },

    #[error("Koordinat atau matriks transformasi bernilai tidak terhingga (Infinity) atau NaN: {details}")]
    NonFiniteCoordinate {
        details: String,
    },

    #[error("Entitas eksternal atau akses jaringan dilarang pada mode SVG aman")]
    SvgExternalResourceForbidden,

    #[error("Batas operasi maksimum Canvas terlampaui: {count} > {limit}")]
    CanvasOperationsExceeded {
        count: usize,
        limit: usize,
    },
}
