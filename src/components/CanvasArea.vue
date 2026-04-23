<script setup lang="ts">
import { ref, onMounted, onUnmounted } from 'vue';
import type { CanvasData, PixelColor, Tool, SelectionRect, FloatingSelection } from '../types';

const props = defineProps<{
  canvasData: CanvasData;
  activeLayerId: string;
  selectionRect: SelectionRect | null;
  selectionMask: boolean[];
  floatingSelection: FloatingSelection | null;
  isMovingSelection: boolean;
  currentTool: Tool;
  currentColor: string;
  zoom: number;
  pan: { x: number, y: number };
  onSaveHistory: () => void;
  onFloodFill: (x: number, y: number) => void;
  onCopy: () => void;
  onPaste: (x: number, y: number) => void;
  onDelete: () => void;
  onLiftSelection: () => void;
  onStampFloatingSelection: () => void;
  onClearSelection: () => void;
}>();

const emit = defineEmits<{
  (e: 'update:canvasData', data: CanvasData): void;
  (e: 'update:pan', pan: { x: number, y: number }): void;
  (e: 'update:zoom', zoom: number): void;
  (e: 'update:selectionRect', rect: SelectionRect | null): void;
  (e: 'update:selectionMask', mask: boolean[]): void;
  (e: 'update:floatingSelection', fs: FloatingSelection | null): void;
  (e: 'update:isMovingSelection', moving: boolean): void;
}>();

const canvasRef = ref<HTMLCanvasElement | null>(null);
const containerRef = ref<HTMLElement | null>(null);

// Interaction states
const isMouseDown = ref(false);
const isSelecting = ref(false);
const isRotating = ref(false);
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
  
  let a = width, b = height, b1 = b & 1;
  let dx = 4 * (1 - a) * b * b, dy = 4 * (b1 + 1) * a * a;
  let err = dx + dy + b1 * a * a, e2: number;

  let xStart = minX, xEnd = maxX;
  let yStart = minY + Math.floor((b + 1) / 2), yEnd = yStart - b1;
  a *= 8 * a; b1 = 8 * b * b;

  do {
    pixels.push({ x: xEnd, y: yStart }, { x: xStart, y: yStart }, { x: xStart, y: yEnd }, { x: xEnd, y: yEnd });
    e2 = 2 * err;
    if (e2 <= dy) { yStart++; yEnd--; err += dy += a; }
    if (e2 >= dx || 2 * err > dy) { xStart++; xEnd--; err += dx += b1; }
  } while (xStart <= xEnd);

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

  // Floating Selection Layer
  if (props.floatingSelection) {
    const fs = props.floatingSelection;
    ctx.save();
    // Move to center of floating selection
    ctx.translate(boardOffsetX + (fs.x + fs.width / 2) * cellSize, boardOffsetY + (fs.y + fs.height / 2) * cellSize);
    ctx.rotate((fs.rotation * Math.PI) / 180);
    
    fs.pixels.forEach((p, i) => {
      if (p.a > 0) {
        const x = i % fs.width - fs.width / 2;
        const y = Math.floor(i / fs.width) - fs.height / 2;
        ctx.fillStyle = `rgba(${p.r},${p.g},${p.b},${p.a / 255})`;
        ctx.fillRect(x * cellSize, y * cellSize, cellSize, cellSize);
      }
    });
    
    // Draw Floating Border & Handles
    ctx.strokeStyle = '#007aff';
    ctx.lineWidth = 2 / props.zoom;
    ctx.strokeRect(-fs.width/2 * cellSize, -fs.height/2 * cellSize, fs.width * cellSize, fs.height * cellSize);
    
    // Rotation Handle
    ctx.fillStyle = '#007aff';
    ctx.beginPath();
    ctx.arc(0, (-fs.height/2 - 1.5) * cellSize, 6 / props.zoom, 0, Math.PI * 2);
    ctx.fill();
    ctx.restore();
  }

  // Selection Mask (Blue)
  if (props.selectionMask.length > 0) {
    ctx.fillStyle = 'rgba(0, 122, 255, 0.2)';
    props.selectionMask.forEach((selected, i) => {
      if (selected) {
        const x = i % props.canvasData.width;
        const y = Math.floor(i / props.canvasData.width);
        ctx.fillRect(boardOffsetX + x * cellSize, boardOffsetY + y * cellSize, cellSize, cellSize);
      }
    });
  }

  // Shape Preview
  if (isDrawingShape.value) {
    let previewPixels: { x: number, y: number }[] = [];
    if (props.currentTool === 'line') previewPixels = getLinePixels(shapeStartPos.value.gx, shapeStartPos.value.gy, currentMouseCoords.value.gx, currentMouseCoords.value.gy);
    else if (props.currentTool === 'rectangle') previewPixels = getRectPixels(shapeStartPos.value.gx, shapeStartPos.value.gy, currentMouseCoords.value.gx, currentMouseCoords.value.gy);
    else if (props.currentTool === 'ellipse') previewPixels = getEllipsePixels(shapeStartPos.value.gx, shapeStartPos.value.gy, currentMouseCoords.value.gx, currentMouseCoords.value.gy);

    ctx.fillStyle = props.currentColor + '80';
    previewPixels.forEach(p => {
      if (p.x >= 0 && p.x < props.canvasData.width && p.y >= 0 && p.y < props.canvasData.height) {
        ctx.fillRect(boardOffsetX + p.x * cellSize, boardOffsetY + p.y * cellSize, cellSize, cellSize);
      }
    });
  }

  // Selection Outline (Marching Ants)
  if (props.selectionRect) {
    const { x, y, width, height } = props.selectionRect;
    ctx.save();
    ctx.strokeStyle = '#fff';
    ctx.lineWidth = 1 / props.zoom;
    ctx.setLineDash([4 / props.zoom, 4 / props.zoom]);
    ctx.lineDashOffset = -dashOffset.value / props.zoom;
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

const onMouseDown = (e: MouseEvent) => {
  if (!canvasRef.value) return;
  const rect = canvasRef.value.getBoundingClientRect();
  const x = e.clientX - rect.left, y = e.clientY - rect.top;
  const coords = getGridCoords(x, y);
  if (!coords) return;
  
  isMouseDown.value = true;
  lastMousePos.value = { x, y };

  if (props.currentTool === 'hand') return;

  // Rotation Handle check
  if (props.floatingSelection) {
    const fs = props.floatingSelection;
    const cellSize = 20;
    const worldW = props.canvasData.width * cellSize, worldH = props.canvasData.height * cellSize;
    const boardOffsetX = -worldW / 2, boardOffsetY = -worldH / 2;

    // Calc relative screen pos of handle
    const angleRad = (fs.rotation * Math.PI) / 180;
    const handleLocalY = (-fs.height / 2 - 1.5) * cellSize;
    const hx = Math.sin(angleRad) * -handleLocalY;
    const hy = Math.cos(angleRad) * handleLocalY;
    
    const handleWorldX = (fs.x + fs.width / 2) * cellSize + boardOffsetX + hx;
    const handleWorldY = (fs.y + fs.height / 2) * cellSize + boardOffsetY + hy;
    
    const handleScreenX = rect.width / 2 + props.pan.x + handleWorldX * props.zoom;
    const handleScreenY = rect.height / 2 + props.pan.y + handleWorldY * props.zoom;
    
    const dist = Math.sqrt((x - handleScreenX)**2 + (y - handleScreenY)**2);
    if (dist < 15) {
      isRotating.value = true;
      return;
    }
    
    // Check if click inside floating box (simple AABB for now)
    if (coords.gx >= fs.x && coords.gx < fs.x + fs.width && coords.gy >= fs.y && coords.gy < fs.y + fs.height) {
      emit('update:isMovingSelection', true);
      selectionStartCoords.value = { gx: coords.gx, gy: coords.gy };
      return;
    }
  }

  if (['selection-marquee', 'selection-lasso', 'selection'].includes(props.currentTool)) {
    const idx = coords.gy * props.canvasData.width + coords.gx;
    if (props.selectionMask[idx]) {
      props.onLiftSelection(); // Pick it up!
      emit('update:isMovingSelection', true);
      selectionStartCoords.value = { gx: coords.gx, gy: coords.gy };
      return;
    }
    isSelecting.value = true;
    selectionStartCoords.value = { gx: coords.gx, gy: coords.gy };
    props.onClearSelection();
    return;
  }

  if (['line', 'rectangle', 'ellipse'].includes(props.currentTool)) {
    isDrawingShape.value = true;
    shapeStartPos.value = { gx: coords.gx, gy: coords.gy };
    currentMouseCoords.value = { gx: coords.gx, gy: coords.gy };
    return;
  }

  if (props.currentTool === 'bucket') {
    props.onFloodFill(coords.gx, coords.gy);
    return;
  }

  paintPixel(x, y);
};

const onMouseMove = (e: MouseEvent) => {
  if (!isMouseDown.value || !canvasRef.value) return;
  const rect = canvasRef.value.getBoundingClientRect();
  const x = e.clientX - rect.left, y = e.clientY - rect.top;
  const coords = getGridCoords(x, y);
  if (!coords) return;

  if (props.currentTool === 'hand') {
    emit('update:pan', { x: props.pan.x + (x - lastMousePos.value.x), y: props.pan.y + (y - lastMousePos.value.y) });
  } else if (isRotating.value && props.floatingSelection) {
    const fs = props.floatingSelection;
    const centerX = rect.width / 2 + props.pan.x + (boardOffsetX(fs.x + fs.width/2)) * props.zoom; // Simplified
    // More accurate rotation calc
    const dx = x - (rect.width/2 + props.pan.x + ((-props.canvasData.width/2 + fs.x + fs.width/2)*20)*props.zoom);
    const dy = y - (rect.height/2 + props.pan.y + ((-props.canvasData.height/2 + fs.y + fs.height/2)*20)*props.zoom);
    const angle = Math.atan2(dx, -dy) * 180 / Math.PI;
    emit('update:floatingSelection', { ...fs, rotation: angle });
  } else if (isSelecting.value) {
    const newMask = Array(props.canvasData.width * props.canvasData.height).fill(false);
    const minX = Math.min(coords.gx, selectionStartCoords.value.gx), maxX = Math.max(coords.gx, selectionStartCoords.value.gx);
    const minY = Math.min(coords.gy, selectionStartCoords.value.gy), maxY = Math.max(coords.gy, selectionStartCoords.value.gy);
    if (props.currentTool === 'selection-marquee' || props.currentTool === 'selection') {
      for (let gy = minY; gy <= maxY; gy++) for (let gx = minX; gx <= maxX; gx++) if (gx >= 0 && gx < props.canvasData.width && gy >= 0 && gy < props.canvasData.height) newMask[gy * props.canvasData.width + gx] = true;
      emit('update:selectionMask', newMask);
      emit('update:selectionRect', { x: minX, y: minY, width: maxX - minX + 1, height: maxY - minY + 1, rotation: 0 });
    } else if (props.currentTool === 'selection-lasso') {
      const updatedMask = [...props.selectionMask];
      getLinePixels(selectionStartCoords.value.gx, selectionStartCoords.value.gy, coords.gx, coords.gy).forEach(p => {
        if (p.x >= 0 && p.x < props.canvasData.width && p.y >= 0 && p.y < props.canvasData.height) updatedMask[p.y * props.canvasData.width + p.x] = true;
      });
      emit('update:selectionMask', updatedMask);
      selectionStartCoords.value = { gx: coords.gx, gy: coords.gy };
    }
  } else if (props.isMovingSelection && props.floatingSelection) {
    const dx = coords.gx - selectionStartCoords.value.gx, dy = coords.gy - selectionStartCoords.value.gy;
    if (dx !== 0 || dy !== 0) {
      emit('update:floatingSelection', { ...props.floatingSelection, x: props.floatingSelection.x + dx, y: props.floatingSelection.y + dy });
      selectionStartCoords.value = { gx: coords.gx, gy: coords.gy };
    }
  } else if (isDrawingShape.value) {
    currentMouseCoords.value = { gx: coords.gx, gy: coords.gy };
  } else {
    paintPixel(x, y);
  }
  lastMousePos.value = { x, y };
};

const boardOffsetX = (gx: number) => (-props.canvasData.width * 20 / 2) + gx * 20;
const boardOffsetY = (gy: number) => (-props.canvasData.height * 20 / 2) + gy * 20;

const onMouseUp = () => {
  isMouseDown.value = false;
  isSelecting.value = false;
  isRotating.value = false;
  emit('update:isMovingSelection', false);
  if (isDrawingShape.value) {
    let finalPixels: { x: number, y: number }[] = [];
    if (props.currentTool === 'line') finalPixels = getLinePixels(shapeStartPos.value.gx, shapeStartPos.value.gy, currentMouseCoords.value.gx, currentMouseCoords.value.gy);
    else if (props.currentTool === 'rectangle') finalPixels = getRectPixels(shapeStartPos.value.gx, shapeStartPos.value.gy, currentMouseCoords.value.gx, currentMouseCoords.value.gy);
    else if (props.currentTool === 'ellipse') finalPixels = getEllipsePixels(shapeStartPos.value.gx, shapeStartPos.value.gy, currentMouseCoords.value.gx, currentMouseCoords.value.gy);
    
    const idx = props.canvasData.layers.findIndex(l => l.id === props.activeLayerId);
    if (idx !== -1 && finalPixels.length > 0) {
      const newData = { ...props.canvasData };
      const layer = { ...newData.layers[idx], pixels: [...newData.layers[idx].pixels] };
      const color = hexToRgba(props.currentColor);
      finalPixels.forEach(p => { if (p.x >= 0 && p.x < props.canvasData.width && p.y >= 0 && p.y < props.canvasData.height) layer.pixels[p.y * props.canvasData.width + p.x] = color; });
      newData.layers[idx] = layer;
      emit('update:canvasData', newData);
      props.onSaveHistory();
    }
    isDrawingShape.value = false;
  }
};

const onWheel = (e: WheelEvent) => {
  e.preventDefault();
  const factor = e.deltaY > 0 ? 0.9 : 1.1;
  const newZoom = Math.max(0.1, Math.min(props.zoom * factor, 50));
  if (newZoom !== props.zoom && canvasRef.value) {
    const rect = canvasRef.value.getBoundingClientRect();
    const mouseX = e.clientX - rect.left, mouseY = e.clientY - rect.top;
    const dx = (mouseX - (rect.width / 2 + props.pan.x)) / props.zoom;
    const dy = (mouseY - (rect.height / 2 + props.pan.y)) / props.zoom;
    emit('update:zoom', newZoom);
    emit('update:pan', { x: mouseX - rect.width / 2 - dx * newZoom, y: mouseY - rect.height / 2 - dy * newZoom });
  }
};

const paintPixel = (screenX: number, screenY: number) => {
  const coords = getGridCoords(screenX, screenY);
  if (!coords) return;
  const activeLayerIndex = props.canvasData.layers.findIndex(l => l.id === props.activeLayerId);
  const activeLayer = props.canvasData.layers[activeLayerIndex];
  if (!activeLayer || activeLayer.locked || !activeLayer.visible) return;
  if (coords.gx >= 0 && coords.gx < props.canvasData.width && coords.gy >= 0 && coords.gy < props.canvasData.height) {
    const newData = { ...props.canvasData };
    newData.layers = [...newData.layers];
    const newActiveLayer = { ...activeLayer, pixels: [...activeLayer.pixels] };
    const index = coords.gy * props.canvasData.width + coords.gx;
    const newColor = props.currentTool === 'brush' ? hexToRgba(props.currentColor) : { r: 0, g: 0, b: 0, a: 0 };
    if (!colorsMatch(newActiveLayer.pixels[index], newColor)) {
      newActiveLayer.pixels[index] = newColor;
      newData.layers[activeLayerIndex] = newActiveLayer;
      emit('update:canvasData', newData);
      hasChangedPixels.value = true;
    }
  }
};
const colorsMatch = (c1: PixelColor, c2: PixelColor) => c1.r === c2.r && c1.g === c2.g && c1.b === c2.b && c1.a === c2.a;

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

onMounted(() => { updateSize(); window.addEventListener('resize', updateSize); animate(); });
onUnmounted(() => { window.removeEventListener('resize', updateSize); cancelAnimationFrame(animationFrame); });
</script>

<template>
  <main ref="containerRef" class="canvas-area" @wheel="onWheel">
    <canvas ref="canvasRef" @mousedown="onMouseDown" @mousemove="onMouseMove" @mouseup="onMouseUp" @mouseleave="onMouseUp"></canvas>
  </main>
</template>

<style scoped>
.canvas-area { flex: 1; background-color: #1a1a1a; overflow: hidden; position: relative; }
canvas { width: 100%; height: 100%; cursor: crosshair; }
</style>
