import type { CanvasEngine } from './CanvasEngine';
import type { Point } from './pixelUtils';

export interface RenderOptions {
  zoom: number;
  pan: { x: number; y: number };
  showGrid: boolean;
  shapePreview?: { pixels: Point[]; color: string } | null;
  lassoPreview?: Point[] | null;
  hoverCell?: { gx: number; gy: number; brushSize: number } | null;
}

const CELL_SIZE = 20;

export class CanvasRenderer {
  private canvas: HTMLCanvasElement;
  private ctx: CanvasRenderingContext2D;
  private checkerboardPattern: CanvasPattern | null = null;
  private floatingCanvas: HTMLCanvasElement;
  private floatingCtx: CanvasRenderingContext2D;
  private dashOffset = 0;
  private rafId: number | null = null;

  constructor(canvas: HTMLCanvasElement) {
    this.canvas = canvas;
    const ctx = canvas.getContext('2d');
    if (!ctx) throw new Error('Failed to get 2D context');
    this.ctx = ctx;

    this.floatingCanvas = document.createElement('canvas');
    const fCtx = this.floatingCanvas.getContext('2d');
    if (!fCtx) throw new Error('Failed to get floating 2D context');
    this.floatingCtx = fCtx;

    this.initCheckerboard();
  }

  private initCheckerboard(): void {
    const tile = document.createElement('canvas');
    tile.width = CELL_SIZE;
    tile.height = CELL_SIZE;
    const tCtx = tile.getContext('2d');
    if (!tCtx) return;
    const half = CELL_SIZE / 2;
    tCtx.fillStyle = '#ffffff';
    tCtx.fillRect(0, 0, CELL_SIZE, CELL_SIZE);
    tCtx.fillStyle = '#e4e4e7';
    tCtx.fillRect(half, 0, half, half);
    tCtx.fillRect(0, half, half, half);
    this.checkerboardPattern = this.ctx.createPattern(tile, 'repeat');
  }

  resize(cssWidth: number, cssHeight: number): void {
    const dpr = window.devicePixelRatio || 1;
    this.canvas.width = Math.max(1, Math.floor(cssWidth * dpr));
    this.canvas.height = Math.max(1, Math.floor(cssHeight * dpr));
  }

  screenToGrid(
    screenX: number,
    screenY: number,
    engine: CanvasEngine,
    zoom: number,
    pan: { x: number; y: number },
  ): { gx: number; gy: number } {
    const rect = this.canvas.getBoundingClientRect();
    const worldX = (screenX - (rect.width / 2 + pan.x)) / zoom;
    const worldY = (screenY - (rect.height / 2 + pan.y)) / zoom;
    const worldW = engine.width * CELL_SIZE;
    const worldH = engine.height * CELL_SIZE;
    const gx = Math.floor((worldX + worldW / 2) / CELL_SIZE);
    const gy = Math.floor((worldY + worldH / 2) / CELL_SIZE);
    return { gx, gy };
  }

  isHitRotationHandle(
    screenX: number,
    screenY: number,
    engine: CanvasEngine,
    zoom: number,
    pan: { x: number; y: number },
  ): boolean {
    const fs = engine.floatingSelection;
    if (!fs) return false;
    const rect = this.canvas.getBoundingClientRect();
    const boardOffsetX = -(engine.width * CELL_SIZE) / 2;
    const boardOffsetY = -(engine.height * CELL_SIZE) / 2;

    const angleRad = (fs.rotation * Math.PI) / 180;
    const handleLocalY = (-fs.height / 2 - 1.5) * CELL_SIZE;
    const hx = Math.sin(angleRad) * -handleLocalY;
    const hy = Math.cos(angleRad) * handleLocalY;

    const handleWorldX = (fs.x + fs.width / 2) * CELL_SIZE + boardOffsetX + hx;
    const handleWorldY = (fs.y + fs.height / 2) * CELL_SIZE + boardOffsetY + hy;

    const handleScreenX = rect.width / 2 + pan.x + handleWorldX * zoom;
    const handleScreenY = rect.height / 2 + pan.y + handleWorldY * zoom;

    return Math.hypot(screenX - handleScreenX, screenY - handleScreenY) < 14;
  }

  getRotationAngle(
    screenX: number,
    screenY: number,
    engine: CanvasEngine,
    zoom: number,
    pan: { x: number; y: number },
  ): number {
    const fs = engine.floatingSelection;
    if (!fs) return 0;
    const rect = this.canvas.getBoundingClientRect();
    const centerScreenX =
      rect.width / 2 + pan.x + (-engine.width / 2 + fs.x + fs.width / 2) * CELL_SIZE * zoom;
    const centerScreenY =
      rect.height / 2 + pan.y + (-engine.height / 2 + fs.y + fs.height / 2) * CELL_SIZE * zoom;
    return (Math.atan2(screenX - centerScreenX, -(screenY - centerScreenY)) * 180) / Math.PI;
  }

  render(engine: CanvasEngine, opts: RenderOptions): void {
    const ctx = this.ctx;
    const dpr = window.devicePixelRatio || 1;
    const canvasW = this.canvas.width / dpr;
    const canvasH = this.canvas.height / dpr;

    ctx.save();
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);

    // Viewport background
    ctx.fillStyle = '#121214';
    ctx.fillRect(0, 0, canvasW, canvasH);

    if (!engine.hasCanvas) {
      ctx.restore();
      return;
    }

    ctx.translate(canvasW / 2 + opts.pan.x, canvasH / 2 + opts.pan.y);
    ctx.scale(opts.zoom, opts.zoom);

    const worldW = engine.width * CELL_SIZE;
    const worldH = engine.height * CELL_SIZE;
    const boardX = -worldW / 2;
    const boardY = -worldH / 2;

    // Subtle canvas shadow
    ctx.save();
    ctx.shadowColor = 'rgba(0, 0, 0, 0.55)';
    ctx.shadowBlur = 24 / opts.zoom;
    ctx.fillStyle = '#ffffff';
    ctx.fillRect(boardX, boardY, worldW, worldH);
    ctx.restore();

    // Checkerboard via single CanvasPattern fill (replaces 16k+ fillRect calls!)
    ctx.save();
    ctx.translate(boardX, boardY);
    if (this.checkerboardPattern) {
      ctx.fillStyle = this.checkerboardPattern;
      ctx.fillRect(0, 0, worldW, worldH);
    }
    ctx.restore();

    // Crisp pixel rendering for all layers
    ctx.imageSmoothingEnabled = false;
    for (const layer of engine.layers) {
      if (!layer.visible || layer.opacity <= 0) continue;
      ctx.save();
      ctx.globalAlpha = layer.opacity;
      ctx.drawImage(layer.getCanvas(), boardX, boardY, worldW, worldH);
      ctx.restore();
    }

    // Floating Selection Layer
    if (engine.floatingSelection) {
      const fs = engine.floatingSelection;
      if (this.floatingCanvas.width !== fs.width || this.floatingCanvas.height !== fs.height) {
        this.floatingCanvas.width = Math.max(1, fs.width);
        this.floatingCanvas.height = Math.max(1, fs.height);
      }
      this.floatingCtx.putImageData(
        new ImageData(new Uint8ClampedArray(fs.data), fs.width, fs.height),
        0,
        0,
      );

      ctx.save();
      ctx.translate(
        boardX + (fs.x + fs.width / 2) * CELL_SIZE,
        boardY + (fs.y + fs.height / 2) * CELL_SIZE,
      );
      ctx.rotate((fs.rotation * Math.PI) / 180);
      ctx.imageSmoothingEnabled = false;
      ctx.drawImage(
        this.floatingCanvas,
        (-fs.width / 2) * CELL_SIZE,
        (-fs.height / 2) * CELL_SIZE,
        fs.width * CELL_SIZE,
        fs.height * CELL_SIZE,
      );

      // Border & rotation handle
      const invZoom = 1 / opts.zoom;
      ctx.strokeStyle = '#3b82f6';
      ctx.lineWidth = 2 * invZoom;
      ctx.strokeRect(
        (-fs.width / 2) * CELL_SIZE,
        (-fs.height / 2) * CELL_SIZE,
        fs.width * CELL_SIZE,
        fs.height * CELL_SIZE,
      );

      // Connector stem
      ctx.beginPath();
      ctx.moveTo(0, (-fs.height / 2) * CELL_SIZE);
      ctx.lineTo(0, (-fs.height / 2 - 1.5) * CELL_SIZE);
      ctx.stroke();

      // Handle knob
      ctx.fillStyle = '#3b82f6';
      ctx.beginPath();
      ctx.arc(0, (-fs.height / 2 - 1.5) * CELL_SIZE, 6 * invZoom, 0, Math.PI * 2);
      ctx.fill();
      ctx.strokeStyle = '#ffffff';
      ctx.lineWidth = 1.5 * invZoom;
      ctx.stroke();
      ctx.restore();
    }

    // Pixel Grid (only when enabled and zoom is readable)
    if (opts.showGrid && opts.zoom * CELL_SIZE >= 6) {
      ctx.save();
      ctx.strokeStyle = 'rgba(0, 0, 0, 0.12)';
      ctx.lineWidth = 1 / opts.zoom;
      ctx.beginPath();
      for (let x = 0; x <= engine.width; x++) {
        const px = boardX + x * CELL_SIZE;
        ctx.moveTo(px, boardY);
        ctx.lineTo(px, boardY + worldH);
      }
      for (let y = 0; y <= engine.height; y++) {
        const py = boardY + y * CELL_SIZE;
        ctx.moveTo(boardX, py);
        ctx.lineTo(boardX + worldW, py);
      }
      ctx.stroke();
      ctx.restore();
    }

    // Selection Mask Tint & Marching Ants
    if (engine.selectionRect) {
      ctx.save();
      ctx.fillStyle = 'rgba(59, 130, 246, 0.22)';
      const r = engine.selectionRect;
      for (let y = r.y; y < r.y + r.height; y++) {
        const row = y * engine.width;
        for (let x = r.x; x < r.x + r.width; x++) {
          if (engine.selectionMask[row + x]) {
            ctx.fillRect(boardX + x * CELL_SIZE, boardY + y * CELL_SIZE, CELL_SIZE, CELL_SIZE);
          }
        }
      }

      const invZoom = 1 / opts.zoom;
      ctx.strokeStyle = '#000000';
      ctx.lineWidth = 1.5 * invZoom;
      ctx.strokeRect(
        boardX + r.x * CELL_SIZE,
        boardY + r.y * CELL_SIZE,
        r.width * CELL_SIZE,
        r.height * CELL_SIZE,
      );

      ctx.strokeStyle = '#ffffff';
      ctx.setLineDash([5 * invZoom, 5 * invZoom]);
      ctx.lineDashOffset = -this.dashOffset * invZoom;
      ctx.strokeRect(
        boardX + r.x * CELL_SIZE,
        boardY + r.y * CELL_SIZE,
        r.width * CELL_SIZE,
        r.height * CELL_SIZE,
      );
      ctx.restore();
    }

    // Active Lasso Polygon Preview
    if (opts.lassoPreview && opts.lassoPreview.length > 1) {
      ctx.save();
      ctx.strokeStyle = '#3b82f6';
      ctx.fillStyle = 'rgba(59, 130, 246, 0.15)';
      ctx.lineWidth = 2 / opts.zoom;
      ctx.beginPath();
      opts.lassoPreview.forEach((p, idx) => {
        const px = boardX + (p.x + 0.5) * CELL_SIZE;
        const py = boardY + (p.y + 0.5) * CELL_SIZE;
        if (idx === 0) ctx.moveTo(px, py);
        else ctx.lineTo(px, py);
      });
      ctx.closePath();
      ctx.fill();
      ctx.stroke();
      ctx.restore();
    }

    // Shape Preview
    if (opts.shapePreview) {
      ctx.save();
      ctx.fillStyle = opts.shapePreview.color + '99';
      for (const p of opts.shapePreview.pixels) {
        if (p.x >= 0 && p.x < engine.width && p.y >= 0 && p.y < engine.height) {
          ctx.fillRect(boardX + p.x * CELL_SIZE, boardY + p.y * CELL_SIZE, CELL_SIZE, CELL_SIZE);
        }
      }
      ctx.restore();
    }

    // Brush Hover Cursor
    if (opts.hoverCell) {
      const { gx, gy, brushSize } = opts.hoverCell;
      if (gx >= 0 && gx < engine.width && gy >= 0 && gy < engine.height) {
        const half = Math.floor((brushSize - 1) / 2);
        const rx = boardX + (gx - half) * CELL_SIZE;
        const ry = boardY + (gy - half) * CELL_SIZE;
        ctx.save();
        ctx.strokeStyle = 'rgba(255, 255, 255, 0.85)';
        ctx.lineWidth = 1.5 / opts.zoom;
        ctx.strokeRect(rx, ry, brushSize * CELL_SIZE, brushSize * CELL_SIZE);
        ctx.restore();
      }
    }

    ctx.restore();
  }

  /** Run marching-ants animation only when needed, otherwise idle at 0% CPU */
  syncAnimationLoop(shouldAnimate: boolean, onTick: () => void): void {
    if (shouldAnimate && this.rafId === null) {
      const loop = () => {
        this.dashOffset = (this.dashOffset + 0.35) % 10;
        onTick();
        this.rafId = requestAnimationFrame(loop);
      };
      this.rafId = requestAnimationFrame(loop);
    } else if (!shouldAnimate && this.rafId !== null) {
      cancelAnimationFrame(this.rafId);
      this.rafId = null;
    }
  }

  dispose(): void {
    if (this.rafId !== null) {
      cancelAnimationFrame(this.rafId);
      this.rafId = null;
    }
  }
}
