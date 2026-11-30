import type {
  ClipboardData,
  FloatingSelection,
  LayerMeta,
  LayerPayload,
  ProjectPayload,
  RGBA,
  SelectionRect,
} from '../types';
import {
  base64ToBytes,
  bytesToBase64,
  computeMaskBounds,
  fillPolygonMask,
  getLinePixels,
  rgbaToHex,
  type Point,
} from './pixelUtils';

export class LayerBuffer {
  id: string;
  name: string;
  visible: boolean;
  locked: boolean;
  opacity: number;
  data: Uint8ClampedArray;
  private width: number;
  private height: number;
  private canvas: HTMLCanvasElement;
  private ctx: CanvasRenderingContext2D;
  private dirty = true;

  constructor(
    id: string,
    name: string,
    width: number,
    height: number,
    data?: Uint8ClampedArray,
    visible = true,
    locked = false,
    opacity = 1.0,
  ) {
    this.id = id;
    this.name = name;
    this.visible = visible;
    this.locked = locked;
    this.opacity = opacity;
    this.width = width;
    this.height = height;
    this.data = data ? new Uint8ClampedArray(data) : new Uint8ClampedArray(width * height * 4);

    this.canvas = document.createElement('canvas');
    this.canvas.width = Math.max(1, width);
    this.canvas.height = Math.max(1, height);
    const ctx = this.canvas.getContext('2d');
    if (!ctx) throw new Error('Failed to create layer 2D context');
    this.ctx = ctx;
  }

  markDirty(): void {
    this.dirty = true;
  }

  getCanvas(): HTMLCanvasElement {
    if (this.dirty) {
      if (this.canvas.width !== this.width || this.canvas.height !== this.height) {
        this.canvas.width = Math.max(1, this.width);
        this.canvas.height = Math.max(1, this.height);
      }
      const imgData = new ImageData(new Uint8ClampedArray(this.data), this.width, this.height);
      this.ctx.putImageData(imgData, 0, 0);
      this.dirty = false;
    }
    return this.canvas;
  }

  toMeta(): LayerMeta {
    return {
      id: this.id,
      name: this.name,
      visible: this.visible,
      locked: this.locked,
      opacity: this.opacity,
    };
  }

  clone(): LayerBuffer {
    return new LayerBuffer(
      this.id,
      this.name,
      this.width,
      this.height,
      this.data,
      this.visible,
      this.locked,
      this.opacity,
    );
  }
}

/** Compact delta-based history entry */
type HistoryEntry =
  | {
      type: 'pixel-delta';
      layerId: string;
      x: number;
      y: number;
      w: number;
      h: number;
      before: Uint8ClampedArray;
      after: Uint8ClampedArray;
    }
  | {
      type: 'full-snapshot';
      before: EngineSnapshot;
      after: EngineSnapshot;
    };

interface EngineSnapshot {
  width: number;
  height: number;
  activeLayerId: string;
  layers: {
    id: string;
    name: string;
    visible: boolean;
    locked: boolean;
    opacity: number;
    data: Uint8ClampedArray;
  }[];
}

const MAX_HISTORY = 100;

export class CanvasEngine {
  width = 0;
  height = 0;
  pixelScale = 10;
  layers: LayerBuffer[] = [];
  activeLayerId = '';

  selectionMask: Uint8Array = new Uint8Array(0);
  selectionRect: SelectionRect | null = null;
  floatingSelection: FloatingSelection | null = null;
  clipboard: ClipboardData | null = null;

  private history: HistoryEntry[] = [];
  private historyIndex = -1;
  private strokeBeforeData: Uint8ClampedArray | null = null;
  private strokeLayerId: string | null = null;

  get hasCanvas(): boolean {
    return this.width > 0 && this.height > 0 && this.layers.length > 0;
  }

  get canUndo(): boolean {
    return this.historyIndex >= 0;
  }

  get canRedo(): boolean {
    return this.historyIndex < this.history.length - 1;
  }

  getLayer(id: string): LayerBuffer | undefined {
    return this.layers.find((l) => l.id === id);
  }

  getActiveLayer(): LayerBuffer | undefined {
    return this.getLayer(this.activeLayerId);
  }

  getLayersMeta(): LayerMeta[] {
    return this.layers.map((l) => l.toMeta());
  }

  initNew(width: number, height: number, pixelScale: number): void {
    this.width = width;
    this.height = height;
    this.pixelScale = pixelScale;
    const layer = new LayerBuffer('layer-1', 'Layer 1', width, height);
    this.layers = [layer];
    this.activeLayerId = layer.id;
    this.resetTransientState();
    this.clearHistory();
  }

  loadFromPayload(payload: ProjectPayload): void {
    this.width = payload.width;
    this.height = payload.height;
    this.pixelScale = payload.pixelScale || 10;
    this.layers = payload.layers.map((l) => {
      const bytes = base64ToBytes(l.dataBase64);
      return new LayerBuffer(
        l.id,
        l.name,
        payload.width,
        payload.height,
        bytes,
        l.visible,
        l.locked,
        l.opacity ?? 1.0,
      );
    });
    if (this.layers.length === 0) {
      this.layers.push(new LayerBuffer('layer-1', 'Layer 1', this.width, this.height));
    }
    this.activeLayerId = this.layers[this.layers.length - 1].id;
    this.resetTransientState();
    this.clearHistory();
  }

  appendLayersFromPayload(payload: ProjectPayload): void {
    if (!this.hasCanvas || this.width !== payload.width || this.height !== payload.height) {
      this.loadFromPayload(payload);
      return;
    }
    const before = this.captureSnapshot();
    const newLayers = payload.layers.map((l) => {
      const bytes = base64ToBytes(l.dataBase64);
      return new LayerBuffer(
        l.id,
        l.name,
        payload.width,
        payload.height,
        bytes,
        l.visible,
        l.locked,
        l.opacity ?? 1.0,
      );
    });
    this.layers.push(...newLayers);
    if (newLayers.length > 0) {
      this.activeLayerId = newLayers[0].id;
    }
    this.pushFullSnapshot(before);
  }

  toPayload(): ProjectPayload {
    const layers: LayerPayload[] = this.layers.map((l) => ({
      id: l.id,
      name: l.name,
      visible: l.visible,
      locked: l.locked,
      opacity: l.opacity,
      dataBase64: bytesToBase64(l.data),
    }));
    return {
      width: this.width,
      height: this.height,
      pixelScale: this.pixelScale,
      layers,
    };
  }

  private resetTransientState(): void {
    this.selectionMask = new Uint8Array(this.width * this.height);
    this.selectionRect = null;
    this.floatingSelection = null;
    this.strokeBeforeData = null;
    this.strokeLayerId = null;
  }

  private clearHistory(): void {
    this.history = [];
    this.historyIndex = -1;
  }

  private captureSnapshot(): EngineSnapshot {
    return {
      width: this.width,
      height: this.height,
      activeLayerId: this.activeLayerId,
      layers: this.layers.map((l) => ({
        id: l.id,
        name: l.name,
        visible: l.visible,
        locked: l.locked,
        opacity: l.opacity,
        data: new Uint8ClampedArray(l.data),
      })),
    };
  }

  private restoreSnapshot(snap: EngineSnapshot): void {
    this.width = snap.width;
    this.height = snap.height;
    this.activeLayerId = snap.activeLayerId;
    this.layers = snap.layers.map(
      (l) =>
        new LayerBuffer(l.id, l.name, snap.width, snap.height, l.data, l.visible, l.locked, l.opacity),
    );
    this.selectionMask = new Uint8Array(this.width * this.height);
    this.selectionRect = null;
    this.floatingSelection = null;
  }

  private pushHistory(entry: HistoryEntry): void {
    if (this.historyIndex < this.history.length - 1) {
      this.history = this.history.slice(0, this.historyIndex + 1);
    }
    this.history.push(entry);
    if (this.history.length > MAX_HISTORY) {
      this.history.shift();
    } else {
      this.historyIndex++;
    }
  }

  private pushFullSnapshot(before: EngineSnapshot): void {
    this.pushHistory({
      type: 'full-snapshot',
      before,
      after: this.captureSnapshot(),
    });
  }

  /** Begin recording a pixel stroke on a single layer for compact delta undo */
  beginStroke(layerId = this.activeLayerId): void {
    const layer = this.getLayer(layerId);
    if (!layer) return;
    this.strokeLayerId = layerId;
    this.strokeBeforeData = new Uint8ClampedArray(layer.data);
  }

  /** Compute minimal changed bounding box and commit delta to history */
  commitStroke(): boolean {
    if (!this.strokeLayerId || !this.strokeBeforeData) return false;
    const layer = this.getLayer(this.strokeLayerId);
    const beforeFull = this.strokeBeforeData;
    this.strokeBeforeData = null;
    this.strokeLayerId = null;

    if (!layer || layer.data.length !== beforeFull.length) return false;

    let minX = this.width;
    let maxX = -1;
    let minY = this.height;
    let maxY = -1;

    const afterFull = layer.data;
    for (let y = 0; y < this.height; y++) {
      const rowOffset = y * this.width * 4;
      for (let x = 0; x < this.width; x++) {
        const idx = rowOffset + x * 4;
        if (
          beforeFull[idx] !== afterFull[idx] ||
          beforeFull[idx + 1] !== afterFull[idx + 1] ||
          beforeFull[idx + 2] !== afterFull[idx + 2] ||
          beforeFull[idx + 3] !== afterFull[idx + 3]
        ) {
          if (x < minX) minX = x;
          if (x > maxX) maxX = x;
          if (y < minY) minY = y;
          if (y > maxY) maxY = y;
        }
      }
    }

    if (maxX < minX || maxY < minY) return false;

    const rw = maxX - minX + 1;
    const rh = maxY - minY + 1;
    const beforePatch = new Uint8ClampedArray(rw * rh * 4);
    const afterPatch = new Uint8ClampedArray(rw * rh * 4);

    for (let py = 0; py < rh; py++) {
      const srcStart = ((minY + py) * this.width + minX) * 4;
      const srcEnd = srcStart + rw * 4;
      const dstStart = py * rw * 4;
      beforePatch.set(beforeFull.subarray(srcStart, srcEnd), dstStart);
      afterPatch.set(afterFull.subarray(srcStart, srcEnd), dstStart);
    }

    this.pushHistory({
      type: 'pixel-delta',
      layerId: layer.id,
      x: minX,
      y: minY,
      w: rw,
      h: rh,
      before: beforePatch,
      after: afterPatch,
    });
    return true;
  }

  private applyPatch(
    layerId: string,
    x: number,
    y: number,
    w: number,
    h: number,
    patch: Uint8ClampedArray,
  ): void {
    const layer = this.getLayer(layerId);
    if (!layer) return;
    for (let py = 0; py < h; py++) {
      const dstStart = ((y + py) * this.width + x) * 4;
      const srcStart = py * w * 4;
      layer.data.set(patch.subarray(srcStart, srcStart + w * 4), dstStart);
    }
    layer.markDirty();
  }

  undo(): boolean {
    if (!this.canUndo) return false;
    const entry = this.history[this.historyIndex];
    this.historyIndex--;
    if (entry.type === 'pixel-delta') {
      this.applyPatch(entry.layerId, entry.x, entry.y, entry.w, entry.h, entry.before);
    } else {
      this.restoreSnapshot(entry.before);
    }
    return true;
  }

  redo(): boolean {
    if (!this.canRedo) return false;
    this.historyIndex++;
    const entry = this.history[this.historyIndex];
    if (entry.type === 'pixel-delta') {
      this.applyPatch(entry.layerId, entry.x, entry.y, entry.w, entry.h, entry.after);
    } else {
      this.restoreSnapshot(entry.after);
    }
    return true;
  }

  // --- Drawing Primitives ---

  private canEditActiveLayer(): LayerBuffer | null {
    const layer = this.getActiveLayer();
    if (!layer || layer.locked || !layer.visible) return null;
    return layer;
  }

  paintPoint(gx: number, gy: number, rgba: RGBA, brushSize = 1): boolean {
    const layer = this.canEditActiveLayer();
    if (!layer) return false;

    const half = Math.floor((brushSize - 1) / 2);
    let changed = false;

    for (let dy = 0; dy < brushSize; dy++) {
      for (let dx = 0; dx < brushSize; dx++) {
        const px = gx - half + dx;
        const py = gy - half + dy;
        if (px < 0 || px >= this.width || py < 0 || py >= this.height) continue;
        const idx = (py * this.width + px) * 4;
        if (
          layer.data[idx] !== rgba[0] ||
          layer.data[idx + 1] !== rgba[1] ||
          layer.data[idx + 2] !== rgba[2] ||
          layer.data[idx + 3] !== rgba[3]
        ) {
          layer.data[idx] = rgba[0];
          layer.data[idx + 1] = rgba[1];
          layer.data[idx + 2] = rgba[2];
          layer.data[idx + 3] = rgba[3];
          changed = true;
        }
      }
    }
    if (changed) layer.markDirty();
    return changed;
  }

  paintLine(x0: number, y0: number, x1: number, y1: number, rgba: RGBA, brushSize = 1): boolean {
    let changed = false;
    for (const pt of getLinePixels(x0, y0, x1, y1)) {
      if (this.paintPoint(pt.x, pt.y, rgba, brushSize)) {
        changed = true;
      }
    }
    return changed;
  }

  drawShapePixels(pixels: Point[], rgba: RGBA): boolean {
    const layer = this.canEditActiveLayer();
    if (!layer || pixels.length === 0) return false;

    this.beginStroke(layer.id);
    for (const p of pixels) {
      if (p.x < 0 || p.x >= this.width || p.y < 0 || p.y >= this.height) continue;
      const idx = (p.y * this.width + p.x) * 4;
      layer.data[idx] = rgba[0];
      layer.data[idx + 1] = rgba[1];
      layer.data[idx + 2] = rgba[2];
      layer.data[idx + 3] = rgba[3];
    }
    layer.markDirty();
    return this.commitStroke();
  }

  floodFill(startX: number, startY: number, rgba: RGBA): boolean {
    const layer = this.canEditActiveLayer();
    if (!layer) return false;
    if (startX < 0 || startX >= this.width || startY < 0 || startY >= this.height) return false;

    const startIdx = (startY * this.width + startX) * 4;
    const tr = layer.data[startIdx];
    const tg = layer.data[startIdx + 1];
    const tb = layer.data[startIdx + 2];
    const ta = layer.data[startIdx + 3];

    if (tr === rgba[0] && tg === rgba[1] && tb === rgba[2] && ta === rgba[3]) return false;

    this.beginStroke(layer.id);

    const w = this.width;
    const h = this.height;
    const visited = new Uint8Array(w * h);
    const stack = new Int32Array(w * h);
    let sp = 0;

    const startFlat = startY * w + startX;
    visited[startFlat] = 1;
    stack[sp++] = startFlat;

    while (sp > 0) {
      const flat = stack[--sp];
      const cx = flat % w;
      const cy = (flat - cx) / w;
      const idx = flat * 4;

      layer.data[idx] = rgba[0];
      layer.data[idx + 1] = rgba[1];
      layer.data[idx + 2] = rgba[2];
      layer.data[idx + 3] = rgba[3];

      const tryPush = (nx: number, ny: number) => {
        if (nx < 0 || nx >= w || ny < 0 || ny >= h) return;
        const nFlat = ny * w + nx;
        if (visited[nFlat]) return;
        const nIdx = nFlat * 4;
        if (
          layer.data[nIdx] === tr &&
          layer.data[nIdx + 1] === tg &&
          layer.data[nIdx + 2] === tb &&
          layer.data[nIdx + 3] === ta
        ) {
          visited[nFlat] = 1;
          stack[sp++] = nFlat;
        }
      };

      tryPush(cx + 1, cy);
      tryPush(cx - 1, cy);
      tryPush(cx, cy + 1);
      tryPush(cx, cy - 1);
    }

    layer.markDirty();
    return this.commitStroke();
  }

  /** Eyedropper: samples topmost opaque/visible pixel at (gx, gy) */
  pickColor(gx: number, gy: number): string | null {
    if (gx < 0 || gx >= this.width || gy < 0 || gy >= this.height) return null;
    const idx = (gy * this.width + gx) * 4;
    for (let i = this.layers.length - 1; i >= 0; i--) {
      const l = this.layers[i];
      if (!l.visible || l.opacity <= 0) continue;
      if (l.data[idx + 3] > 0) {
        return rgbaToHex(l.data[idx], l.data[idx + 1], l.data[idx + 2]);
      }
    }
    return null;
  }

  // --- Layer Operations ---

  addLayer(name?: string): LayerMeta {
    const before = this.captureSnapshot();
    const id = `layer-${Date.now()}-${Math.floor(Math.random() * 1000)}`;
    const layer = new LayerBuffer(
      id,
      name ?? `Layer ${this.layers.length + 1}`,
      this.width,
      this.height,
    );
    this.layers.push(layer);
    this.activeLayerId = id;
    this.pushFullSnapshot(before);
    return layer.toMeta();
  }

  removeLayer(id: string): boolean {
    if (this.layers.length <= 1) return false;
    const idx = this.layers.findIndex((l) => l.id === id);
    if (idx === -1) return false;
    const before = this.captureSnapshot();
    this.layers.splice(idx, 1);
    if (this.activeLayerId === id) {
      this.activeLayerId = this.layers[Math.max(0, idx - 1)].id;
    }
    this.pushFullSnapshot(before);
    return true;
  }

  duplicateLayer(id: string): boolean {
    const idx = this.layers.findIndex((l) => l.id === id);
    if (idx === -1) return false;
    const before = this.captureSnapshot();
    const src = this.layers[idx];
    const copy = src.clone();
    copy.id = `layer-${Date.now()}-${Math.floor(Math.random() * 1000)}`;
    copy.name = `${src.name} Copy`;
    this.layers.splice(idx + 1, 0, copy);
    this.activeLayerId = copy.id;
    this.pushFullSnapshot(before);
    return true;
  }

  toggleLayerVisibility(id: string): void {
    const l = this.getLayer(id);
    if (!l) return;
    const before = this.captureSnapshot();
    l.visible = !l.visible;
    this.pushFullSnapshot(before);
  }

  toggleLayerLock(id: string): void {
    const l = this.getLayer(id);
    if (!l) return;
    const before = this.captureSnapshot();
    l.locked = !l.locked;
    this.pushFullSnapshot(before);
  }

  renameLayer(id: string, newName: string): void {
    const l = this.getLayer(id);
    const trimmed = newName.trim();
    if (!l || !trimmed || l.name === trimmed) return;
    const before = this.captureSnapshot();
    l.name = trimmed;
    this.pushFullSnapshot(before);
  }

  setLayerOpacity(id: string, opacity: number): void {
    const l = this.getLayer(id);
    if (!l) return;
    l.opacity = Math.max(0, Math.min(1, opacity));
  }

  moveLayer(id: string, delta: 1 | -1): boolean {
    const idx = this.layers.findIndex((l) => l.id === id);
    const target = idx + delta;
    if (idx === -1 || target < 0 || target >= this.layers.length) return false;
    const before = this.captureSnapshot();
    const [moved] = this.layers.splice(idx, 1);
    this.layers.splice(target, 0, moved);
    this.pushFullSnapshot(before);
    return true;
  }

  clearActiveLayer(): boolean {
    const layer = this.getActiveLayer();
    if (!layer || layer.locked) return false;
    this.beginStroke(layer.id);
    layer.data.fill(0);
    layer.markDirty();
    return this.commitStroke();
  }

  resizeCanvas(newWidth: number, newHeight: number): void {
    if (newWidth <= 0 || newHeight <= 0) return;
    if (newWidth === this.width && newHeight === this.height) return;

    const before = this.captureSnapshot();
    const oldW = this.width;
    const oldH = this.height;
    const copyW = Math.min(oldW, newWidth);
    const copyH = Math.min(oldH, newHeight);

    this.layers = this.layers.map((l) => {
      const nextData = new Uint8ClampedArray(newWidth * newHeight * 4);
      for (let y = 0; y < copyH; y++) {
        const srcStart = y * oldW * 4;
        const dstStart = y * newWidth * 4;
        nextData.set(l.data.subarray(srcStart, srcStart + copyW * 4), dstStart);
      }
      return new LayerBuffer(l.id, l.name, newWidth, newHeight, nextData, l.visible, l.locked, l.opacity);
    });

    this.width = newWidth;
    this.height = newHeight;
    this.resetTransientState();
    this.pushFullSnapshot(before);
  }

  // --- Selection & Floating Layer ---

  clearSelection(): void {
    if (this.selectionMask.length !== this.width * this.height) {
      this.selectionMask = new Uint8Array(this.width * this.height);
    } else {
      this.selectionMask.fill(0);
    }
    this.selectionRect = null;
  }

  hasSelection(): boolean {
    return this.selectionRect !== null;
  }

  setMarqueeSelection(x0: number, y0: number, x1: number, y1: number): void {
    const minX = Math.max(0, Math.min(x0, x1));
    const maxX = Math.min(this.width - 1, Math.max(x0, x1));
    const minY = Math.max(0, Math.min(y0, y1));
    const maxY = Math.min(this.height - 1, Math.max(y0, y1));

    this.selectionMask = new Uint8Array(this.width * this.height);
    if (minX > maxX || minY > maxY) {
      this.selectionRect = null;
      return;
    }

    for (let y = minY; y <= maxY; y++) {
      const rowOffset = y * this.width;
      for (let x = minX; x <= maxX; x++) {
        this.selectionMask[rowOffset + x] = 1;
      }
    }
    this.selectionRect = {
      x: minX,
      y: minY,
      width: maxX - minX + 1,
      height: maxY - minY + 1,
    };
  }

  setLassoSelection(points: Point[]): void {
    this.selectionMask = fillPolygonMask(points, this.width, this.height);
    this.selectionRect = computeMaskBounds(this.selectionMask, this.width, this.height);
  }

  isPixelSelected(gx: number, gy: number): boolean {
    if (gx < 0 || gx >= this.width || gy < 0 || gy >= this.height) return false;
    return this.selectionMask[gy * this.width + gx] === 1;
  }

  copySelection(): boolean {
    const layer = this.getActiveLayer();
    if (!layer) return false;

    if (this.floatingSelection) {
      this.clipboard = {
        width: this.floatingSelection.width,
        height: this.floatingSelection.height,
        data: new Uint8ClampedArray(this.floatingSelection.data),
      };
      return true;
    }

    const bounds = this.selectionRect;
    if (!bounds) return false;

    const data = new Uint8ClampedArray(bounds.width * bounds.height * 4);
    for (let y = 0; y < bounds.height; y++) {
      for (let x = 0; x < bounds.width; x++) {
        const flat = (bounds.y + y) * this.width + (bounds.x + x);
        if (this.selectionMask[flat]) {
          const srcIdx = flat * 4;
          const dstIdx = (y * bounds.width + x) * 4;
          data[dstIdx] = layer.data[srcIdx];
          data[dstIdx + 1] = layer.data[srcIdx + 1];
          data[dstIdx + 2] = layer.data[srcIdx + 2];
          data[dstIdx + 3] = layer.data[srcIdx + 3];
        }
      }
    }

    this.clipboard = { width: bounds.width, height: bounds.height, data };
    return true;
  }

  pasteSelection(targetX?: number, targetY?: number): boolean {
    const layer = this.canEditActiveLayer();
    if (!layer || !this.clipboard) return false;

    // Stamp any existing floating selection before pasting new one
    if (this.floatingSelection) {
      this.stampFloatingSelection();
    }

    const x = targetX ?? Math.max(0, Math.floor((this.width - this.clipboard.width) / 2));
    const y = targetY ?? Math.max(0, Math.floor((this.height - this.clipboard.height) / 2));

    this.floatingSelection = {
      data: new Uint8ClampedArray(this.clipboard.data),
      width: this.clipboard.width,
      height: this.clipboard.height,
      x,
      y,
      rotation: 0,
      originLayerId: layer.id,
    };
    this.clearSelection();
    return true;
  }

  deleteSelectedPixels(): boolean {
    if (this.floatingSelection) {
      // Deleting a floating selection discards it (if lifted, commit the cut to history)
      const fs = this.floatingSelection;
      this.floatingSelection = null;
      if (fs.liftedOriginalLayerData) {
        const layer = this.getLayer(fs.originLayerId);
        if (layer) {
          this.strokeLayerId = layer.id;
          this.strokeBeforeData = fs.liftedOriginalLayerData;
          return this.commitStroke();
        }
      }
      return true;
    }

    const layer = this.canEditActiveLayer();
    if (!layer || !this.selectionRect) return false;

    this.beginStroke(layer.id);
    for (let i = 0; i < this.selectionMask.length; i++) {
      if (this.selectionMask[i]) {
        const idx = i * 4;
        layer.data[idx] = 0;
        layer.data[idx + 1] = 0;
        layer.data[idx + 2] = 0;
        layer.data[idx + 3] = 0;
      }
    }
    layer.markDirty();
    return this.commitStroke();
  }

  liftSelection(): boolean {
    const layer = this.canEditActiveLayer();
    const bounds = this.selectionRect;
    if (!layer || !bounds) return false;

    const originalCopy = new Uint8ClampedArray(layer.data);
    const data = new Uint8ClampedArray(bounds.width * bounds.height * 4);

    for (let y = 0; y < bounds.height; y++) {
      for (let x = 0; x < bounds.width; x++) {
        const flat = (bounds.y + y) * this.width + (bounds.x + x);
        if (this.selectionMask[flat]) {
          const srcIdx = flat * 4;
          const dstIdx = (y * bounds.width + x) * 4;
          data[dstIdx] = layer.data[srcIdx];
          data[dstIdx + 1] = layer.data[srcIdx + 1];
          data[dstIdx + 2] = layer.data[srcIdx + 2];
          data[dstIdx + 3] = layer.data[srcIdx + 3];

          layer.data[srcIdx] = 0;
          layer.data[srcIdx + 1] = 0;
          layer.data[srcIdx + 2] = 0;
          layer.data[srcIdx + 3] = 0;
        }
      }
    }

    layer.markDirty();
    this.floatingSelection = {
      data,
      width: bounds.width,
      height: bounds.height,
      x: bounds.x,
      y: bounds.y,
      rotation: 0,
      originLayerId: layer.id,
      liftedOriginalLayerData: originalCopy,
    };
    this.clearSelection();
    return true;
  }

  stampFloatingSelection(): boolean {
    const fs = this.floatingSelection;
    if (!fs) return false;
    const layer = this.getLayer(fs.originLayerId) ?? this.getActiveLayer();
    if (!layer || layer.locked) return false;

    // For undo: if lifted, compare against pre-lift state; if pasted, compare against current state
    this.strokeLayerId = layer.id;
    this.strokeBeforeData = fs.liftedOriginalLayerData ?? new Uint8ClampedArray(layer.data);

    const angleRad = (fs.rotation * Math.PI) / 180;
    const cos = Math.cos(angleRad);
    const sin = Math.sin(angleRad);
    const centerX = fs.x + fs.width / 2;
    const centerY = fs.y + fs.height / 2;

    const radius = Math.ceil(Math.hypot(fs.width, fs.height) / 2) + 1;
    const startX = Math.max(0, Math.floor(centerX - radius));
    const endX = Math.min(this.width, Math.ceil(centerX + radius));
    const startY = Math.max(0, Math.floor(centerY - radius));
    const endY = Math.min(this.height, Math.ceil(centerY + radius));

    for (let y = startY; y < endY; y++) {
      for (let x = startX; x < endX; x++) {
        const relX = x + 0.5 - centerX;
        const relY = y + 0.5 - centerY;
        const srcRelX = relX * cos + relY * sin;
        const srcRelY = -relX * sin + relY * cos;

        const srcX = Math.floor(srcRelX + fs.width / 2);
        const srcY = Math.floor(srcRelY + fs.height / 2);

        if (srcX >= 0 && srcX < fs.width && srcY >= 0 && srcY < fs.height) {
          const srcIdx = (srcY * fs.width + srcX) * 4;
          const sa = fs.data[srcIdx + 3];
          if (sa > 0) {
            const dstIdx = (y * this.width + x) * 4;
            layer.data[dstIdx] = fs.data[srcIdx];
            layer.data[dstIdx + 1] = fs.data[srcIdx + 1];
            layer.data[dstIdx + 2] = fs.data[srcIdx + 2];
            layer.data[dstIdx + 3] = sa;
          }
        }
      }
    }

    layer.markDirty();
    this.floatingSelection = null;
    this.commitStroke();
    return true;
  }

  /** Properly restores lifted pixels when user cancels a floating transform */
  cancelFloatingSelection(): boolean {
    const fs = this.floatingSelection;
    if (!fs) return false;
    if (fs.liftedOriginalLayerData) {
      const layer = this.getLayer(fs.originLayerId);
      if (layer) {
        layer.data.set(fs.liftedOriginalLayerData);
        layer.markDirty();
      }
    }
    this.floatingSelection = null;
    return true;
  }

  flipSelection(dir: 'horizontal' | 'vertical'): boolean {
    if (!this.floatingSelection && this.selectionRect) {
      this.liftSelection();
    }
    const fs = this.floatingSelection;
    if (!fs) return false;

    const { width: w, height: h, data } = fs;
    const out = new Uint8ClampedArray(data.length);

    for (let y = 0; y < h; y++) {
      for (let x = 0; x < w; x++) {
        const nx = dir === 'horizontal' ? w - 1 - x : x;
        const ny = dir === 'vertical' ? h - 1 - y : y;
        const srcIdx = (y * w + x) * 4;
        const dstIdx = (ny * w + nx) * 4;
        out[dstIdx] = data[srcIdx];
        out[dstIdx + 1] = data[srcIdx + 1];
        out[dstIdx + 2] = data[srcIdx + 2];
        out[dstIdx + 3] = data[srcIdx + 3];
      }
    }

    fs.data = out;
    return true;
  }

  rotateSelection90(): boolean {
    if (!this.floatingSelection && this.selectionRect) {
      this.liftSelection();
    }
    const fs = this.floatingSelection;
    if (!fs) return false;

    const oldW = fs.width;
    const oldH = fs.height;
    const newW = oldH;
    const newH = oldW;
    const out = new Uint8ClampedArray(newW * newH * 4);

    // 90 degrees clockwise: (x, y) -> (oldH - 1 - y, x)
    for (let y = 0; y < oldH; y++) {
      for (let x = 0; x < oldW; x++) {
        const nx = oldH - 1 - y;
        const ny = x;
        const srcIdx = (y * oldW + x) * 4;
        const dstIdx = (ny * newW + nx) * 4;
        out[dstIdx] = fs.data[srcIdx];
        out[dstIdx + 1] = fs.data[srcIdx + 1];
        out[dstIdx + 2] = fs.data[srcIdx + 2];
        out[dstIdx + 3] = fs.data[srcIdx + 3];
      }
    }

    const cx = fs.x + oldW / 2;
    const cy = fs.y + oldH / 2;
    fs.width = newW;
    fs.height = newH;
    fs.x = Math.round(cx - newW / 2);
    fs.y = Math.round(cy - newH / 2);
    fs.data = out;
    return true;
  }
}
