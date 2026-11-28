import { native } from "./native.js";
import type { EncodeOptions, ImageFormat, ResizeFilter } from "./types.js";

export class Image {
  private _native: any;

  constructor(nativeImage: any) {
    this._native = nativeImage;
  }

  get width(): number {
    return this._native.width();
  }

  get height(): number {
    return this._native.height();
  }

  get native(): any {
    return this._native;
  }

  resize(width: number, height: number, filter: ResizeFilter = "bilinear"): this {
    this._native.resize(width, height, filter);
    return this;
  }

  crop(x: number, y: number, width: number, height: number): this {
    this._native.crop(x, y, width, height);
    return this;
  }

  extract(options: { left: number; top: number; width: number; height: number }): this {
    return this.crop(options.left, options.top, options.width, options.height);
  }

  flip(): this {
    this._native.flip();
    return this;
  }

  flop(): this {
    this._native.flop();
    return this;
  }

  rotate(degrees: number = 90): this {
    const norm = ((degrees % 360) + 360) % 360;
    if (norm === 90) {
      this._native.rotate90();
    } else if (norm === 180) {
      this._native.rotate90();
      this._native.rotate90();
    } else if (norm === 270) {
      this._native.rotate90();
      this._native.rotate90();
      this._native.rotate90();
    }
    return this;
  }

  grayscale(): this {
    this._native.grayscale();
    return this;
  }

  greyscale(): this {
    return this.grayscale();
  }

  invert(): this {
    this._native.invert();
    return this;
  }

  brightness(factor: number): this {
    this._native.brightness(factor);
    return this;
  }

  contrast(factor: number): this {
    this._native.contrast(factor);
    return this;
  }

  gamma(factor: number): this {
    this._native.gamma(factor);
    return this;
  }

  blur(sigma: number = 1.0): this {
    this._native.blur(sigma);
    return this;
  }

  sharpen(sigma: number = 1.0, amount: number = 1.5): this {
    this._native.sharpen(sigma, amount);
    return this;
  }

  composite(overlay: Image, x: number = 0, y: number = 0, opacity: number = 1.0): this {
    this._native.composite(overlay.native, x, y, opacity);
    return this;
  }

  clone(): Image {
    const nativeCloned = this._native.cloneImage();
    return new Image(nativeCloned);
  }

  async toBuffer(format: ImageFormat = "png", options?: EncodeOptions): Promise<Buffer> {
    return this._native.toBuffer(format, options?.quality);
  }

  async toFile(path: string, format: ImageFormat = "png", options?: EncodeOptions): Promise<void> {
    this._native.toFile(path, format, options?.quality);
  }
}
