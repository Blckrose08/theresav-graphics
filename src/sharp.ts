import { Graphics } from "./index.js";
import { Image } from "./image.js";

export interface SharpOptions {
  animated?: boolean;
  limitInputPixels?: number;
}

export interface SharpResizeOptions {
  fit?: "cover" | "contain" | "fill" | "inside" | "outside";
  background?: { r?: number; g?: number; b?: number; alpha?: number };
}

export class SharpPipeline {
  private _inputPromise: Promise<Image>;
  private _format: "png" | "jpeg" | "webp" | "bmp" = "png";
  private _quality: number = 85;

  constructor(input: Buffer | string, _options?: SharpOptions) {
    if (typeof input === "string") {
      this._inputPromise = Graphics.open(input);
    } else {
      this._inputPromise = Graphics.fromBuffer(input);
    }
  }

  resize(width?: number | null, height?: number | null, options?: SharpResizeOptions): this {
    this._inputPromise = this._inputPromise.then(async (img) => {
      const origW = img.width;
      const origH = img.height;
      let targetW = width || origW;
      let targetH = height || origH;

      const fit = options?.fit || "cover";

      if (fit === "inside") {
        const scale = Math.min(targetW / origW, targetH / origH);
        targetW = Math.max(1, Math.round(origW * scale));
        targetH = Math.max(1, Math.round(origH * scale));
        img.resize(targetW, targetH);
        return img;
      }

      if (fit === "contain") {
        const scale = Math.min(targetW / origW, targetH / origH);
        const scaledW = Math.max(1, Math.round(origW * scale));
        const scaledH = Math.max(1, Math.round(origH * scale));

        img.resize(scaledW, scaledH);

        const canvas = Graphics.createCanvas(targetW, targetH);
        const ctx = canvas.getContext("2d");
        const bg = options?.background;
        if (bg && (bg.alpha !== undefined ? bg.alpha > 0 : true)) {
          ctx.fillStyle = `rgba(${bg.r || 0}, ${bg.g || 0}, ${bg.b || 0}, ${bg.alpha !== undefined ? bg.alpha : 1})`;
          ctx.fillRect(0, 0, targetW, targetH);
        }

        const posX = Math.round((targetW - scaledW) / 2);
        const posY = Math.round((targetH - scaledH) / 2);
        ctx.drawImage(img, posX, posY);

        const resBuf = await canvas.toBuffer("png");
        return await Graphics.fromBuffer(resBuf);
      }

      img.resize(targetW, targetH);
      return img;
    });
    return this;
  }

  rotate(degrees: number = 90): this {
    this._inputPromise = this._inputPromise.then((img) => {
      img.rotate(degrees);
      return img;
    });
    return this;
  }

  blur(sigma: number = 1.0): this {
    this._inputPromise = this._inputPromise.then((img) => {
      img.blur(sigma);
      return img;
    });
    return this;
  }

  sharpen(sigma: number = 1.0, amount: number = 1.5): this {
    this._inputPromise = this._inputPromise.then((img) => {
      img.sharpen(sigma, amount);
      return img;
    });
    return this;
  }

  modulate(options: { brightness?: number; saturation?: number }): this {
    this._inputPromise = this._inputPromise.then((img) => {
      if (options.brightness !== undefined) {
        img.brightness(options.brightness);
      }
      return img;
    });
    return this;
  }

  composite(overlays: Array<{ input: Buffer | Image; left?: number; top?: number }>): this {
    this._inputPromise = this._inputPromise.then(async (img) => {
      for (const item of overlays) {
        let overlayImg: Image;
        if (Buffer.isBuffer(item.input)) {
          overlayImg = await Graphics.fromBuffer(item.input);
        } else {
          overlayImg = item.input;
        }
        img.composite(overlayImg, item.left || 0, item.top || 0);
      }
      return img;
    });
    return this;
  }

  clone(): SharpPipeline {
    const cloned = Object.create(SharpPipeline.prototype);
    cloned._inputPromise = this._inputPromise.then((img) => img.clone());
    cloned._format = this._format;
    cloned._quality = this._quality;
    return cloned;
  }

  webp(options?: { quality?: number; alphaQuality?: number; effort?: number; smartSubsample?: boolean }): this {
    this._format = "webp";
    if (options?.quality) this._quality = options.quality;
    return this;
  }

  jpeg(options?: { quality?: number; mozjpeg?: boolean }): this {
    this._format = "jpeg";
    if (options?.quality) this._quality = options.quality;
    return this;
  }

  png(options?: { quality?: number }): this {
    this._format = "png";
    if (options?.quality) this._quality = options.quality;
    return this;
  }

  async metadata(): Promise<{ width: number; height: number; format: string; pages: number }> {
    const img = await this._inputPromise;
    return {
      width: img.width,
      height: img.height,
      format: this._format,
      pages: 1,
    };
  }

  async toBuffer(): Promise<Buffer> {
    const img = await this._inputPromise;
    return img.toBuffer(this._format, { quality: this._quality });
  }

  async toFile(path: string): Promise<void> {
    const img = await this._inputPromise;
    return img.toFile(path, this._format, { quality: this._quality });
  }
}

export function sharp(input: Buffer | string, options?: SharpOptions): SharpPipeline {
  return new SharpPipeline(input, options);
}
export default sharp;
