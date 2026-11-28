# Kebijakan Keamanan (Security Policy) — TheresaV Graphics

## Profil Keamanan yang Didukung

TheresaV Graphics menyediakan tiga profil keamanan bawaan:

| Fitur / Batasan | Standard | Strict | Hardened |
| :--- | :--- | :--- | :--- |
| **Dimensi Maksimum** | 16,384 x 16,384 px | 8,192 x 8,192 px | 4,096 x 4,096 px |
| **Total Piksel Maksimum** | 64 Megapixels | 32 Megapixels | 16 Megapixels |
| **Kuota Memori Default** | 512 MB | 256 MB | 128 MB |
| **Frame Animasi Maksimum** | 1,000 frames | 300 frames | 100 frames |
| **Kedalaman Nesting SVG** | 128 level | 64 level | 32 level |
| **Akses Tulis Filesystem** | Diizinkan | Dilarang | Dilarang |
| **Akses Baca Filesystem** | Diizinkan | Diizinkan | Dilarang |
| **Resolusi Eksternal SVG** | Nonaktif | Nonaktif | Nonaktif |

## Praktik Pemrograman
1. **100% Safe Rust pada Komponen Inti**: Menghindari blok `unsafe` kecuali jika terbukti mutlak diperlukan dan diaudit secara formal.
2. **Pola RAII untuk Kuota Memori**: Mencegah kebocoran kuota dengan penghitungan atomik otomatis saat objek di-drop.
3. **Penyaringan Header & Magic Bytes**: Mencegah serangan polyglot file sebelum decoder memproses konten biner.
