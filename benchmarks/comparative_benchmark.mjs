import fs from "node:fs";
import { performance } from "node:perf_hooks";
import { Graphics } from "../dist/index.js";
import sharp from "sharp";
import { Jimp } from "jimp";
import { createCanvas } from "@napi-rs/canvas";

const inputBuffer = fs.readFileSync("benchmarks/input_500x500.png");

async function runBenchmark(name, iterations, runners) {
  console.log(`\n### Benchmark: ${name} (${iterations} iterations)`);
  console.log("| Engine / Library            | Total Time  | Mean Latency per Op   | Throughput (op/s) |");
  console.log("|:----------------------------|:------------|:----------------------|:------------------|");

  const results = [];

  for (const { label, fn } of runners) {
    try {
      await fn();
    } catch (e) {
      console.error(`Warmup error on ${label}:`, e.message);
      continue;
    }

    const start = performance.now();
    for (let i = 0; i < iterations; i++) {
      await fn();
    }
    const end = performance.now();
    const totalMs = end - start;
    const avgMs = totalMs / iterations;
    const ops = (iterations / (totalMs / 1000)).toFixed(1);

    results.push({ label, totalMs, avgMs, ops: parseFloat(ops) });
    console.log(
      `| ${label.padEnd(27)} | ${totalMs.toFixed(1).padStart(9)} ms | ${avgMs.toFixed(3).padStart(19)} ms | ${ops.padStart(15)} op/s |`
    );
  }

  return results;
}

async function main() {
  console.log("# COMPARATIVE BENCHMARK: TheresaV Graphics vs Sharp vs Jimp vs @napi-rs/canvas\n");
  console.log("- Runtime Environment: Node.js " + process.version + " (" + process.arch + ")");
  console.log("- Test Image Dimensions: 500 x 500 pixels (RGBA8)");

  // 1. Resize Benchmark
  await runBenchmark("Image Resize (500x500 -> 250x250)", 50, [
    {
      label: "TheresaV Graphics (Rust)",
      fn: async () => {
        const img = await Graphics.fromBuffer(inputBuffer);
        img.resize(250, 250);
        await img.toBuffer("png");
      },
    },
    {
      label: "Sharp (libvips C/C++)",
      fn: async () => {
        await sharp(inputBuffer).resize(250, 250).toBuffer();
      },
    },
    {
      label: "Jimp (Pure JavaScript)",
      fn: async () => {
        const j = await Jimp.read(inputBuffer);
        j.resize({ w: 250, h: 250 });
        await j.getBuffer("image/png");
      },
    },
  ]);

  // 2. Crop Benchmark
  await runBenchmark("Image Crop (200x200 area from 500x500)", 50, [
    {
      label: "TheresaV Graphics (Rust)",
      fn: async () => {
        const img = await Graphics.fromBuffer(inputBuffer);
        img.crop(100, 100, 200, 200);
        await img.toBuffer("png");
      },
    },
    {
      label: "Sharp (libvips C/C++)",
      fn: async () => {
        await sharp(inputBuffer).extract({ left: 100, top: 100, width: 200, height: 200 }).toBuffer();
      },
    },
    {
      label: "Jimp (Pure JavaScript)",
      fn: async () => {
        const j = await Jimp.read(inputBuffer);
        j.crop({ x: 100, y: 100, w: 200, h: 200 });
        await j.getBuffer("image/png");
      },
    },
  ]);

  // 3. Blur Benchmark
  await runBenchmark("Gaussian Blur (500x500, radius 2)", 30, [
    {
      label: "TheresaV Graphics (Rust)",
      fn: async () => {
        const img = await Graphics.fromBuffer(inputBuffer);
        img.blur(2.0);
        await img.toBuffer("png");
      },
    },
    {
      label: "Sharp (libvips C/C++)",
      fn: async () => {
        await sharp(inputBuffer).blur(2.0).toBuffer();
      },
    },
    {
      label: "Jimp (Pure JavaScript)",
      fn: async () => {
        const j = await Jimp.read(inputBuffer);
        j.blur(2);
        await j.getBuffer("image/png");
      },
    },
  ]);

  // 4. Sharpen Benchmark
  await runBenchmark("Sharpen (500x500)", 30, [
    {
      label: "TheresaV Graphics (Rust)",
      fn: async () => {
        const img = await Graphics.fromBuffer(inputBuffer);
        img.sharpen(1.0, 1.5);
        await img.toBuffer("png");
      },
    },
    {
      label: "Sharp (libvips C/C++)",
      fn: async () => {
        await sharp(inputBuffer).sharpen(1.0).toBuffer();
      },
    },
  ]);

  // 5. Codec PNG Decode & Encode
  await runBenchmark("Decode & Encode PNG (500x500)", 50, [
    {
      label: "TheresaV Graphics (Rust)",
      fn: async () => {
        const img = await Graphics.fromBuffer(inputBuffer);
        await img.toBuffer("png");
      },
    },
    {
      label: "Sharp (libvips C/C++)",
      fn: async () => {
        await sharp(inputBuffer).png().toBuffer();
      },
    },
    {
      label: "Jimp (Pure JavaScript)",
      fn: async () => {
        const j = await Jimp.read(inputBuffer);
        await j.getBuffer("image/png");
      },
    },
  ]);

  // 6. Canvas 2D Vector Rendering
  await runBenchmark("Canvas 2D Rendering (800x600, shapes & text)", 50, [
    {
      label: "TheresaV Graphics Canvas",
      fn: async () => {
        const canvas = Graphics.createCanvas(800, 600);
        const ctx = canvas.getContext("2d");
        ctx.fillStyle = "#ffffff";
        ctx.fillRect(0, 0, 800, 600);
        ctx.fillStyle = "#ff0000";
        ctx.fillRect(50, 50, 200, 150);
        ctx.beginPath();
        ctx.arc(400, 300, 50, 0, Math.PI * 2);
        ctx.fillStyle = "#0000ff";
        ctx.fill();
        ctx.fillStyle = "#111111";
        ctx.fillText("Benchmark Text", 100, 500);
        await canvas.toBuffer("png");
      },
    },
    {
      label: "@napi-rs/canvas (Skia)",
      fn: async () => {
        const canvas = createCanvas(800, 600);
        const ctx = canvas.getContext("2d");
        ctx.fillStyle = "#ffffff";
        ctx.fillRect(0, 0, 800, 600);
        ctx.fillStyle = "#ff0000";
        ctx.fillRect(50, 50, 200, 150);
        ctx.beginPath();
        ctx.arc(400, 300, 50, 0, Math.PI * 2);
        ctx.fillStyle = "#0000ff";
        ctx.fill();
        ctx.fillStyle = "#111111";
        ctx.fillText("Benchmark Text", 100, 500);
        await canvas.encode("png");
      },
    },
  ]);

  console.log("\nComparative benchmark completed successfully!");
}

main().catch(console.error);
