# TheresaV Graphics (`@theresav/graphics`)

Unified, high-performance, security-focused 2D graphics engine in Rust for Node.js and Bun.

Menggabungkan kemampuan **Jimp** (manipulasi citra yang fleksibel), **Sharp** (pemrosesan performa tinggi berbasis SIMD/multithreading), dan **Canvas 2D** (rasterisasi vektor dan teks) dalam satu arsitektur inti terpadu.

## Struktur Workspace Cargo

```
theresav-graphics/
├── Cargo.toml
├── crates/
│   ├── graphics-security/   # Profil keamanan, validasi input, audit log
│   ├── graphics-memory/     # Alokasi kuota memori, RAII ManagedBuffer, stride layout
│   └── graphics-core/       # PixelBuffer terpadu, format piksel, engine context
├── docs/
│   └── architecture.md      # Spesifikasi arsitektur dan analisis risiko
└── security/
    ├── threat-model.md
    ├── security-policy.md
    ├── vulnerability-disclosure.md
    └── security-testing.md
```

## Status Pembangunan & Pengujian
- **Rust Toolchain**: Rust 1.80+ (2021 edition)
- **Kompatibilitas Runtime**: Node.js & Bun
- **Kode Tidak Aman (Unsafe Code)**: 0 blok unsafe pada crates Phase 1 (100% safe Rust)
- **Status Build**: `cargo clippy` lolos dengan 0 warnings (`-D warnings`), 100% unit tests passing.
