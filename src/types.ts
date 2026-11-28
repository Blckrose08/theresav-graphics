export type SecurityProfile = "standard" | "strict" | "hardened";

export interface GraphicsOptions {
  security?: SecurityProfile;
  memoryLimit?: number;
  maxPixels?: number;
  concurrency?: number;
}

export type ResizeFilter = "bilinear" | "nearest" | "lanczos3";

export type ImageFormat =
  | "png"
  | "jpeg"
  | "jpg"
  | "webp"
  | "bmp"
  | "gif"
  | "tiff"
  | "avif"
  | "svg";

export interface EncodeOptions {
  quality?: number;
  speed?: number;
  lossless?: boolean;
}

export interface TextMetrics {
  width: number;
  ascent: number;
  descent: number;
  height: number;
}
