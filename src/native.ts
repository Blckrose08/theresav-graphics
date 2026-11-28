import { createRequire } from "node:module";
import { resolve, dirname } from "node:path";
import { fileURLToPath } from "node:url";

const nodeRequire = createRequire(import.meta.url);

function loadNative(): any {
  const candidates = [
    resolve(process.cwd(), "theresav_graphics.node"),
    resolve(dirname(fileURLToPath(import.meta.url)), "../theresav_graphics.node"),
    resolve(dirname(fileURLToPath(import.meta.url)), "theresav_graphics.node"),
  ];

  for (const path of candidates) {
    try {
      return nodeRequire(path);
    } catch {
      // lanjut ke kandidat berikutnya
    }
  }

  // Fallback direct require
  return nodeRequire("./theresav_graphics.node");
}

export const native = loadNative();
