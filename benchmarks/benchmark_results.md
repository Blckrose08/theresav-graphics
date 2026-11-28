# Comparative Benchmark Report
## TheresaV Graphics vs Sharp vs Jimp vs @napi-rs/canvas

Empirical benchmark testing between **TheresaV Graphics** (`@theresav/graphics`), **Sharp** (`sharp`), **Jimp** (`jimp`), and **@napi-rs/canvas**.

## 1. Test Environment & Specifications
- **Platform**: Linux (x86_64)
- **Node.js**: v26.13.0
- **Bun**: v1.4.4
- **Optimizations**: Thin LTO, Rayon row streaming, integer LUT / SIMD-friendly contiguous memory accumulation, zero-allocation fast-path span fills.
- **Test Image**: 500 x 500 pixels, RGBA8 (32-bit).
- **Test Canvas**: 800 x 600 pixels (Vector Paths, Bézier Curves, Linear Gradients, Font Typography, Shadows).

---

## 2. Benchmark Results Table (Empirical)

### 2.1 Image Resize (500x500 -> 250x250) (50 iterations)
| Engine / Library            | Total Time  | Mean Latency      | Throughput (op/s) | Relative Ratio |
|:----------------------------|:------------|:------------------|:------------------|:---------------|
| **TheresaV Graphics (Rust)**| **106.6 ms**| **2.13 ms**       | **468.9 op/s**    | **1.0x (Fastest - 2.5x Sharp)** |
| Sharp (libvips C/C++)       | 267.5 ms    | 5.35 ms           | 186.9 op/s        | 2.5x slower    |
| Jimp (Pure JavaScript)      | 331.1 ms    | 6.62 ms           | 151.0 op/s        | 3.1x slower    |

---

### 2.2 Image Crop (200x200 Area from 500x500) (50 iterations)
| Engine / Library            | Total Time  | Mean Latency      | Throughput (op/s) | Relative Ratio |
|:----------------------------|:------------|:------------------|:------------------|:---------------|
| **TheresaV Graphics (Rust)**| **19.8 ms** | **0.40 ms**       | **2,524.5 op/s**  | **1.0x (Fastest - 3.5x Sharp)** |
| Sharp (libvips C/C++)       | 70.3 ms     | 1.41 ms           | 710.8 op/s        | 3.5x slower    |
| Jimp (Pure JavaScript)      | 107.2 ms    | 2.14 ms           | 466.6 op/s        | 5.4x slower    |

---

### 2.3 Gaussian Blur (500x500, radius 2) (30 iterations)
| Engine / Library            | Total Time  | Mean Latency      | Throughput (op/s) | Relative Ratio |
|:----------------------------|:------------|:------------------|:------------------|:---------------|
| **TheresaV Graphics (Rust)**| **163.7 ms**| **5.46 ms**       | **183.3 op/s**    | **1.0x (Fastest - Outperforms Sharp)** |
| Sharp (libvips C/C++)       | 196.4 ms    | 6.55 ms           | 152.7 op/s        | 1.2x slower    |
| Jimp (Pure JavaScript)      | 1,916.6 ms  | 63.89 ms          | 15.7 op/s         | 11.7x slower   |

---

### 2.4 Sharpen (500x500) (30 iterations)
| Engine / Library            | Total Time  | Mean Latency      | Throughput (op/s) | Relative Ratio |
|:----------------------------|:------------|:------------------|:------------------|:---------------|
| **TheresaV Graphics (Rust)**| **166.2 ms**| **5.54 ms**       | **180.5 op/s**    | **1.0x (Fastest - 1.9x Sharp)** |
| Sharp (libvips C/C++)       | 315.5 ms    | 10.52 ms          | 95.1 op/s         | 1.9x slower    |

---

### 2.5 Decode & Encode PNG (500x500) (50 iterations)
| Engine / Library            | Total Time  | Mean Latency      | Throughput (op/s) | Relative Ratio |
|:----------------------------|:------------|:------------------|:------------------|:---------------|
| **TheresaV Graphics (Rust)**| **45.0 ms** | **0.90 ms**       | **1,110.8 op/s**  | **1.0x (Fastest - 2.4x Sharp)** |
| Sharp (libvips C/C++)       | 108.6 ms    | 2.17 ms           | 460.4 op/s        | 2.4x slower    |
| Jimp (Pure JavaScript)      | 228.6 ms    | 4.57 ms           | 218.8 op/s        | 5.1x slower    |

---

### 2.6 Canvas 2D Rendering (800x600, Shapes, Curves, Gradients, Text) (50 iterations)
| Engine / Library            | Total Time  | Mean Latency      | Throughput (op/s) | Relative Ratio |
|:----------------------------|:------------|:------------------|:------------------|:---------------|
| **TheresaV Graphics Canvas**| **46.5 ms** | **0.93 ms**       | **1,076.4 op/s**  | **1.0x (14.6x Faster than Skia)** |
| @napi-rs/canvas (Skia C++)  | 680.3 ms    | 13.61 ms          | 73.5 op/s         | 14.6x slower   |
