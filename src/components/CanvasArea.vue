<script setup lang="ts">
import { ref, onMounted, onUnmounted, watch } from 'vue';
import { useProjectStore } from '../stores/projectStore';
import { useToolStore } from '../stores/toolStore';
import { CanvasRenderer } from '../engine/CanvasRenderer';
import {
  getEllipsePixels,
  getLinePixels,
  getRectPixels,
  hexToRgba,
  type Point,
} from '../engine/pixelUtils';

const project = useProjectStore();
const tool = useToolStore();

const containerRef = ref<HTMLElement | null>(null);
const canvasRef = ref<HTMLCanvasElement | null>(null);

let renderer: CanvasRenderer | null = null;
let resizeObserver: ResizeObserver | null = null;

// Transient pointer interaction state (non-reactive for zero overhead)
let isPointerDown = false;
let isPanning = false;
let isPainting = false;
let isSelectingMarquee = false;
let isSelectingLasso = false;
let isMovingFloating = false;
let isRotatingFloating = false;
let isDrawingShape = false;

let lastScreenPos = { x: 0, y: 0 };
let lastGridPos = { gx: -1, gy: -1 };
let dragStartGrid = { gx: 0, gy: 0 };
let shapeCurrentGrid = { gx: 0, gy: 0 };
let lassoPoints: Point[] = [];
let hoverGrid: { gx: number; gy: number } | null = null;

const getShapePreview = (): { pixels: Point[]; color: string } | null => {
  if (!isDrawingShape) return null;
  let pixels: Point[] = [];
  if (tool.currentTool === 'line') {
    pixels = getLinePixels(dragStartGrid.gx, dragStartGrid.gy, shapeCurrentGrid.gx, shapeCurrentGrid.gy);
  } else if (tool.currentTool === 'rectangle') {
    pixels = getRectPixels(dragStartGrid.gx, dragStartGrid.gy, shapeCurrentGrid.gx, shapeCurrentGrid.gy);
  } else if (tool.currentTool === 'ellipse') {
    pixels = getEllipsePixels(dragStartGrid.gx, dragStartGrid.gy, shapeCurrentGrid.gx, shapeCurrentGrid.gy);
  }
  return { pixels, color: tool.currentColor };
};

const drawNow = () => {
  if (!renderer) return;
  const engine = project.getEngine();
  const showBrushCursor =
    hoverGrid && (tool.currentTool === 'brush' || tool.currentTool === 'eraser');

  renderer.render(engine, {
    zoom: tool.zoom,
    pan: tool.pan,
    showGrid: tool.showGrid,
    shapePreview: getShapePreview(),
    lassoPreview: isSelectingLasso ? lassoPoints : null,
    hoverCell: showBrushCursor
      ? { gx: hoverGrid!.gx, gy: hoverGrid!.gy, brushSize: tool.brushSize }
      : null,
  });

  // Only animate RAF loop when marching ants are visible
  renderer.syncAnimationLoop(engine.hasSelection(), drawNow);
};

const getLocalPos = (e: MouseEvent) => {
  const rect = canvasRef.value!.getBoundingClientRect();
  return { x: e.clientX - rect.left, y: e.clientY - rect.top };
};

const onMouseDown = (e: MouseEvent) => {
  if (!canvasRef.value || !renderer) return;
  const engine = project.getEngine();
  if (!engine.hasCanvas) return;

  const { x, y } = getLocalPos(e);
  const { gx, gy } = renderer.screenToGrid(x, y, engine, tool.zoom, tool.pan);

  isPointerDown = true;
  lastScreenPos = { x, y };
  lastGridPos = { gx, gy };
  dragStartGrid = { gx, gy };

  // Middle click or Hand tool -> Pan
  if (e.button === 1 || tool.currentTool === 'hand') {
    isPanning = true;
    return;
  }
  if (e.button !== 0) return;

  // Check Floating Selection interactions first
  if (engine.floatingSelection) {
    if (renderer.isHitRotationHandle(x, y, engine, tool.zoom, tool.pan)) {
      isRotatingFloating = true;
      return;
    }
    const fs = engine.floatingSelection;
    if (gx >= fs.x && gx < fs.x + fs.width && gy >= fs.y && gy < fs.y + fs.height) {
      isMovingFloating = true;
      return;
    }
    // Clicked outside floating selection -> stamp it down automatically
    project.stampFloatingSelection();
  }

  if (tool.currentTool === 'eyedropper') {
    project.pickColorAt(gx, gy);
    return;
  }

  if (tool.currentTool === 'bucket') {
    project.floodFill(gx, gy);
    return;
  }

  if (tool.currentTool === 'selection-marquee' || tool.currentTool === 'selection-lasso') {
    if (engine.isPixelSelected(gx, gy)) {
      project.liftSelection();
      isMovingFloating = true;
      drawNow();
      return;
    }
    project.clearSelection();
    if (tool.currentTool === 'selection-marquee') {
      isSelectingMarquee = true;
      engine.setMarqueeSelection(gx, gy, gx, gy);
      project.syncMeta();
    } else {
      isSelectingLasso = true;
      lassoPoints = [{ x: gx, y: gy }];
    }
    drawNow();
    return;
  }

  if (tool.currentTool === 'line' || tool.currentTool === 'rectangle' || tool.currentTool === 'ellipse') {
    isDrawingShape = true;
    shapeCurrentGrid = { gx, gy };
    drawNow();
    return;
  }

  if (tool.currentTool === 'brush' || tool.currentTool === 'eraser') {
    engine.beginStroke();
    isPainting = true;
    const rgba = tool.currentTool === 'brush' ? hexToRgba(tool.currentColor) : ([0, 0, 0, 0] as const);
    engine.paintPoint(gx, gy, [rgba[0], rgba[1], rgba[2], rgba[3]], tool.brushSize);
    drawNow();
  }
};

const onMouseMove = (e: MouseEvent) => {
  if (!canvasRef.value || !renderer) return;
  const engine = project.getEngine();
  if (!engine.hasCanvas) return;

  const { x, y } = getLocalPos(e);
  const { gx, gy } = renderer.screenToGrid(x, y, engine, tool.zoom, tool.pan);

  const hoverChanged = !hoverGrid || hoverGrid.gx !== gx || hoverGrid.gy !== gy;
  hoverGrid = { gx, gy };

  if (!isPointerDown) {
    if (hoverChanged && (tool.currentTool === 'brush' || tool.currentTool === 'eraser')) {
      drawNow();
    }
    return;
  }

  if (isPanning) {
    tool.pan = {
      x: tool.pan.x + (x - lastScreenPos.x),
      y: tool.pan.y + (y - lastScreenPos.y),
    };
    lastScreenPos = { x, y };
    drawNow();
    return;
  }

  if (isRotatingFloating && engine.floatingSelection) {
    engine.floatingSelection.rotation = renderer.getRotationAngle(x, y, engine, tool.zoom, tool.pan);
    drawNow();
    return;
  }

  if (isMovingFloating && engine.floatingSelection) {
    const dx = gx - dragStartGrid.gx;
    const dy = gy - dragStartGrid.gy;
    if (dx !== 0 || dy !== 0) {
      engine.floatingSelection.x += dx;
      engine.floatingSelection.y += dy;
      dragStartGrid = { gx, gy };
      drawNow();
    }
    return;
  }

  if (isSelectingMarquee) {
    engine.setMarqueeSelection(dragStartGrid.gx, dragStartGrid.gy, gx, gy);
    project.syncMeta();
    drawNow();
    return;
  }

  if (isSelectingLasso) {
    const last = lassoPoints[lassoPoints.length - 1];
    if (!last || last.x !== gx || last.y !== gy) {
      lassoPoints.push({ x: gx, y: gy });
      drawNow();
    }
    return;
  }

  if (isDrawingShape) {
    if (shapeCurrentGrid.gx !== gx || shapeCurrentGrid.gy !== gy) {
      shapeCurrentGrid = { gx, gy };
      drawNow();
    }
    return;
  }

  if (isPainting) {
    const rgba = tool.currentTool === 'brush' ? hexToRgba(tool.currentColor) : ([0, 0, 0, 0] as const);
    engine.paintLine(
      lastGridPos.gx,
      lastGridPos.gy,
      gx,
      gy,
      [rgba[0], rgba[1], rgba[2], rgba[3]],
      tool.brushSize,
    );
    lastGridPos = { gx, gy };
    drawNow();
  }

  lastScreenPos = { x, y };
};

const finishPointerInteraction = () => {
  if (!isPointerDown) return;
  const engine = project.getEngine();

  if (isPainting) {
    project.commitStroke();
  }

  if (isSelectingLasso && lassoPoints.length > 0) {
    engine.setLassoSelection(lassoPoints);
    lassoPoints = [];
    project.syncMeta();
  }

  if (isDrawingShape) {
    const preview = getShapePreview();
    if (preview) {
      project.drawShape(preview.pixels);
    }
  }

  isPointerDown = false;
  isPanning = false;
  isPainting = false;
  isSelectingMarquee = false;
  isSelectingLasso = false;
  isMovingFloating = false;
  isRotatingFloating = false;
  isDrawingShape = false;

  drawNow();
};

const onMouseLeave = () => {
  hoverGrid = null;
  finishPointerInteraction();
  drawNow();
};

const onWheel = (e: WheelEvent) => {
  e.preventDefault();
  if (!canvasRef.value) return;
  const factor = e.deltaY > 0 ? 0.9 : 1.1;
  const newZoom = Math.max(0.15, Math.min(tool.zoom * factor, 40));
  if (newZoom !== tool.zoom) {
    const rect = canvasRef.value.getBoundingClientRect();
    const mouseX = e.clientX - rect.left;
    const mouseY = e.clientY - rect.top;
    const dx = (mouseX - (rect.width / 2 + tool.pan.x)) / tool.zoom;
    const dy = (mouseY - (rect.height / 2 + tool.pan.y)) / tool.zoom;
    tool.zoom = newZoom;
    tool.pan = {
      x: mouseX - rect.width / 2 - dx * newZoom,
      y: mouseY - rect.height / 2 - dy * newZoom,
    };
    drawNow();
  }
};

watch(
  () => [project.renderVersion, tool.zoom, tool.pan.x, tool.pan.y, tool.showGrid, tool.brushSize],
  () => drawNow(),
);

onMounted(() => {
  if (!canvasRef.value || !containerRef.value) return;
  renderer = new CanvasRenderer(canvasRef.value);

  const updateSize = () => {
    if (!containerRef.value || !renderer) return;
    const rect = containerRef.value.getBoundingClientRect();
    renderer.resize(rect.width, rect.height);
    drawNow();
  };

  updateSize();
  resizeObserver = new ResizeObserver(updateSize);
  resizeObserver.observe(containerRef.value);
});

onUnmounted(() => {
  resizeObserver?.disconnect();
  renderer?.dispose();
});
</script>

<template>
  <main
    ref="containerRef"
    class="relative flex-1 overflow-hidden bg-surface-950"
    @wheel.prevent="onWheel"
  >
    <canvas
      ref="canvasRef"
      class="block h-full w-full"
      :class="tool.currentTool === 'hand' ? 'cursor-grab active:cursor-grabbing' : 'cursor-crosshair'"
      @mousedown="onMouseDown"
      @mousemove="onMouseMove"
      @mouseup="finishPointerInteraction"
      @mouseleave="onMouseLeave"
    />
  </main>
</template>
