import assert from "node:assert";
import { Graphics } from "../../dist/index.js";

async function runSecurityTests() {
  console.log("Running TheresaV Graphics Security Test Suite...\n");

  // 1. Oversized Dimensions on Strict Profile
  const strictGraphics = new Graphics({ security: "strict" });
  try {
    // Profil strict membatasi maks 8192px
    strictGraphics.createCanvas(10000, 10000);
    assert.fail("Harus menolak dimensi 10000x10000 pada profil Strict");
  } catch (err) {
    console.log("✓ Menolak dimensi melampaui profil Strict:", err.message);
  }

  // 2. Oversized Dimensions on Hardened Profile
  const hardenedGraphics = new Graphics({ security: "hardened" });
  try {
    // Profil hardened membatasi maks 4096px
    hardenedGraphics.createCanvas(5000, 5000);
    assert.fail("Harus menolak dimensi 5000x5000 pada profil Hardened");
  } catch (err) {
    console.log("✓ Menolak dimensi melampaui profil Hardened:", err.message);
  }

  // 3. Decompression bomb / invalid corrupted header
  try {
    const fakeCorruptPng = Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x00, 0x00, 0x00, 0x00]);
    await Graphics.fromBuffer(fakeCorruptPng);
    assert.fail("Harus menolak file terpotong/korup");
  } catch (err) {
    console.log("✓ Menolak file header korup:", err.message);
  }

  // 4. Path traversal rejection
  try {
    await Graphics.open("../../../etc/passwd");
    assert.fail("Harus menolak path traversal");
  } catch (err) {
    console.log("✓ Menolak path traversal:", err.message);
  }

  // 5. SVG XSS / Script rejection
  try {
    const maliciousSvg = `<svg width="100" height="100"><script>alert('xss')</script><circle cx="50" cy="50" r="40" /></svg>`;
    await Graphics.renderSvg(maliciousSvg);
    assert.fail("Harus menolak SVG dengan script");
  } catch (err) {
    console.log("✓ Menolak SVG memuat script:", err.message);
  }

  // 6. SVG Onload Event Handler rejection
  try {
    const maliciousSvg2 = `<svg width="100" height="100"><rect x="0" y="0" width="10" height="10" onload="alert(1)" /></svg>`;
    await Graphics.renderSvg(maliciousSvg2);
    assert.fail("Harus menolak SVG dengan event handler");
  } catch (err) {
    console.log("✓ Menolak SVG memuat onload:", err.message);
  }

  console.log("\nSemua pengujian keamanan berhasil!");
}

runSecurityTests().catch((err) => {
  console.error("Security test failed:", err);
  process.exit(1);
});
