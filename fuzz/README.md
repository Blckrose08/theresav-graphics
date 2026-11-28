# Panduan Fuzz Testing — TheresaV Graphics

Fuzz testing pada TheresaV Graphics dirancang untuk menguji ketahanan parser dan decoder terhadap masukan biner yang cacat, acak, atau berbahaya tanpa terjadi panic atau memory corruption.

Target Fuzzing:
1. `fuzz_png`: Parser dan decoder PNG terhadap payload biner acak.
2. `fuzz_jpeg`: Parser dan decoder JPEG terhadap payload biner acak.
3. `fuzz_svg`: Parser XML SVG terhadap payload string acak (fuzzed XML tags, nesting, entity injections).
4. `fuzz_canvas_path`: Mesin rasterisasi kurva Bézier dan scanline terhadap koordinat ekstrem dan matriks singular.

## Menjalankan Fuzzing dengan cargo-fuzz:

```bash
cargo install cargo-fuzz
cargo fuzz run fuzz_png
cargo fuzz run fuzz_svg
```
