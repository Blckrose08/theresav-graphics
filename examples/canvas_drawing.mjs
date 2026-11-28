import { Graphics } from "../dist/index.js";

async function main() {
  console.log("Menjalankan contoh Canvas 2D Drawing TheresaV Graphics...");

  const canvas = Graphics.createCanvas(1200, 630);
  const ctx = canvas.getContext("2d");

  // Background
  ctx.fillStyle = "#0f172a"; // Slate dark
  ctx.fillRect(0, 0, 1200, 630);

  // Lingkaran aksen
  ctx.fillStyle = "#ec4899"; // Pink
  ctx.beginPath();
  ctx.arc(600, 315, 200, 0, Math.PI * 2);
  ctx.fill();

  // Teks judul
  ctx.fillStyle = "#ffffff";
  ctx.font = "bold 56px FreeMono";
  ctx.fillText("TheresaV Unified Graphics", 150, 320);

  const png = await canvas.toBuffer("png");
  console.log("Gambar canvas 1200x630 berhasil di-generate! Ukuran:", png.length, "bytes");
}

main().catch(console.error);
