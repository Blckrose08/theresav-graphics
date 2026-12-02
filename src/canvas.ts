import { native } from "./native.js";
import type { EncodeOptions, ImageFormat } from "./types.js";
import type { Image } from "./image.js";

export class Path2D {
  private _d: string;
  private _commands: Array<{ cmd: string; args: number[] }> = [];

  constructor(path?: string | Path2D) {
    if (path instanceof Path2D) {
      this._d = path._d;
      this._commands = [...path._commands];
    } else if (typeof path === "string") {
      this._d = path;
      this._parseSvgPath(path);
    } else {
      this._d = "";
    }
  }

  private _parseSvgPath(d: string): void {
    const tokens = d.match(/[a-zA-Z]|[-+]?(?:\d*\.\d+|\d+)(?:[eE][-+]?\d+)?/g);
    if (!tokens) return;

    let i = 0;
    let cmd = "";
    let cx = 0, cy = 0, sx = 0, sy = 0;

    const nextNum = () => parseFloat(tokens[i++]);
    const hasNum = () => i < tokens.length && !/^[a-zA-Z]$/.test(tokens[i]);

    while (i < tokens.length) {
      if (/^[a-zA-Z]$/.test(tokens[i])) {
        cmd = tokens[i++];
        if (cmd === "Z" || cmd === "z") {
          this._commands.push({ cmd: "Z", args: [] });
          cx = sx;
          cy = sy;
          continue;
        }
      }

      switch (cmd) {
        case "M":
        case "m": {
          let first = true;
          while (hasNum()) {
            let x = nextNum();
            let y = nextNum();
            if (cmd === "m") {
              x += cx;
              y += cy;
            }
            if (first) {
              this._commands.push({ cmd: "M", args: [x, y] });
              sx = x;
              sy = y;
              first = false;
            } else {
              this._commands.push({ cmd: "L", args: [x, y] });
            }
            cx = x;
            cy = y;
          }
          break;
        }
        case "L":
        case "l": {
          while (hasNum()) {
            let x = nextNum();
            let y = nextNum();
            if (cmd === "l") {
              x += cx;
              y += cy;
            }
            this._commands.push({ cmd: "L", args: [x, y] });
            cx = x;
            cy = y;
          }
          break;
        }
        case "H":
        case "h": {
          while (hasNum()) {
            let x = nextNum();
            if (cmd === "h") x += cx;
            this._commands.push({ cmd: "L", args: [x, cy] });
            cx = x;
          }
          break;
        }
        case "V":
        case "v": {
          while (hasNum()) {
            let y = nextNum();
            if (cmd === "v") y += cy;
            this._commands.push({ cmd: "L", args: [cx, y] });
            cy = y;
          }
          break;
        }
        case "C":
        case "c": {
          while (hasNum()) {
            let c1x = nextNum(), c1y = nextNum();
            let c2x = nextNum(), c2y = nextNum();
            let x = nextNum(), y = nextNum();
            if (cmd === "c") {
              c1x += cx; c1y += cy;
              c2x += cx; c2y += cy;
              x += cx; y += cy;
            }
            this._commands.push({ cmd: "C", args: [c1x, c1y, c2x, c2y, x, y] });
            cx = x;
            cy = y;
          }
          break;
        }
        case "Q":
        case "q": {
          while (hasNum()) {
            let qx = nextNum(), qy = nextNum();
            let x = nextNum(), y = nextNum();
            if (cmd === "q") {
              qx += cx; qy += cy;
              x += cx; y += cy;
            }
            this._commands.push({ cmd: "Q", args: [qx, qy, x, y] });
            cx = x;
            cy = y;
          }
          break;
        }
        default: {
          if (hasNum()) i++;
          break;
        }
      }
    }
  }

  moveTo(x: number, y: number): void {
    this._commands.push({ cmd: "M", args: [x, y] });
  }
  lineTo(x: number, y: number): void {
    this._commands.push({ cmd: "L", args: [x, y] });
  }
  bezierCurveTo(c1x: number, c1y: number, c2x: number, c2y: number, x: number, y: number): void {
    this._commands.push({ cmd: "C", args: [c1x, c1y, c2x, c2y, x, y] });
  }
  quadraticCurveTo(cx: number, cy: number, x: number, y: number): void {
    this._commands.push({ cmd: "Q", args: [cx, cy, x, y] });
  }
  rect(x: number, y: number, w: number, h: number): void {
    this.moveTo(x, y);
    this.lineTo(x + w, y);
    this.lineTo(x + w, y + h);
    this.lineTo(x, y + h);
    this.closePath();
  }
  closePath(): void {
    this._commands.push({ cmd: "Z", args: [] });
  }

  _replay(ctx: { beginPath(): void; moveTo(x: number, y: number): void; lineTo(x: number, y: number): void; bezierCurveTo(c1x: number, c1y: number, c2x: number, c2y: number, x: number, y: number): void; quadraticCurveTo(cx: number, cy: number, x: number, y: number): void; closePath(): void }): void {
    ctx.beginPath();
    for (const { cmd, args } of this._commands) {
      if (cmd === "M") ctx.moveTo(args[0], args[1]);
      else if (cmd === "L") ctx.lineTo(args[0], args[1]);
      else if (cmd === "C") ctx.bezierCurveTo(args[0], args[1], args[2], args[3], args[4], args[5]);
      else if (cmd === "Q") ctx.quadraticCurveTo(args[0], args[1], args[2], args[3]);
      else if (cmd === "Z") ctx.closePath();
    }
  }
}

export class ImageData {
  readonly width: number;
  readonly height: number;
  readonly data: Uint8ClampedArray;

  constructor(width: number, height: number);
  constructor(data: Uint8ClampedArray | Uint8Array | Buffer, width: number, height?: number);
  constructor(arg1: any, arg2?: number, arg3?: number) {
    if (typeof arg1 === "number") {
      this.width = arg1;
      this.height = arg2!;
      this.data = new Uint8ClampedArray(this.width * this.height * 4);
    } else {
      this.data = arg1 instanceof Uint8ClampedArray ? arg1 : new Uint8ClampedArray(arg1.buffer || arg1);
      this.width = arg2!;
      this.height = arg3 || (this.data.length / (this.width * 4));
    }
  }
}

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

  get canvas(): Canvas {
    return this._canvas;
  }

  // 1. Transform & State Stack
  save(): void {
    this._canvas.native.save();
  }

  restore(): void {
    this._canvas.native.restore();
  }

  translate(x: number, y: number): void {
    this._canvas.native.translate(x, y);
  }

  scale(sx: number, sy: number): void {
    this._canvas.native.scale(sx, sy);
  }

  rotate(angle: number): void {
    this._canvas.native.rotate(angle);
  }

  setTransform(a: number, b: number, c: number, d: number, e: number, f: number): void {
    this._canvas.native.setTransform(a, b, c, d, e, f);
  }

  resetTransform(): void {
    this._canvas.native.resetTransform();
  }

  transform(a: number, b: number, c: number, d: number, e: number, f: number): void {
    this._canvas.native.transform(a, b, c, d, e, f);
  }

  clip(_fillRule?: string): void {
    this._canvas.native.clip();
  }

  // 2. Gradients & Styles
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

  set lineCap(cap: string) {
    this._canvas.native.setLineCap(cap);
  }

  set lineJoin(join: string) {
    this._canvas.native.setLineJoin(join);
  }

  set miterLimit(limit: number) {
    this._canvas.native.setMiterLimit(limit);
  }

  set globalAlpha(alpha: number) {
    this._canvas.native.setGlobalAlpha(alpha);
  }

  set globalCompositeOperation(op: string) {
    this._canvas.native.setGlobalCompositeOperation(op);
  }

  set filter(_filter: string) {}

  set imageSmoothingEnabled(_enabled: boolean) {}

  set imageSmoothingQuality(_quality: string) {}

  // 3. Shadows
  set shadowColor(color: string) {
    this._canvas.native.setShadowColor(color);
  }

  set shadowBlur(blur: number) {
    this._canvas.native.setShadowBlur(blur);
  }

  set shadowOffsetX(ox: number) {
    this._canvas.native.setShadowOffsetX(ox);
  }

  set shadowOffsetY(oy: number) {
    this._canvas.native.setShadowOffsetY(oy);
  }

  // 4. Font & Typography
  set font(fontStr: string) {
    this._canvas.native.setFont(fontStr);
  }

  set textAlign(align: string) {
    this._canvas.native.setTextAlign(align);
  }

  set textBaseline(baseline: string) {
    this._canvas.native.setTextBaseline(baseline);
  }

  measureText(text: string): { width: number; [key: string]: number } {
    return this._canvas.native.measureText(text);
  }

  fillText(text: string, x: number, y: number): void {
    this._canvas.native.fillText(text, x, y);
  }

  strokeText(text: string, x: number, y: number): void {
    this._canvas.native.fillText(text, x, y);
  }

  // 5. Rectangles
  fillRect(x: number, y: number, w: number, h: number): void {
    this._canvas.native.fillRect(x, y, w, h);
  }

  strokeRect(x: number, y: number, w: number, h: number): void {
    this._canvas.native.strokeRect(x, y, w, h);
  }

  clearRect(x: number, y: number, w: number, h: number): void {
    this._canvas.native.clearRect(x, y, w, h);
  }

  // 6. Path APIs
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

  roundRect(x: number, y: number, w: number, h: number, radii: number | number[] = 0): void {
    let rtl = 0, rtr = 0, rbr = 0, rbl = 0;
    if (typeof radii === "number") {
      rtl = rtr = rbr = rbl = radii;
    } else if (Array.isArray(radii)) {
      if (radii.length === 1) {
        rtl = rtr = rbr = rbl = radii[0];
      } else if (radii.length === 2) {
        rtl = rbr = radii[0];
        rtr = rbl = radii[1];
      } else if (radii.length === 3) {
        rtl = radii[0];
        rtr = rbl = radii[1];
        rbr = radii[2];
      } else if (radii.length >= 4) {
        [rtl, rtr, rbr, rbl] = radii;
      }
    }
    this._canvas.native.roundRect(x, y, w, h, rtl, rtr, rbr, rbl);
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

  arcTo(x1: number, y1: number, x2: number, y2: number, radius: number): void {
    this._canvas.native.arcTo(x1, y1, x2, y2, radius);
  }

  ellipse(
    cx: number,
    cy: number,
    radiusX: number,
    radiusY: number,
    rotation: number,
    startAngle: number,
    endAngle: number,
    anticlockwise: boolean = false
  ): void {
    this._canvas.native.ellipse(cx, cy, radiusX, radiusY, rotation, startAngle, endAngle, anticlockwise);
  }

  fill(pathOrRule?: Path2D | string): void {
    if (pathOrRule instanceof Path2D) {
      pathOrRule._replay(this);
    }
    this._canvas.native.fill();
  }

  stroke(path?: Path2D): void {
    if (path instanceof Path2D) {
      path._replay(this);
    }
    this._canvas.native.stroke();
  }

  // 7. Image Drawing
  drawImage(
    image: Image | Canvas,
    arg1: number,
    arg2: number,
    arg3?: number,
    arg4?: number,
    arg5?: number,
    arg6?: number,
    arg7?: number,
    arg8?: number
  ): void {
    const iw = image.width;
    const ih = image.height;
    const isCanvas = image instanceof Canvas || (image as any).getContext !== undefined;

    if (isCanvas) {
      if (arg5 !== undefined && arg6 !== undefined && arg7 !== undefined && arg8 !== undefined) {
        this._canvas.native.drawCanvas(image.native, arg1, arg2, arg3!, arg4!, arg5, arg6, arg7, arg8);
      } else if (arg3 !== undefined && arg4 !== undefined) {
        this._canvas.native.drawCanvas(image.native, 0, 0, iw, ih, arg1, arg2, arg3, arg4);
      } else {
        this._canvas.native.drawCanvas(image.native, 0, 0, iw, ih, arg1, arg2, iw, ih);
      }
      return;
    }

    if (arg5 !== undefined && arg6 !== undefined && arg7 !== undefined && arg8 !== undefined) {
      this._canvas.native.drawImage(image.native, arg1, arg2, arg3!, arg4!, arg5, arg6, arg7, arg8);
    } else if (arg3 !== undefined && arg4 !== undefined) {
      this._canvas.native.drawImage(image.native, 0, 0, iw, ih, arg1, arg2, arg3, arg4);
    } else {
      this._canvas.native.drawImage(image.native, 0, 0, iw, ih, arg1, arg2, iw, ih);
    }
  }

  // 8. Pixel & ImageData
  getImageData(sx: number, sy: number, sw: number, sh: number): ImageData {
    const res = this._canvas.native.getImageData(Math.floor(sx), Math.floor(sy), Math.floor(sw), Math.floor(sh));
    return new ImageData(new Uint8ClampedArray(res.data.buffer || res.data), res.width, res.height);
  }

  putImageData(imageData: { data: Buffer | Uint8Array | Uint8ClampedArray; width: number; height: number }, dx: number, dy: number): void {
    const buf = Buffer.isBuffer(imageData.data) ? imageData.data : Buffer.from(imageData.data.buffer || imageData.data);
    this._canvas.native.putImageData(buf, Math.floor(dx), Math.floor(dy), imageData.width, imageData.height);
  }

  createImageData(width: number, height: number): ImageData {
    return new ImageData(width, height);
  }
}

export class Canvas {
  private _native: any;
  private _context2d: CanvasRenderingContext2D | null = null;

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
    if (!this._context2d) {
      this._context2d = new CanvasRenderingContext2D(this);
    }
    return this._context2d;
  }

  // Direct shortcuts matching Canvas 2D
  save(): void {
    this._native.save();
  }

  restore(): void {
    this._native.restore();
  }

  translate(x: number, y: number): void {
    this._native.translate(x, y);
  }

  scale(sx: number, sy: number): void {
    this._native.scale(sx, sy);
  }

  rotate(angle: number): void {
    this._native.rotate(angle);
  }

  setTransform(a: number, b: number, c: number, d: number, e: number, f: number): void {
    this._native.setTransform(a, b, c, d, e, f);
  }

  transform(a: number, b: number, c: number, d: number, e: number, f: number): void {
    this._native.transform(a, b, c, d, e, f);
  }

  clip(): void {
    this._native.clip();
  }

  resetTransform(): void {
    this._native.resetTransform();
  }

  createLinearGradient(x0: number, y0: number, x1: number, y1: number): CanvasGradient {
    return new CanvasGradient(this._native.createLinearGradient(x0, y0, x1, y1));
  }

  createRadialGradient(x0: number, y0: number, r0: number, x1: number, y1: number, r1: number): CanvasGradient {
    return new CanvasGradient(this._native.createRadialGradient(x0, y0, r0, x1, y1, r1));
  }

  set fillStyle(style: string | CanvasGradient | any) {
    if (typeof style === "string") {
      this._native.setFillStyle(style);
    } else if (style && (style instanceof CanvasGradient || style.native)) {
      this._native.setFillGradient(style.native || style);
    } else if (style) {
      this._native.setFillGradient(style);
    }
  }

  set strokeStyle(style: string | CanvasGradient | any) {
    if (typeof style === "string") {
      this._native.setStrokeStyle(style);
    } else if (style && (style instanceof CanvasGradient || style.native)) {
      this._native.setStrokeGradient(style.native || style);
    } else if (style) {
      this._native.setStrokeGradient(style);
    }
  }

  set lineWidth(width: number) {
    this._native.setLineWidth(width);
  }

  set lineCap(cap: string) {
    this._native.setLineCap(cap);
  }

  set lineJoin(join: string) {
    this._native.setLineJoin(join);
  }

  set miterLimit(limit: number) {
    this._native.setMiterLimit(limit);
  }

  set globalAlpha(alpha: number) {
    this._native.setGlobalAlpha(alpha);
  }

  set globalCompositeOperation(op: string) {
    this._native.setGlobalCompositeOperation(op);
  }

  set shadowColor(color: string) {
    this._native.setShadowColor(color);
  }

  set shadowBlur(blur: number) {
    this._native.setShadowBlur(blur);
  }

  set shadowOffsetX(ox: number) {
    this._native.setShadowOffsetX(ox);
  }

  set shadowOffsetY(oy: number) {
    this._native.setShadowOffsetY(oy);
  }

  set font(fontStr: string) {
    this._native.setFont(fontStr);
  }

  set textAlign(align: string) {
    this._native.setTextAlign(align);
  }

  set textBaseline(baseline: string) {
    this._native.setTextBaseline(baseline);
  }

  measureText(text: string): { width: number; [key: string]: number } {
    return this._native.measureText(text);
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

  roundRect(x: number, y: number, w: number, h: number, radii: number | number[] = 0): void {
    let rtl = 0, rtr = 0, rbr = 0, rbl = 0;
    if (typeof radii === "number") {
      rtl = rtr = rbr = rbl = radii;
    } else if (Array.isArray(radii)) {
      if (radii.length === 1) {
        rtl = rtr = rbr = rbl = radii[0];
      } else if (radii.length === 2) {
        rtl = rbr = radii[0];
        rtr = rbl = radii[1];
      } else if (radii.length === 3) {
        rtl = radii[0];
        rtr = rbl = radii[1];
        rbr = radii[2];
      } else if (radii.length >= 4) {
        [rtl, rtr, rbr, rbl] = radii;
      }
    }
    this._native.roundRect(x, y, w, h, rtl, rtr, rbr, rbl);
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

  ellipse(
    cx: number,
    cy: number,
    radiusX: number,
    radiusY: number,
    rotation: number,
    startAngle: number,
    endAngle: number,
    anticlockwise: boolean = false
  ): void {
    this._native.ellipse(cx, cy, radiusX, radiusY, rotation, startAngle, endAngle, anticlockwise);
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

  strokeText(text: string, x: number, y: number): void {
    this._native.fillText(text, x, y);
  }

  drawImage(
    image: Image | Canvas,
    arg1: number,
    arg2: number,
    arg3?: number,
    arg4?: number,
    arg5?: number,
    arg6?: number,
    arg7?: number,
    arg8?: number
  ): void {
    const iw = image.width;
    const ih = image.height;
    const isCanvas = image instanceof Canvas || (image as any).getContext !== undefined;

    if (isCanvas) {
      if (arg5 !== undefined && arg6 !== undefined && arg7 !== undefined && arg8 !== undefined) {
        this._native.drawCanvas(image.native, arg1, arg2, arg3!, arg4!, arg5, arg6, arg7, arg8);
      } else if (arg3 !== undefined && arg4 !== undefined) {
        this._native.drawCanvas(image.native, 0, 0, iw, ih, arg1, arg2, arg3, arg4);
      } else {
        this._native.drawCanvas(image.native, 0, 0, iw, ih, arg1, arg2, iw, ih);
      }
      return;
    }

    if (arg5 !== undefined && arg6 !== undefined && arg7 !== undefined && arg8 !== undefined) {
      this._native.drawImage(image.native, arg1, arg2, arg3!, arg4!, arg5, arg6, arg7, arg8);
    } else if (arg3 !== undefined && arg4 !== undefined) {
      this._native.drawImage(image.native, 0, 0, iw, ih, arg1, arg2, arg3, arg4);
    } else {
      this._native.drawImage(image.native, 0, 0, iw, ih, arg1, arg2, iw, ih);
    }
  }

  getImageData(sx: number, sy: number, sw: number, sh: number): ImageData {
    const res = this._native.getImageData(Math.floor(sx), Math.floor(sy), Math.floor(sw), Math.floor(sh));
    return new ImageData(new Uint8ClampedArray(res.data.buffer || res.data), res.width, res.height);
  }

  putImageData(imageData: { data: Buffer | Uint8Array | Uint8ClampedArray; width: number; height: number }, dx: number, dy: number): void {
    const buf = Buffer.isBuffer(imageData.data) ? imageData.data : Buffer.from(imageData.data.buffer || imageData.data);
    this._native.putImageData(buf, Math.floor(dx), Math.floor(dy), imageData.width, imageData.height);
  }

  createImageData(width: number, height: number): ImageData {
    return new ImageData(width, height);
  }

  toBuffer(format: ImageFormat | string = "png", options?: EncodeOptions | number): Buffer {
    const fmt = format.includes("jpeg") || format.includes("jpg") ? "jpeg" : format.includes("webp") ? "webp" : "png";
    const quality = typeof options === "number" ? options : options?.quality;
    return this._native.toBuffer(fmt, quality);
  }

  encodeSync(format: ImageFormat | string = "png", options?: EncodeOptions | number): Buffer {
    return this.toBuffer(format, options);
  }

  async encode(format: ImageFormat | string = "png", options?: EncodeOptions | number): Promise<Buffer> {
    return this.toBuffer(format, options);
  }

  async toFile(path: string, format: ImageFormat = "png", options?: EncodeOptions): Promise<void> {
    this._native.toFile(path, format, options?.quality);
  }

  async toDataURL(format: string = "image/png", quality?: number): Promise<string> {
    const fmt = format.includes("jpeg") || format.includes("jpg") ? "jpeg" : format.includes("webp") ? "webp" : "png";
    const buf = await this.toBuffer(fmt as any, quality !== undefined ? { quality } : undefined);
    const mime = format.startsWith("image/") ? format : `image/${format}`;
    return `data:${mime};base64,${buf.toString("base64")}`;
  }

  toDataURLSync(format: string = "image/png", quality?: number): string {
    const fmt = format.includes("jpeg") || format.includes("jpg") ? "jpeg" : format.includes("webp") ? "webp" : "png";
    const buf = this._native.toBuffer(fmt, quality);
    const mime = format.startsWith("image/") ? format : `image/${format}`;
    return `data:${mime};base64,${buf.toString("base64")}`;
  }
}
