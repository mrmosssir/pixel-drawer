export interface PixelColor {
  r: number;
  g: number;
  b: number;
  a: number;
}

export interface Layer {
  id: string;
  name: string;
  visible: boolean;
  locked: boolean;
  pixels: PixelColor[];
}

export interface CanvasData {
  width: number;
  height: number;
  pixelScale: number;
  layers: Layer[];
}

export interface SelectionRect {
  x: number;
  y: number;
  width: number;
  height: number;
  rotation: number; // In degrees
}

export interface FloatingSelection {
  pixels: PixelColor[];
  width: number;
  height: number;
  x: number;
  y: number;
  rotation: number;
}

export interface ClipboardData {
  width: number;
  height: number;
  pixels: PixelColor[];
}

export type Tool = 'brush' | 'eraser' | 'hand' | 'bucket' | 'selection-marquee' | 'selection-lasso' | 'line' | 'rectangle' | 'ellipse' | 'selection';
