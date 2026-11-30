export type RGBA = [number, number, number, number];

export interface LayerMeta {
  id: string;
  name: string;
  visible: boolean;
  locked: boolean;
  opacity: number; // 0.0 to 1.0
}

export interface LayerPayload extends LayerMeta {
  dataBase64: string;
}

export interface ProjectPayload {
  width: number;
  height: number;
  pixelScale: number;
  layers: LayerPayload[];
}

export interface RawSpriteView {
  name: string;
  imageBase64: string;
  mirrorName?: string | null;
}

export interface PixelProcessOptions {
  targetWidth: number;
  targetHeight: number;
  pixelScale: number;
  removeBg: boolean;
  bgTolerance: number;
  edgeClean: number;
  colorCount: number;
  downsampleMode: 'crisp' | 'nearest' | 'area';
  autoOutline: boolean;
  fillRatio: number;
}

export interface AiProgressEvent {
  progress: number;
  status: string;
}

export interface SelectionRect {
  x: number;
  y: number;
  width: number;
  height: number;
}

export interface FloatingSelection {
  data: Uint8ClampedArray;
  width: number;
  height: number;
  x: number;
  y: number;
  rotation: number; // degrees
  originLayerId: string;
  liftedOriginalLayerData?: Uint8ClampedArray;
}

export interface ClipboardData {
  width: number;
  height: number;
  data: Uint8ClampedArray;
}

export type Tool =
  | 'brush'
  | 'eraser'
  | 'eyedropper'
  | 'bucket'
  | 'line'
  | 'rectangle'
  | 'ellipse'
  | 'selection-marquee'
  | 'selection-lasso'
  | 'hand';

export type StylePreset = 'rpg-16bit' | 'platformer' | 'chibi' | 'item-icon' | 'raw';
