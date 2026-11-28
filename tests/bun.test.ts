import { expect, test } from "bun:test";
import { Graphics } from "../dist/index.js";

test("TheresaV Graphics Bun Integration", async () => {
  // 1. Canvas
  const canvas = Graphics.createCanvas(300, 150);
  expect(canvas.width).toBe(300);
  expect(canvas.height).toBe(150);

  const ctx = canvas.getContext("2d");
  ctx.fillStyle = "#ff6b6b";
  ctx.fillRect(10, 10, 80, 80);

  const png = await canvas.toBuffer("png");
  expect(png.length).toBeGreaterThan(0);

  // 2. Image manipulation
  const img = await Graphics.fromBuffer(png);
  expect(img.width).toBe(300);
  expect(img.height).toBe(150);

  const resized = await img
    .resize(150, 75)
    .grayscale()
    .invert()
    .toBuffer("png");

  expect(resized.length).toBeGreaterThan(0);

  // 3. SVG rendering
  const svg = `<svg width="60" height="60"><rect x="5" y="5" width="50" height="50" fill="purple" /></svg>`;
  const svgPng = await Graphics.renderSvg(svg);
  expect(svgPng.length).toBeGreaterThan(0);
});
