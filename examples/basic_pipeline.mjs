import { Graphics } from "../dist/index.js";

async function main() {
  console.log("Menjalankan contoh Image Pipeline TheresaV Graphics...");

  // 1. Buat citra dasar menggunakan Canvas
  const canvas = Graphics.createCanvas(800, 600);
  const ctx = canvas.getContext("2d");
  ctx.fillStyle = "#2563eb"; // Blue
  ctx.fillRect(0, 0, 800, 600);
  ctx.fillStyle = "#f59e0b"; // Amber
  ctx.beginPath();
  ctx.arc(400, 300, 150, 0, Math.PI * 2);
  ctx.fill();

  const sourceBuffer = await canvas.toBuffer("png");

  // 2. Rantai manipulasi citra ala Jimp & Sharp
  const image = await Graphics.fromBuffer(sourceBuffer);
  const outputBuffer = await image
    .resize(400, 300, "lanczos3")
    .brightness(1.1)
    .contrast(1.2)
    .sharpen(1.0, 1.5)
    .toBuffer("png");

  console.log("Hasil pipeline berhasil dibuat! Ukuran buffer:", outputBuffer.length, "bytes");
}

main().catch(console.error);
