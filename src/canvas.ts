import { native } from "./native.js";
import type { EncodeOptions, ImageFormat } from "./types.js";
import type { Image } from "./image.js";

export class CanvasGradient {
  private _native: any;

  constructor(nativeGradient: any) {
    this._native = nativeGradient;
  }

  get native(): any {
    return this._native;
  }

  addColorStop(offset: number, color: string): void {
    this._native.addColorStop(offset, color);
  }
}

export class CanvasRenderingContext2D {
  private _canvas: Canvas;

  constructor(canvas: Canvas) {
    this._canvas = canvas;
  }

  createLinearGradient(x0: number, y0: number, x1: number, y1: number): CanvasGradient {
    return new CanvasGradient(this._canvas.native.createLinearGradient(x0, y0, x1, y1));
  }

  createRadialGradient(x0: number, y0: number, r0: number, x1: number, y1: number, r1: number): CanvasGradient {
    return new CanvasGradient(this._canvas.native.createRadialGradient(x0, y0, r0, x1, y1, r1));
  }

  set fillStyle(style: string | CanvasGradient | any) {
    if (typeof style === "string") {
      this._canvas.native.setFillStyle(style);
    } else if (style && (style instanceof CanvasGradient || style.native)) {
      this._canvas.native.setFillGradient(style.native || style);
    } else if (style) {
      this._canvas.native.setFillGradient(style);
    }
  }

  set strokeStyle(style: string | CanvasGradient | any) {
    if (typeof style === "string") {
      this._canvas.native.setStrokeStyle(style);
    } else if (style && (style instanceof CanvasGradient || style.native)) {
      this._canvas.native.setStrokeGradient(style.native || style);
    } else if (style) {
      this._canvas.native.setStrokeGradient(style);
    }
  }

  set lineWidth(width: number) {
    this._canvas.native.setLineWidth(width);
  }

  set globalAlpha(alpha: number) {
    this._canvas.native.setGlobalAlpha(alpha);
  }

  set font(fontStr: string) {
    this._canvas.native.setFont(fontStr);
  }

  fillRect(x: number, y: number, w: number, h: number): void {
    this._canvas.native.fillRect(x, y, w, h);
  }

  strokeRect(x: number, y: number, w: number, h: number): void {
    this._canvas.native.strokeRect(x, y, w, h);
  }

  clearRect(x: number, y: number, w: number, h: number): void {
    this._canvas.native.clearRect(x, y, w, h);
  }

  beginPath(): void {
    this._canvas.native.beginPath();
  }

  closePath(): void {
    this._canvas.native.closePath();
  }

  moveTo(x: number, y: number): void {
    this._canvas.native.moveTo(x, y);
  }

  lineTo(x: number, y: number): void {
    this._canvas.native.lineTo(x, y);
  }

  bezierCurveTo(c1x: number, c1y: number, c2x: number, c2y: number, x: number, y: number): void {
    this._canvas.native.bezierCurveTo(c1x, c1y, c2x, c2y, x, y);
  }

  quadraticCurveTo(cx: number, cy: number, x: number, y: number): void {
    this._canvas.native.quadraticCurveTo(cx, cy, x, y);
  }

  rect(x: number, y: number, w: number, h: number): void {
    this._canvas.native.rect(x, y, w, h);
  }

  arc(
    cx: number,
    cy: number,
    radius: number,
    startAngle: number,
    endAngle: number,
    anticlockwise: boolean = false
  ): void {
    this._canvas.native.arc(cx, cy, radius, startAngle, endAngle, anticlockwise);
  }

  fill(): void {
    this._canvas.native.fill();
  }

  stroke(): void {
    this._canvas.native.stroke();
  }

  fillText(text: string, x: number, y: number): void {
    this._canvas.native.fillText(text, x, y);
  }

  drawImage(image: Image, dx: number, dy: number): void {
    this._canvas.native.drawImage(image.native, dx, dy);
  }
}

export class Canvas {
  private _native: any;

  constructor(nativeCanvas: any) {
    this._native = nativeCanvas;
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

  getContext(type: "2d"): CanvasRenderingContext2D {
    if (type !== "2d") {
      throw new Error(`Unsupported context type: ${type}`);
    }
    return new CanvasRenderingContext2D(this);
  }

  // Direct helper methods matching Canvas 2D
  createLinearGradient(x0: number, y0: number, x1: number, y1: number): CanvasGradient {
    return new CanvasGradient(this._native.createLinearGradient(x0, y0, x1, y1));
  }

  createRadialGradient(x0: number, y0: number, r0: number, x1: number, y1: number, r1: number): CanvasGradient {
    return new CanvasGradient(this._native.createRadialGradient(x0, y0, r0, x1, y1, r1));
  }

  set fillStyle(style: string | CanvasGradient) {
    if (typeof style === "string") {
      this._native.setFillStyle(style);
    } else if (style instanceof CanvasGradient) {
      this._native.setFillGradient(style.native);
    }
  }

  set strokeStyle(style: string | CanvasGradient) {
    if (typeof style === "string") {
      this._native.setStrokeStyle(style);
    } else if (style instanceof CanvasGradient) {
      this._native.setStrokeGradient(style.native);
    }
  }

  set lineWidth(width: number) {
    this._native.setLineWidth(width);
  }

  set globalAlpha(alpha: number) {
    this._native.setGlobalAlpha(alpha);
  }

  set font(fontStr: string) {
    this._native.setFont(fontStr);
  }

  fillRect(x: number, y: number, w: number, h: number): void {
    this._native.fillRect(x, y, w, h);
  }

  strokeRect(x: number, y: number, w: number, h: number): void {
    this._native.strokeRect(x, y, w, h);
  }

  clearRect(x: number, y: number, w: number, h: number): void {
    this._native.clearRect(x, y, w, h);
  }

  beginPath(): void {
    this._native.beginPath();
  }

  closePath(): void {
    this._native.closePath();
  }

  moveTo(x: number, y: number): void {
    this._native.moveTo(x, y);
  }

  lineTo(x: number, y: number): void {
    this._native.lineTo(x, y);
  }

  bezierCurveTo(c1x: number, c1y: number, c2x: number, c2y: number, x: number, y: number): void {
    this._native.bezierCurveTo(c1x, c1y, c2x, c2y, x, y);
  }

  quadraticCurveTo(cx: number, cy: number, x: number, y: number): void {
    this._native.quadraticCurveTo(cx, cy, x, y);
  }

  rect(x: number, y: number, w: number, h: number): void {
    this._native.rect(x, y, w, h);
  }

  arc(
    cx: number,
    cy: number,
    radius: number,
    startAngle: number,
    endAngle: number,
    anticlockwise: boolean = false
  ): void {
    this._native.arc(cx, cy, radius, startAngle, endAngle, anticlockwise);
  }

  fill(): void {
    this._native.fill();
  }

  stroke(): void {
    this._native.stroke();
  }

  fillText(text: string, x: number, y: number): void {
    this._native.fillText(text, x, y);
  }

  drawImage(image: Image, dx: number, dy: number): void {
    this._native.drawImage(image.native, dx, dy);
  }

  async toBuffer(format: ImageFormat = "png", options?: EncodeOptions): Promise<Buffer> {
    return this._native.toBuffer(format, options?.quality);
  }

  async toFile(path: string, format: ImageFormat = "png", options?: EncodeOptions): Promise<void> {
    this._native.toFile(path, format, options?.quality);
  }
}
