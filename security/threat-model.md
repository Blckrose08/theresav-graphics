# Model Ancaman Keamanan (Threat Model) — TheresaV Graphics

## 1. Lingkup & Batas Kepercayaan (Trust Boundaries)
TheresaV Graphics beroperasi sebagai mesin pemrosesan citra dan rendering untuk runtime Node.js dan Bun. Masukan (input) dari JavaScript, file unggahan pengguna, dan aliran data eksternal **tidak pernah dipercaya (untrusted)**.

### Titik Masuk (Entry Points):
1. **Buffer & File Input**: Data biner gambar dari filesystem, buffer memori JavaScript (`Buffer`, `Uint8Array`, `ArrayBuffer`).
2. **Argumen API JavaScript**: Parameter lebar, tinggi, koordinat, transformasi matriks, opsi filter.
3. **Format Dokumen Vektor (SVG)**: Dokumen XML dengan potensi eksploitasi rekursif, entitas eksternal, atau script tersembunyi.
4. **Format Font**: File TrueType/OpenType dengan potensi tabel korup atau perulangan tak berujung.

## 2. Vektor Serangan & Mitigasi

### A. Decompression Bombs & Serangan Alokasi OOM
- **Ancaman**: Gambar berukuran kecil (beberapa kilobyte) namun saat didekode mengembang menjadi gigabyte data piksel.
- **Mitigasi**: Pemeriksaan dimensi header secara ketat terhadap profil keamanan (`SecurityProfile`). Alokasi buffer divalidasi ke `MemoryManager` sebelum eksekusi, dengan batas kuota atomik yang membatalkan operasi sebelum memori OS habis.

### B. Integer Overflow pada Penghitungan Dimensi & Buffer
- **Ancaman**: Perkalian `width * height * bpp` menghasilkan overflow, menyebabkan alokasi buffer yang terlalu kecil sehingga terjadi buffer overflow (*heap out-of-bounds write*).
- **Mitigasi**: Penggunaan eksklusif *checked arithmetic* (`checked_mul`, `checked_add`) pada seluruh penghitungan stride dan ukuran buffer.

### C. Pembacaan Memori Tak Terinisialisasi (Uninitialized Memory Leak)
- **Ancaman**: Pembuatan buffer baru membocorkan sisa-sisa memori sensitif dari alokasi sebelumnya ke ruang alamat JavaScript.
- **Mitigasi**: Semua alokasi buffer di `ManagedBuffer` dijamin terisi nol (*zero-initialized*).

### D. Path Traversal & Manipulasi Filesystem
- **Ancaman**: Input nama file seperti `../../etc/passwd` untuk membaca atau menimpa file sistem.
- **Mitigasi**: `SecurityValidator::validate_path` memeriksa setiap komponen path terhadap `..`, null byte, dan batasan direktori kerja. Profil `Strict` dan `Hardened` membatasi atau menonaktifkan penulisan filesystem.

### E. Canvas NaN / Infinity Poisoning
- **Ancaman**: Input non-finite float pada koordinat path, matriks affine, atau radius menyebabkan loop tak berujung pada rasterizer.
- **Mitigasi**: Seluruh koordinat dan matriks divalidasi dengan `is_finite()` sebelum proses rasterisasi.
