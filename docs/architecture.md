# Arsitektur & Spesifikasi Desain TheresaV Graphics

## 1. Analisis Arsitektur & Visi Sistem

TheresaV Graphics dirancang sebagai **satu mesin grafis terpadu (unified graphics engine)** berkinerja tinggi yang ditulis murni dalam Rust, dengan satu public package TypeScript (`@theresav/graphics`) untuk lingkungan runtime Node.js dan Bun.

Proyek ini menyatukan tiga pilar grafis yang sebelumnya terpisah dalam ekosistem JavaScript:
1. **Manipulasi Citra Fluent & Efek (gaya Jimp)**: rantai transformasi gambar deklaratif, filter warna, dsb.
2. **Pemrosesan Citra Berkecepatan Tinggi (gaya Sharp)**: resize berkualitas tinggi berbasis SIMD/multithreading, pipeline zero-copy jika memungkinkan, encoding/decoding format modern (PNG, JPEG, WebP, AVIF, GIF, BMP, TIFF).
3. **Canvas 2D Rendering & Vector Drawing (gaya node-canvas/HTML5 Canvas)**: rasterizer 2D software mandiri, state machine rendering, path parsing, kurva Bézier, gradien, clipping, teks & tipografi.

### Prinsip Utama Desain:
- **Satu Inti Bersama**: Canvas, pipeline gambar, dan layer beroperasi pada representasi `PixelBuffer` yang sama tanpa serialisasi bolak-balik atau konversi format yang membuang alokasi memori.
- **Keamanan Memori Kelas Sistem**: Seluruh alokasi divalidasi terhadap kuota memori (`graphics-memory`), batas piksel, dan profil keamanan (`graphics-security`).
- **N-API & Bun Native Interoperability**: Memanfaatkan N-API standar dengan abstraksi zero-copy safe buffer transfer yang kompatibel baik dengan V8 (Node.js) maupun JavaScriptCore (Bun).

---

## 2. Identifikasi Risiko Teknis & Strategi Mitigasi

| Risiko Teknis | Dampak Potensial | Strategi Mitigasi TheresaV |
| :--- | :--- | :--- |
| **Decompression Bombs (Zip/Image bombs)** | Alokasi memori tak terbatas, OOM crash, Denial of Service. | Pemeriksaan dimensi header sebelum decode; penegakan `max_pixels` dan `max_memory_bytes` ketat melalui `MemoryManager` berbasis kuota atomik. |
| **Integer Overflow pada Penghitungan Dimensi** | Buffer under-allocation, out-of-bounds write/read, vulnerability eksekusi kode. | Seluruh perhitungan stride, offset, dan ukuran alokasi wajib memakai *checked arithmetic* (`checked_mul`, `checked_add`). Error dikembalikan sebelum alokasi terjadi. |
| **Kebocoran Memori Native di Node/Bun** | OOM pada server yang berjalan lama. | Menggunakan pola RAII (`ManagedBuffer`) yang mengembalikan kuota ke `MemoryManager` saat struct di-drop, serta integrasi N-API Finalizer yang menjamin pembersihan saat JavaScript garbage-collected. |
| **Serangan Parsing SVG & XML Entity Expansion (Billion Laughs)** | CPU exhaustion, SSRF, pembacaan file lokal arbitrer. | Modus *Strict SVG Sandbox* secara default: mematikan resolusi external entity, melarang akses filesystem dan jaringan eksternal, membatasi kedalaman nesting XML dan kompleksitas path. |
| **Floating-Point NaN / Infinity pada Canvas Transform** | State korup, pembagian dengan nol, perulangan tak terbatas pada rasterizer. | Semua koordinat, skala, dan matriks transformasi divalidasi dengan `is_finite()`. Input NaN/Infinity ditolak secara dini. |
| **Path Traversal pada Operasi File** | Akses file sensitif di luar direktori kerja. | `PathGuard` di `graphics-security` memvalidasi dan mengisolasi path sebelum I/O dilakukan. |

---

## 3. Batasan Modul (Module Boundaries)

Arsitektur Cargo Workspace dibagi menjadi lapisan-lapisan independen dengan dependensi satu arah yang bersih:

```
[graphics-bindings] (Node.js N-API / Bun FFI)
        │
        ▼
[graphics-layers]  [graphics-svg]  [graphics-animation]  [graphics-canvas]  [graphics-image]
        │                │                  │                    │                 │
        └────────────────┴──────────────────┼────────────────────┴─────────────────┘
                                            ▼
                                   [graphics-renderer]  [graphics-font]  [graphics-colour]  [graphics-codec]
                                            │
                                            ▼
                                    [graphics-core]
                                            │
                                            ▼
                                   [graphics-memory]
                                            │
                                            ▼
                                  [graphics-security]
```

- **`graphics-security`**: Fondasi keamanan tanpa dependensi internal; memuat profil keamanan (`Standard`, `Strict`, `Hardened`), batasan numerik (`SecurityLimits`), validasi format header/magic bytes, proteksi path traversal, dan event audit keamanan.
- **`graphics-memory`**: Manajemen kuota memori, akuntansi alokasi memori aktif menggunakan atomics, buffer RAII terkelola (`ManagedBuffer`), alokasi aman dengan zeroing untuk mencegah pemaparan memori lama.
- **`graphics-core`**: Abstraksi `PixelBuffer`, format piksel (`PixelFormat`), ruang warna (`ColorSpace`), koordinat terikat, engine context terpadu (`EngineContext`), dan hierarki error (`GraphicsError`).
- **`graphics-colour`**: Konversi ruang warna (sRGB, Linear sRGB, Display P3), operasi gamma, konversi alpha (premultiplied vs straight).
- **`graphics-codec`**: Abstraksi decoder dan encoder berbasis trait; deteksi tipe format via magic bytes.
- **`graphics-image`**: Operasi transformasi citra: resize (Lanczos3, Mitchell, Bilinear, Nearest), crop, rotate, flip, blur (Gaussian berbasis IIR/separable kernel), sharpen, filter warna.
- **`graphics-renderer`**: Mesin rasterisasi software 2D independen: scanline edge-table, subpixel anti-aliasing (supersampling/coverage mask), compositing pipeline.
- **`graphics-font`**: Parsing TrueType/OpenType, ekstraksi glyph outline, metrik font, penataan teks dasar.
- **`graphics-canvas`**: Implementasi state machine Canvas 2D: konteks gambar, path akumulator, styling, transformasi affine 3x3, bayangan, gradien.
- **`graphics-layers` & `graphics-mask`**: Manajemen multi-layer citra dengan blend mode (Multiply, Screen, Overlay, dll.) dan alpha masking.
- **`graphics-svg`**: Parser dan renderer SVG terisolasi dengan batas keamanan ketat.
- **`graphics-animation`**: Penanganan multi-frame untuk format animasi (seperti GIF / WebP animasi).
- **`graphics-bindings`**: Adaptor N-API native yang mengekspos seluruh fungsionalitas ke TypeScript untuk Node.js dan Bun.

---

## 4. Format Shared Pixel Buffer

Struktur data utama adalah `PixelBuffer`:

```rust
pub struct PixelBuffer {
    width: u32,
    height: u32,
    stride: usize,
    format: PixelFormat,
    color_space: ColorSpace,
    data: ManagedBuffer,
}
```

### Format Piksel yang Didukung:
1. `Rgba8`: 4 byte per piksel (Red, Green, Blue, Alpha) 8-bit unorm [0..255]. Merupakan format kerja standar untuk Canvas dan manipulasi citra umum.
2. `Rgb8`: 3 byte per piksel tanpa alpha.
3. `Gray8`: 1 byte per piksel grayscale 8-bit.
4. `GrayAlpha8`: 2 byte per piksel grayscale dengan alpha.
5. `Rgba16`: 8 byte per piksel untuk pemrosesan high-dynamic range / presisi tinggi.
6. `RgbaF32`: 16 byte per piksel floating point untuk filter dan blending presisi matematis tinggi.

### Stride & Alokasi Memori:
- `stride` dihitung dengan penyelarasan byte (alignment) yang aman, menjamin alokasi kontigu per baris piksel.
- Setiap akses piksel `(x, y)` dijamin melalui validasi batas (*bounds-checked*) atau iterator baris `rows()`, `rows_mut()`, memastikan kompatibilitas pemrosesan paralel (Rayon) dan SIMD tanpa kompromi keamanan memori.

---

## 5. Kepemilikan Memori (Memory Ownership & Accounting)

1. **Akuntan Memori Terpusat**:
   `MemoryManager` menyimpan kuota maksimum (`max_bytes`) dan melacak jumlah byte aktif (`allocated_bytes: AtomicU64`) serta puncak penggunaan (`peak_bytes: AtomicU64`).
2. **RAII ManagedBuffer**:
   Alokasi buffer hanya dapat dilakukan melalui `MemoryManager::allocate(size)`. Pengembalian memori terjadi secara otomatis saat `ManagedBuffer` di-drop, mengurangi `allocated_bytes` secara atomik.
3. **Pembersihan Bersih (Zero-Initialized)**:
   Buffer baru selalu diinisialisasi dengan nol (zeroed) untuk mencegah kebocoran data sisa memori sebelumnya (*uninitialized memory exposure*).

---

## 6. Penanganan Error (Unified Error Handling)

Sistem menggunakan enum `GraphicsError` terpadu:
- `Security(SecurityError)`: Pelanggaran kuota dimensi piksel, traversal path, decompress bomb, nesting SVG melebihi batas.
- `Memory(MemoryError)`: Melebihi kuota alokasi memori, integer overflow pada perkalian ukuran buffer.
- `Format(FormatError)`: Header file rusak, magic bytes tidak dikenal, metadata korup.
- `Codec(CodecError)`: Kegagalan decoding atau encoding.
- `Canvas(CanvasError)`: Koordinat invalid (NaN/Infinity), matriks singular, path malformed.
- `Font(FontError)`: Font signature salah, tabel offset corrupt.
- `Io(std::io::Error)`: Kesalahan I/O filesystem.

---

## 7. Rencana Implementasi Bertahap

- **Phase 1 (Sedang Berjalan)**: Workspace Setup, `graphics-security`, `graphics-memory`, `graphics-core`, Unit test dan audit awal.
- **Phase 2**: `graphics-codec` (Deteksi format, dekoder & enkoder PNG, JPEG, WebP, BMP dasar).
- **Phase 3**: `graphics-image` (Transformasi: resize, crop, rotate, flip, blur, sharpen, koreksi warna).
- **Phase 4**: `graphics-renderer` & `graphics-canvas` (Rasterizer 2D, path Bézier, fill, stroke, affine transform).
- **Phase 5**: `graphics-font` (Font TrueType/OpenType, rasterisasi glyph, text layout & rendering di Canvas).
- **Phase 6**: `graphics-layers` & `graphics-mask` (Layer ordering, blend modes, alpha & clipping mask).
- **Phase 7**: `graphics-svg` & `graphics-animation` (SVG strict renderer, multi-frame GIF decode/encode).
- **Phase 8**: `graphics-bindings` & TypeScript SDK `@theresav/graphics` (Node.js & Bun native bindings).
- **Phase 9**: Pengujian kompatibilitas komprehensif, fuzzing, dan benchmark performa vs Sharp/Jimp/Canvas.
- **Phase 10**: Dokumentasi akhir, panduan keamanan, dan kesiapan rilis.
