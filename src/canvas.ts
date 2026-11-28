import { native } from "./native.js";
import type { EncodeOptions, ImageFormat } from "./types.js";
import type { Image } from "./image.js";

export class CanvasRenderingContext2D {
  private _canvas: Canvas;

  constructor(canvas: Canvas) {
    this._canvas = canvas;
  }

  set fillStyle(style: string) {
    this._canvas.native.setFillStyle(style);
  }

  set strokeStyle(style: string) {
    this._canvas.native.setStrokeStyle(style);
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
  set fillStyle(style: string) {
    this._native.setFillStyle(style);
  }

  set strokeStyle(style: string) {
    this._native.setStrokeStyle(style);
  }

  set lineWidth(width: number) {
    this._native.setLineWidth(width);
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
