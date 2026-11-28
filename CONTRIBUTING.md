# Panduan Kontribusi — TheresaV Graphics

Terima kasih atas minat Anda berkontribusi pada TheresaV Graphics!

## Persyaratan Lingkungan Pengembangan

1. **Rust**: Versi 1.80 atau yang lebih baru.
2. **Node.js**: Versi 20+ LTS atau 22+.
3. **Bun**: Versi 1.1+.

## Alur Kerja Pengembangan

1. Fork dan clone repositori.
2. Jalankan pengujian unit Rust pada workspace:
   ```bash
   cargo test --workspace
   ```
3. Periksa kepatuhan linter tanpa peringatan:
   ```bash
   cargo clippy --workspace --all-targets -- -D warnings
   ```
4. Bangun binary release native:
   ```bash
   cargo build -p graphics-bindings --release
   cp target/release/libgraphics_bindings.so theresav_graphics.node
   ```
5. Bangun paket TypeScript dan jalankan pengujian:
   ```bash
   bun x tsc
   node tests/integration_node.mjs
   bun test tests/integration_bun.ts
   ```

## Kebijakan Kode & Keamanan

- Semua kode Rust inti harus aman (100% safe Rust tanpa unsafe block yang tidak perlu).
- Semua input eksternal wajib divalidasi terhadap `SecurityLimits`.
- Pengujian unit wajib disertakan untuk setiap fitur baru atau perbaikan bug.
