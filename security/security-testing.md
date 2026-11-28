# Pengujian Keamanan (Security Testing)

## Strategi Pengujian Keamanan TheresaV

Pengujian keamanan pada TheresaV Graphics mencakup:

1. **Uji Batas Numerik & Dimensi**:
   - Uji batas maksimum piksel dan overflow aritmatika perkalian (`u32::MAX`, perkalian stride).
   - Penolakan terhadap dimensi 0x0 atau dimensi yang melampaui profil keamanan aktif.

2. **Uji Validasi Input Non-Finite**:
   - Memastikan nilai `NaN`, `+Infinity`, dan `-Infinity` pada koordinat dan matriks transformasi selalu ditolak dengan `SecurityError::NonFiniteCoordinate`.

3. **Uji Proteksi Path Traversal**:
   - Memverifikasi pencegahan akses path yang memuat `..`, karakter null byte, dan direktori yang tidak sah.

4. **Uji Isolasi Kuota Memori (OOM Guard)**:
   - Pengujian stres konkurensi alokasi yang membuktikan `MemoryManager` menolak alokasi yang melebihi kuota secara atomik.
