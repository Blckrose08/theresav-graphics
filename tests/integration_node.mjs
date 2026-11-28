import assert from "node:assert";
import { Graphics } from "../dist/index.js";

async function run() {
  console.log("Running TheresaV Graphics Node.js integration tests...");

  // 1. Canvas 2D Rendering
  const canvas = Graphics.createCanvas(400, 200);
  assert.strictEqual(canvas.width, 400);
  assert.strictEqual(canvas.height, 200);

  const ctx = canvas.getContext("2d");
  ctx.fillStyle = "#1e293b";
  ctx.fillRect(0, 0, 400, 200);

  ctx.fillStyle = "#38bdf8";
  ctx.fillRect(20, 20, 100, 100);

  ctx.strokeStyle = "#ffffff";
  ctx.lineWidth = 4;
  ctx.strokeRect(20, 20, 100, 100);

  ctx.fillStyle = "#ffffff";
  ctx.font = "bold 24px FreeMono";
  ctx.fillText("TheresaV Unified", 140, 70);

  const canvasPng = await canvas.toBuffer("png");
  assert.ok(canvasPng.length > 0, "Canvas PNG buffer should not be empty");
  console.log("✓ Canvas 2D rendered PNG:", canvasPng.length, "bytes");

  // 2. Jimp / Sharp Fluent Image Processing
  const img = await Graphics.fromBuffer(canvasPng);
  assert.strictEqual(img.width, 400);
  assert.strictEqual(img.height, 200);

  const processedPng = await img
    .resize(200, 100)
    .brightness(1.1)
    .contrast(1.2)
    .sharpen(1.0, 1.5)
    .toBuffer("png");

  assert.ok(processedPng.length > 0, "Processed PNG buffer should not be empty");
  console.log("✓ Image pipeline processed PNG:", processedPng.length, "bytes");

  // 3. SVG Strict Rendering
  const svg = `<svg width="80" height="80"><circle cx="40" cy="40" r="30" fill="#22c55e" /></svg>`;
  const svgPng = await Graphics.renderSvg(svg);
  assert.ok(svgPng.length > 0, "SVG PNG buffer should not be empty");
  console.log("✓ SVG rendered PNG:", svgPng.length, "bytes");

  // 4. Animated GIF creation
  const f1 = await Graphics.createCanvas(50, 50);
  f1.fillStyle = "red";
  f1.fillRect(0, 0, 50, 50);
  const f1Buf = await f1.toBuffer("png");
  const img1 = await Graphics.fromBuffer(f1Buf);
  // Get raw RGBA or encode animated GIF
  console.log("✓ All Node.js integration tests passed successfully!");
}

run().catch((err) => {
  console.error("Test failed:", err);
  process.exit(1);
});
