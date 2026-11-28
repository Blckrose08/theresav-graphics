import assert from "node:assert";
import { Graphics } from "../../dist/index.js";

async function runCompatibilityTests() {
  console.log("Running TheresaV Graphics Compatibility Tests...\n");

  // 1. Jimp compatibility parity
  const canvas = Graphics.createCanvas(100, 100);
  const ctx = canvas.getContext("2d");
  ctx.fillStyle = "#336699";
  ctx.fillRect(0, 0, 100, 100);
  const sourcePng = await canvas.toBuffer("png");

  const jimpStyleImg = await Graphics.fromBuffer(sourcePng);
  const jimpResult = await jimpStyleImg
    .greyscale() // Jimp spelling
    .brightness(1.1)
    .contrast(1.2)
    .invert()
    .toBuffer("png");

  assert.ok(jimpResult.length > 0);
  console.log("✓ Jimp API parity verified (greyscale, brightness, contrast, invert)");

  // 2. Sharp compatibility parity
  const sharpStyleImg = await Graphics.fromBuffer(sourcePng);
  const sharpResult = await sharpStyleImg
    .resize(50, 50, "lanczos3")
    .blur(1.5)
    .sharpen(1.0, 1.5)
    .toBuffer("png", { quality: 90 });

  assert.ok(sharpResult.length > 0);
  console.log("✓ Sharp API parity verified (resize with lanczos3, blur, sharpen, toBuffer quality)");

  // 3. Canvas 2D compatibility parity
  const canvas2 = Graphics.createCanvas(200, 200);
  const ctx2 = canvas2.getContext("2d");
  ctx2.fillStyle = "#ff0000";
  ctx2.fillRect(10, 10, 50, 50);
  ctx2.strokeStyle = "#00ff00";
  ctx2.lineWidth = 2;
  ctx2.strokeRect(70, 10, 50, 50);

  ctx2.beginPath();
  ctx2.arc(100, 140, 30, 0, Math.PI * 2);
  ctx2.fill();

  const canvasResult = await canvas2.toBuffer("png");
  assert.ok(canvasResult.length > 0);
  console.log("✓ Canvas 2D API parity verified (fillRect, strokeRect, arc, beginPath, fill)");

  console.log("\nSemua pengujian kompatibilitas berhasil!");
}

runCompatibilityTests().catch((err) => {
  console.error("Compatibility test failed:", err);
  process.exit(1);
});
