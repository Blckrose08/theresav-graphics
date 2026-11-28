import { performance } from "node:perf_hooks";
import { Graphics } from "../dist/index.js";

async function benchmark(name, iterations, fn) {
  // Warmup
  await fn();

  const start = performance.now();
  for (let i = 0; i < iterations; i++) {
    await fn();
  }
  const end = performance.now();
  const totalMs = end - start;
  const avgMs = totalMs / iterations;
  const opsSec = (iterations / (totalMs / 1000)).toFixed(1);

  console.log(`| ${name.padEnd(28)} | ${iterations.toString().padStart(10)} | ${avgMs.toFixed(3).padStart(10)} ms | ${opsSec.padStart(10)} op/s |`);
}

async function main() {
  console.log("# TheresaV Graphics Engine Performance Benchmarks\n");
  console.log("| Operation                    | Iterations |   Avg Time | Throughput |");
  console.log("|:-----------------------------|:-----------|:-----------|:-----------|");

  // 1. Canvas 2D Drawing
  await benchmark("Canvas 2D Path & Rect Fill", 100, async () => {
    const canvas = Graphics.createCanvas(800, 600);
    const ctx = canvas.getContext("2d");
    ctx.fillStyle = "#1e1e2e";
    ctx.fillRect(0, 0, 800, 600);
    ctx.fillStyle = "#cba6f7";
    ctx.beginPath();
    ctx.arc(400, 300, 150, 0, Math.PI * 2);
    ctx.fill();
  });

  // 2. Canvas Export to PNG
  const canvas = Graphics.createCanvas(500, 500);
  const ctx = canvas.getContext("2d");
  ctx.fillStyle = "blue";
  ctx.fillRect(0, 0, 500, 500);
  const samplePng = await canvas.toBuffer("png");

  await benchmark("PNG Encode (500x500 RGBA)", 50, async () => {
    await canvas.toBuffer("png");
  });

  // 3. PNG Decode
  await benchmark("PNG Decode (500x500 RGBA)", 50, async () => {
    await Graphics.fromBuffer(samplePng);
  });

  // 4. Resize Bilinear
  const img = await Graphics.fromBuffer(samplePng);
  await benchmark("Resize Bilinear (500->250)", 50, async () => {
    const clone = await Graphics.fromBuffer(samplePng);
    clone.resize(250, 250, "bilinear");
  });

  // 5. Gaussian Blur
  await benchmark("Gaussian Blur (500x500)", 20, async () => {
    const clone = await Graphics.fromBuffer(samplePng);
    clone.blur(2.0);
  });

  // 6. Sharpen
  await benchmark("Unsharp Mask Sharpen (500)", 20, async () => {
    const clone = await Graphics.fromBuffer(samplePng);
    clone.sharpen(1.0, 1.5);
  });

  // 7. SVG Rendering
  const svg = `<svg width="200" height="200"><rect x="10" y="10" width="180" height="180" fill="teal" /><circle cx="100" cy="100" r="50" fill="orange" /></svg>`;
  await benchmark("SVG Strict Render (200x200)", 50, async () => {
    await Graphics.renderSvg(svg);
  });

  console.log("\nBenchmarks completed successfully.");
}

main().catch(console.error);
