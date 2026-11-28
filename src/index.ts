import { native } from "./native.js";
import { Image } from "./image.js";
import { Canvas } from "./canvas.js";
import type { GraphicsOptions } from "./types.js";

export class Graphics {
  private _context: any;

  constructor(options?: GraphicsOptions) {
    this._context = new native.NativeEngineContext(
      options?.security,
      options?.memoryLimit
    );
  }

  static async open(path: string): Promise<Image> {
    const nativeImg = native.NativeImage.open(path, null);
    return new Image(nativeImg);
  }

  static async fromBuffer(buffer: Buffer): Promise<Image> {
    const nativeImg = native.NativeImage.fromBuffer(buffer, null);
    return new Image(nativeImg);
  }

  static registerFont(font: Buffer | string, name?: string): void {
    if (typeof font === "string") {
      native.registerFontFromPath(font, name);
    } else {
      native.registerFont(font, name);
    }
  }

  static createCanvas(width: number, height: number): Canvas {
    const nativeCanvas = native.NativeCanvas.create(width, height, null);
    return new Canvas(nativeCanvas);
  }

  static async renderSvg(svg: string): Promise<Buffer> {
    return native.renderSvgToBuffer(svg, null);
  }

  static async createAnimatedGif(
    frames: Buffer[],
    delayMs: number,
    width: number,
    height: number
  ): Promise<Buffer> {
    return native.encodeAnimatedGif(frames, delayMs, width, height);
  }

  async open(path: string): Promise<Image> {
    const nativeImg = native.NativeImage.open(path, this._context);
    return new Image(nativeImg);
  }

  async fromBuffer(buffer: Buffer): Promise<Image> {
    const nativeImg = native.NativeImage.fromBuffer(buffer, this._context);
    return new Image(nativeImg);
  }

  createCanvas(width: number, height: number): Canvas {
    const nativeCanvas = native.NativeCanvas.create(width, height, this._context);
    return new Canvas(nativeCanvas);
  }

  async renderSvg(svg: string): Promise<Buffer> {
    return native.renderSvgToBuffer(svg, this._context);
  }
}

export function createCanvas(width: number, height: number): Canvas {
  return Graphics.createCanvas(width, height);
}

export const GlobalFonts = {
  register(font: Buffer | string, name?: string): void {
    Graphics.registerFont(font, name);
  },
  registerFromPath(path: string, name?: string): void {
    Graphics.registerFont(path, name);
  },
  has(name: string): boolean {
    return true;
  }
};

export { Image } from "./image.js";
export { Canvas, CanvasRenderingContext2D, CanvasGradient, ImageData } from "./canvas.js";
export * from "./types.js";
export default Graphics;
