<script setup lang="ts">
import { ref, onMounted, onUnmounted } from 'vue';
import type { CanvasData, PixelColor, Tool, SelectionRect } from '../types';

const props = defineProps<{
  canvasData: CanvasData;
  activeLayerId: string;
  selectionRect: SelectionRect | null;
  currentTool: Tool;
  currentColor: string;
  zoom: number;
  pan: { x: number, y: number };
  onSaveHistory: () => void;
  onFloodFill: (x: number, y: number) => void;
  onCopy: () => void;
  onPaste: (x: number, y: number) => void;
  onDelete: () => void;
}>();

const emit = defineEmits<{
  (e: 'update:canvasData', data: CanvasData): void;
  (e: 'update:pan', pan: { x: number, y: number }): void;
  (e: 'update:zoom', zoom: number): void;
  (e: 'update:selectionRect', rect: SelectionRect | null): void;
}>();

const canvasRef = ref<HTMLCanvasElement | null>(null);
const containerRef = ref<HTMLElement | null>(null);

// Interaction states
const isMouseDown = ref(false);
const isSelecting = ref(false);
const isMovingSelection = ref(false);
const isDrawingShape = ref(false);
const hasChangedPixels = ref(false);

const selectionStartCoords = ref({ gx: 0, gy: 0 });
const shapeStartPos = ref({ gx: 0, gy: 0 });
const currentMouseCoords = ref({ gx: 0, gy: 0 });
const lastMousePos = ref({ x: 0, y: 0 });
const dashOffset = ref(0);
let animationFrame: number;

const hexToRgba = (hex: string): PixelColor => {
  const r = parseInt(hex.slice(1, 3), 16);
  const g = parseInt(hex.slice(3, 5), 16);
  const b = parseInt(hex.slice(5, 7), 16);
  return { r, g, b, a: 255 };
};

const getLinePixels = (x0: number, y0: number, x1: number, y1: number) => {
  const pixels: { x: number, y: number }[] = [];
  const dx = Math.abs(x1 - x0);
  const dy = Math.abs(y1 - y0);
  const sx = x0 < x1 ? 1 : -1;
  const sy = y0 < y1 ? 1 : -1;
  let err = dx - dy;

  while (true) {
    pixels.push({ x: x0, y: y0 });
    if (x0 === x1 && y0 === y1) break;
    const e2 = 2 * err;
    if (e2 > -dy) { err -= dy; x0 += sx; }
    if (e2 < dx) { err += dx; y0 += sy; }
  }
  return pixels;
};

const getRectPixels = (x0: number, y0: number, x1: number, y1: number) => {
  const pixels: { x: number, y: number }[] = [];
  const minX = Math.min(x0, x1);
  const maxX = Math.max(x0, x1);
  const minY = Math.min(y0, y1);
  const maxY = Math.max(y0, y1);

  for (let x = minX; x <= maxX; x++) {
    pixels.push({ x, y: minY });
    pixels.push({ x, y: maxY });
  }
  for (let y = minY + 1; y < maxY; y++) {
    pixels.push({ x: minX, y });
    pixels.push({ x: maxX, y });
  }
  return pixels;
};

const getEllipsePixels = (x0: number, y0: number, x1: number, y1: number) => {
  const pixels: { x: number, y: number }[] = [];
  const minX = Math.min(x0, x1);
  const maxX = Math.max(x0, x1);
  const minY = Math.min(y0, y1);
  const maxY = Math.max(y0, y1);
  
  const width = maxX - minX;
  const height = maxY - minY;
  
  if (width === 0 && height === 0) return [{ x: minX, y: minY }];
  
  let a = width;
  let b = height;
  let b1 = b & 1;
  let dx = 4 * (1 - a) * b * b;
  let dy = 4 * (b1 + 1) * a * a;
  let err = dx + dy + b1 * a * a;
  let e2: number;

  let xStart = minX;
  let xEnd = maxX;
  let yStart = minY + Math.floor((b + 1) / 2);
  let yEnd = yStart - b1;

  a *= 8 * a;
  b1 = 8 * b * b;

  do {
    pixels.push({ x: xEnd, y: yStart });
    pixels.push({ x: xStart, y: yStart });
    pixels.push({ x: xStart, y: yEnd });
    pixels.push({ x: xEnd, y: yEnd });
    e2 = 2 * err;
    if (e2 <= dy) { yStart++; yEnd--; err += dy += a; }
    if (e2 >= dx || 2 * err > dy) { xStart++; xEnd--; err += dx += b1; }
  } while (xStart <= xEnd);

  while (yStart - yEnd < b) {
    pixels.push({ x: xStart - 1, y: yStart });
    pixels.push({ x: xEnd + 1, y: yStart++ });
    pixels.push({ x: xStart - 1, y: yEnd });
    pixels.push({ x: xEnd + 1, y: yEnd-- });
  }

  return pixels;
};

const draw = () => {
  if (!canvasRef.value) return;
  const ctx = canvasRef.value.getContext('2d');
  if (!ctx) return;

  const dpr = window.devicePixelRatio || 1;
  const canvasW = canvasRef.value.width / dpr;
  const canvasH = canvasRef.value.height / dpr;

  ctx.save();
  ctx.scale(dpr, dpr);

  ctx.fillStyle = '#1a1a1a';
  ctx.fillRect(0, 0, canvasW, canvasH);

  ctx.translate(canvasW / 2 + props.pan.x, canvasH / 2 + props.pan.y);
  ctx.scale(props.zoom, props.zoom);

  const cellSize = 20;
  const worldW = props.canvasData.width * cellSize;
  const worldH = props.canvasData.height * cellSize;
  const boardOffsetX = -worldW / 2;
  const boardOffsetY = -worldH / 2;

  // Background - Checkerboard Pattern
  const checkSize = 10;
  for (let y = 0; y < props.canvasData.height * 2; y++) {
    for (let x = 0; x < props.canvasData.width * 2; x++) {
      ctx.fillStyle = (x + y) % 2 === 0 ? '#ffffff' : '#f0f0f0';
      ctx.fillRect(boardOffsetX + x * cellSize / 2, boardOffsetY + y * cellSize / 2, cellSize / 2, cellSize / 2);
    }
  }

  // Layers
  props.canvasData.layers.forEach(layer => {
    if (!layer.visible) return;
    layer.pixels.forEach((p, i) => {
      if (p.a > 0) {
        const x = i % props.canvasData.width;
        const y = Math.floor(i / props.canvasData.width);
        ctx.fillStyle = `rgba(${p.r},${p.g},${p.b},${p.a / 255})`;
        ctx.fillRect(boardOffsetX + x * cellSize, boardOffsetY + y * cellSize, cellSize, cellSize);
      }
    });
  });

  // Shape Preview
  if (isDrawingShape.value) {
    let previewPixels: { x: number, y: number }[] = [];
    if (props.currentTool === 'line') {
      previewPixels = getLinePixels(shapeStartPos.value.gx, shapeStartPos.value.gy, currentMouseCoords.value.gx, currentMouseCoords.value.gy);
    } else if (props.currentTool === 'rectangle') {
      previewPixels = getRectPixels(shapeStartPos.value.gx, shapeStartPos.value.gy, currentMouseCoords.value.gx, currentMouseCoords.value.gy);
    } else if (props.currentTool === 'ellipse') {
      previewPixels = getEllipsePixels(shapeStartPos.value.gx, shapeStartPos.value.gy, currentMouseCoords.value.gx, currentMouseCoords.value.gy);
    }

    ctx.fillStyle = props.currentColor + '80'; // 50% opacity
    previewPixels.forEach(p => {
      if (p.x >= 0 && p.x < props.canvasData.width && p.y >= 0 && p.y < props.canvasData.height) {
        ctx.fillRect(boardOffsetX + p.x * cellSize, boardOffsetY + p.y * cellSize, cellSize, cellSize);
      }
    });
  }

  // Grid
  if (props.zoom * cellSize > 5) {
    ctx.strokeStyle = 'rgba(0, 0, 0, 0.1)';
    ctx.lineWidth = 1 / props.zoom;
    for (let x = 0; x <= props.canvasData.width; x++) {
      ctx.beginPath();
      ctx.moveTo(boardOffsetX + x * cellSize, boardOffsetY);
      ctx.lineTo(boardOffsetX + x * cellSize, boardOffsetY + worldH);
      ctx.stroke();
    }
    for (let y = 0; y <= props.canvasData.height; y++) {
      ctx.beginPath();
      ctx.moveTo(boardOffsetX, boardOffsetY + y * cellSize);
      ctx.lineTo(boardOffsetX + worldW, boardOffsetY + y * cellSize);
      ctx.stroke();
    }
  }

  // Selection Outline (Marching Ants)
  if (props.selectionRect) {
    const { x, y, width, height } = props.selectionRect;
    ctx.save();
    ctx.strokeStyle = '#000';
    ctx.lineWidth = 1 / props.zoom;
    ctx.setLineDash([4 / props.zoom, 4 / props.zoom]);
    ctx.lineDashOffset = -dashOffset.value / props.zoom;
    ctx.strokeRect(boardOffsetX + x * cellSize, boardOffsetY + y * cellSize, width * cellSize, height * cellSize);
    
    ctx.strokeStyle = '#fff';
    ctx.lineDashOffset = (-dashOffset.value + 4) / props.zoom;
    ctx.strokeRect(boardOffsetX + x * cellSize, boardOffsetY + y * cellSize, width * cellSize, height * cellSize);
    ctx.restore();
  }

  ctx.restore();
};

const getGridCoords = (screenX: number, screenY: number) => {
  if (!canvasRef.value) return null;
  const rect = canvasRef.value.getBoundingClientRect();
  const cellSize = 20;
  const worldX = (screenX - (rect.width / 2 + props.pan.x)) / props.zoom;
  const worldY = (screenY - (rect.height / 2 + props.pan.y)) / props.zoom;
  const worldW = props.canvasData.width * cellSize;
  const worldH = props.canvasData.height * cellSize;
  const gx = Math.floor((worldX - (-worldW / 2)) / cellSize);
  const gy = Math.floor((worldY - (-worldH / 2)) / cellSize);
  return { gx, gy };
};

const paintPixel = (screenX: number, screenY: number) => {
  const coords = getGridCoords(screenX, screenY);
  if (!coords) return;
  const { gx, gy } = coords;

  const activeLayerIndex = props.canvasData.layers.findIndex(l => l.id === props.activeLayerId);
  const activeLayer = props.canvasData.layers[activeLayerIndex];
  if (!activeLayer || activeLayer.locked || !activeLayer.visible) return;

  if (gx >= 0 && gx < props.canvasData.width && gy >= 0 && gy < props.canvasData.height) {
    const newData = { ...props.canvasData };
    newData.layers = [...newData.layers];
    const newActiveLayer = { ...activeLayer };
    newActiveLayer.pixels = [...newActiveLayer.pixels];
    
    const index = gy * props.canvasData.width + gx;
    const newColor = props.currentTool === 'brush' ? hexToRgba(props.currentColor) : { r: 0, g: 0, b: 0, a: 0 };
    
    const oldColor = newActiveLayer.pixels[index];
    if (oldColor.r !== newColor.r || oldColor.g !== newColor.g || oldColor.b !== newColor.b || oldColor.a !== newColor.a) {
      newActiveLayer.pixels[index] = newColor;
      newData.layers[activeLayerIndex] = newActiveLayer;
      emit('update:canvasData', newData);
      hasChangedPixels.value = true;
    }
  }
};

const onMouseDown = (e: MouseEvent) => {
  if (!canvasRef.value) return;
  const rect = canvasRef.value.getBoundingClientRect();
  const x = e.clientX - rect.left;
  const y = e.clientY - rect.top;
  const coords = getGridCoords(x, y);
  if (!coords) return;
  
  isMouseDown.value = true;
  lastMousePos.value = { x, y };
  hasChangedPixels.value = false;

  if (props.currentTool === 'hand') return;
  
  if (['line', 'rectangle', 'ellipse'].includes(props.currentTool)) {
    isDrawingShape.value = true;
    shapeStartPos.value = { gx: coords.gx, gy: coords.gy };
    currentMouseCoords.value = { gx: coords.gx, gy: coords.gy };
    return;
  }

  if (props.currentTool === 'bucket') {
    if (coords.gx >= 0 && coords.gx < props.canvasData.width && coords.gy >= 0 && coords.gy < props.canvasData.height) {
      props.onFloodFill(coords.gx, coords.gy);
    }
    return;
  }

  if (props.currentTool === 'selection') {
    // Check if clicked inside existing selection
    if (props.selectionRect) {
      const { x: rx, y: ry, width, height } = props.selectionRect;
      if (coords.gx >= rx && coords.gx < rx + width && coords.gy >= ry && coords.gy < ry + height) {
        // Start moving
        isMovingSelection.value = true;
        props.onCopy();
        props.onDelete();
        selectionStartCoords.value = { gx: coords.gx, gy: coords.gy };
        return;
      }
    }
    // Start new selection
    isSelecting.value = true;
    selectionStartCoords.value = { gx: coords.gx, gy: coords.gy };
    emit('update:selectionRect', { x: coords.gx, y: coords.gy, width: 1, height: 1 });
    return;
  }

  paintPixel(x, y);
};

const onMouseMove = (e: MouseEvent) => {
  if (!isMouseDown.value || !canvasRef.value) return;
  const rect = canvasRef.value.getBoundingClientRect();
  const x = e.clientX - rect.left;
  const y = e.clientY - rect.top;
  const coords = getGridCoords(x, y);
  if (!coords) return;

  if (props.currentTool === 'hand') {
    emit('update:pan', {
      x: props.pan.x + (x - lastMousePos.value.x),
      y: props.pan.y + (y - lastMousePos.value.y)
    });
  } else if (isDrawingShape.value) {
    currentMouseCoords.value = { gx: coords.gx, gy: coords.gy };
  } else if (isSelecting.value) {
    const gx = Math.min(coords.gx, selectionStartCoords.value.gx);
    const gy = Math.min(coords.gy, selectionStartCoords.value.gy);
    const w = Math.abs(coords.gx - selectionStartCoords.value.gx) + 1;
    const h = Math.abs(coords.gy - selectionStartCoords.value.gy) + 1;
    emit('update:selectionRect', { x: gx, y: gy, width: w, height: h });
  } else if (isMovingSelection.value && props.selectionRect) {
    const dx = coords.gx - selectionStartCoords.value.gx;
    const dy = coords.gy - selectionStartCoords.value.gy;
    if (dx !== 0 || dy !== 0) {
      emit('update:selectionRect', {
        ...props.selectionRect,
        x: props.selectionRect.x + dx,
        y: props.selectionRect.y + dy
      });
      selectionStartCoords.value = { gx: coords.gx, gy: coords.gy };
    }
  } else if (props.currentTool !== 'bucket' && props.currentTool !== 'selection') {
    paintPixel(x, y);
  }
  
  lastMousePos.value = { x, y };
};

const onMouseUp = () => {
  if (isDrawingShape.value) {
    let finalPixels: { x: number, y: number }[] = [];
    if (props.currentTool === 'line') {
      finalPixels = getLinePixels(shapeStartPos.value.gx, shapeStartPos.value.gy, currentMouseCoords.value.gx, currentMouseCoords.value.gy);
    } else if (props.currentTool === 'rectangle') {
      finalPixels = getRectPixels(shapeStartPos.value.gx, shapeStartPos.value.gy, currentMouseCoords.value.gx, currentMouseCoords.value.gy);
    } else if (props.currentTool === 'ellipse') {
      finalPixels = getEllipsePixels(shapeStartPos.value.gx, shapeStartPos.value.gy, currentMouseCoords.value.gx, currentMouseCoords.value.gy);
    }

    const activeLayerIndex = props.canvasData.layers.findIndex(l => l.id === props.activeLayerId);
    const activeLayer = props.canvasData.layers[activeLayerIndex];
    
    if (activeLayer && !activeLayer.locked && activeLayer.visible && finalPixels.length > 0) {
      const newData = { ...props.canvasData };
      newData.layers = [...newData.layers];
      const newActiveLayer = { ...activeLayer };
      newActiveLayer.pixels = [...newActiveLayer.pixels];
      
      const fillColor = hexToRgba(props.currentColor);
      let changed = false;

      finalPixels.forEach(p => {
        if (p.x >= 0 && p.x < props.canvasData.width && p.y >= 0 && p.y < props.canvasData.height) {
          const index = p.y * props.canvasData.width + p.x;
          newActiveLayer.pixels[index] = fillColor;
          changed = true;
        }
      });

      if (changed) {
        newData.layers[activeLayerIndex] = newActiveLayer;
        emit('update:canvasData', newData);
        props.onSaveHistory();
      }
    }
    isDrawingShape.value = false;
  } else if (isMovingSelection.value && props.selectionRect) {
    props.onPaste(props.selectionRect.x, props.selectionRect.y);
  } else if (hasChangedPixels.value) {
    props.onSaveHistory();
  }
  
  isMouseDown.value = false;
  isSelecting.value = false;
  isMovingSelection.value = false;
};

const onWheel = (e: WheelEvent) => {
  e.preventDefault();
  const factor = e.deltaY > 0 ? 0.9 : 1.1;
  const newZoom = Math.max(0.1, Math.min(props.zoom * factor, 50));
  
  if (newZoom !== props.zoom && canvasRef.value) {
    const rect = canvasRef.value.getBoundingClientRect();
    const mouseX = e.clientX - rect.left;
    const mouseY = e.clientY - rect.top;

    // Center zoom on mouse position
    const dx = (mouseX - (rect.width / 2 + props.pan.x)) / props.zoom;
    const dy = (mouseY - (rect.height / 2 + props.pan.y)) / props.zoom;

    const newPanX = mouseX - rect.width / 2 - dx * newZoom;
    const newPanY = mouseY - rect.height / 2 - dy * newZoom;

    emit('update:zoom', newZoom);
    emit('update:pan', { x: newPanX, y: newPanY });
  }
};

const updateSize = () => {
  if (!canvasRef.value || !containerRef.value) return;
  const rect = containerRef.value.getBoundingClientRect();
  const dpr = window.devicePixelRatio || 1;
  canvasRef.value.width = rect.width * dpr;
  canvasRef.value.height = rect.height * dpr;
};

const animate = () => {
  dashOffset.value = (dashOffset.value + 0.3) % 8;
  draw();
  animationFrame = requestAnimationFrame(animate);
};

onMounted(() => {
  updateSize();
  window.addEventListener('resize', updateSize);
  animate();
});

onUnmounted(() => {
  window.removeEventListener('resize', updateSize);
  cancelAnimationFrame(animationFrame);
});
</script>

<template>
  <main ref="containerRef" class="canvas-area" @wheel="onWheel">
    <canvas
      ref="canvasRef"
      @mousedown="onMouseDown"
      @mousemove="onMouseMove"
      @mouseup="onMouseUp"
      @mouseleave="onMouseUp"
    ></canvas>
  </main>
</template>

<style scoped>
.canvas-area { flex: 1; background-color: #1a1a1a; overflow: hidden; position: relative; }
canvas { width: 100%; height: 100%; cursor: crosshair; }
</style>
