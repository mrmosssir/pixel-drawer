import { ref, computed } from 'vue';
import { invoke } from '@tauri-apps/api/core';
import type { CanvasData, PixelColor, Tool, Layer, SelectionRect, ClipboardData, FloatingSelection } from '../types';

export function useEditor() {
  const canvasData = ref<CanvasData | null>(null);
  const isDirty = ref(false);

  const activeLayerId = ref('');
  const selectionRect = ref<SelectionRect | null>(null);
  const selectionMask = ref<boolean[]>([]);
  const floatingSelection = ref<FloatingSelection | null>(null);
  const isMovingSelection = ref(false);
  const clipboard = ref<ClipboardData | null>(null);
  const currentColor = ref('#000000');
  const currentTool = ref<Tool>('brush');
  const zoom = ref(1.0);
  const pan = ref({ x: 0, y: 0 });
  const isMacOS = ref(false);
  const isGenerating = ref(false);
  const generationProgress = ref(0);

  // Undo/Redo State
  const history = ref<string[]>([]);
  const historyIndex = ref(-1);
  const MAX_HISTORY = 50;

  const activeLayerIndex = computed(() => {
    if (!canvasData.value) return -1;
    return canvasData.value.layers.findIndex(l => l.id === activeLayerId.value);
  });

  const activeLayer = computed(() => {
    if (!canvasData.value || activeLayerIndex.value === -1) return null;
    return canvasData.value.layers[activeLayerIndex.value];
  });

  const saveHistory = () => {
    if (!canvasData.value) return;
    try {
      const snapshot = JSON.stringify({
        layers: canvasData.value.layers,
        activeLayerId: activeLayerId.value,
        selectionRect: selectionRect.value,
        selectionMask: selectionMask.value,
        floatingSelection: floatingSelection.value
      });
      if (historyIndex.value < history.value.length - 1) {
        history.value = history.value.slice(0, historyIndex.value + 1);
      }
      history.value.push(snapshot);
      if (history.value.length > MAX_HISTORY) {
        history.value.shift();
      } else {
        historyIndex.value++;
      }
      isDirty.value = true;
    } catch (e) {
      console.error("History snapshot error:", e);
    }
  };

  const undo = () => {
    if (!canvasData.value || historyIndex.value <= 0) return;
    historyIndex.value--;
    const state = JSON.parse(history.value[historyIndex.value]);
    canvasData.value.layers = state.layers;
    activeLayerId.value = state.activeLayerId;
    selectionRect.value = state.selectionRect || null;
    selectionMask.value = state.selectionMask || [];
    floatingSelection.value = state.floatingSelection || null;
    isDirty.value = true;
  };

  const redo = () => {
    if (!canvasData.value || historyIndex.value >= history.value.length - 1) return;
    historyIndex.value++;
    const state = JSON.parse(history.value[historyIndex.value]);
    canvasData.value.layers = state.layers;
    activeLayerId.value = state.activeLayerId;
    selectionRect.value = state.selectionRect || null;
    selectionMask.value = state.selectionMask || [];
    floatingSelection.value = state.floatingSelection || null;
    isDirty.value = true;
  };

  const hexToRgba = (hex: string): PixelColor => {
    const r = parseInt(hex.slice(1, 3), 16);
    const g = parseInt(hex.slice(3, 5), 16);
    const b = parseInt(hex.slice(5, 7), 16);
    return { r, g, b, a: 255 };
  };

  const colorsMatch = (c1: PixelColor, c2: PixelColor) => {
    return c1.r === c2.r && c1.g === c2.g && c1.b === c2.b && c1.a === c2.a;
  };

  const floodFill = (startX: number, startY: number) => {
    if (!canvasData.value || !activeLayer.value || activeLayer.value.locked || !activeLayer.value.visible) return;

    const width = canvasData.value.width;
    const height = canvasData.value.height;
    const targetIdx = startY * width + startX;
    const targetColor = { ...activeLayer.value.pixels[targetIdx] };
    const fillColor = hexToRgba(currentColor.value);

    if (colorsMatch(targetColor, fillColor)) return;

    const pixels = [...activeLayer.value.pixels];
    const queue: [number, number][] = [[startX, startY]];
    const visited = new Set<number>();
    visited.add(targetIdx);

    while (queue.length > 0) {
      const [x, y] = queue.shift()!;
      const idx = y * width + x;
      pixels[idx] = fillColor;
      const neighbors: [number, number][] = [[x+1, y], [x-1, y], [x, y+1], [x, y-1]];
      for (const [nx, ny] of neighbors) {
        if (nx >= 0 && nx < width && ny >= 0 && ny < height) {
          const nIdx = ny * width + nx;
          if (!visited.has(nIdx) && colorsMatch(pixels[nIdx], targetColor)) {
            visited.add(nIdx);
            queue.push([nx, ny]);
          }
        }
      }
    }
    
    canvasData.value.layers[activeLayerIndex.value].pixels = pixels;
    saveHistory();
  };

  const resizeCanvas = (newWidth: number, newHeight: number) => {
    if (!canvasData.value) return;
    const oldWidth = canvasData.value.width;
    const oldHeight = canvasData.value.height;
    
    const newLayers = canvasData.value.layers.map(layer => {
      const newPixels = Array(newWidth * newHeight).fill({ r: 0, g: 0, b: 0, a: 0 });
      for (let y = 0; y < Math.min(oldHeight, newHeight); y++) {
        for (let x = 0; x < Math.min(oldWidth, newWidth); x++) {
          newPixels[y * newWidth + x] = layer.pixels[y * oldWidth + x];
        }
      }
      return { ...layer, pixels: newPixels };
    });

    canvasData.value = {
      ...canvasData.value,
      width: newWidth,
      height: newHeight,
      layers: newLayers
    };
    
    saveHistory();
  };

  const newCanvas = (width: number, height: number, pixelScale: number) => {
    const id = 'layer-1';
    canvasData.value = {
      width,
      height,
      pixelScale,
      layers: [
        {
          id,
          name: 'Layer 1',
          visible: true,
          locked: false,
          pixels: Array(width * height).fill({ r: 0, g: 0, b: 0, a: 0 })
        }
      ]
    };
    activeLayerId.value = id;
    selectionMask.value = Array(width * height).fill(false);
    floatingSelection.value = null;
    history.value = [];
    historyIndex.value = -1;
    zoom.value = 1.0;
    pan.value = { x: 0, y: 0 };
    isDirty.value = false;
    saveHistory();
    isDirty.value = false;
  };

  const addLayer = () => {
    if (!canvasData.value) return;
    const id = `layer-${Date.now()}`;
    const newLayer: Layer = {
      id,
      name: `Layer ${canvasData.value.layers.length + 1}`,
      visible: true,
      locked: false,
      pixels: Array(canvasData.value.width * canvasData.value.height).fill({ r: 0, g: 0, b: 0, a: 0 })
    };
    canvasData.value.layers.push(newLayer);
    activeLayerId.value = id;
    saveHistory();
  };

  const removeLayer = (id: string) => {
    if (!canvasData.value || canvasData.value.layers.length <= 1) return;
    const index = canvasData.value.layers.findIndex(l => l.id === id);
    if (index !== -1) {
      canvasData.value.layers.splice(index, 1);
      if (activeLayerId.value === id) {
        activeLayerId.value = canvasData.value.layers[Math.max(0, index - 1)].id;
      }
      saveHistory();
    }
  };

  const toggleLayerVisibility = (id: string) => {
    if (!canvasData.value) return;
    const layer = canvasData.value.layers.find(l => l.id === id);
    if (layer) {
      layer.visible = !layer.visible;
      saveHistory();
    }
  };

  const toggleLayerLock = (id: string) => {
    if (!canvasData.value) return;
    const layer = canvasData.value.layers.find(l => l.id === id);
    if (layer) {
      layer.locked = !layer.locked;
      saveHistory();
    }
  };

  const moveLayer = (fromIndex: number, toIndex: number) => {
    if (!canvasData.value || toIndex < 0 || toIndex >= canvasData.value.layers.length) return;
    const layers = [...canvasData.value.layers];
    const [movedLayer] = layers.splice(fromIndex, 1);
    layers.splice(toIndex, 0, movedLayer);
    canvasData.value.layers = layers;
    saveHistory();
  };

  const moveLayerUp = (id: string) => {
    if (!canvasData.value) return;
    const index = canvasData.value.layers.findIndex(l => l.id === id);
    if (index < canvasData.value.layers.length - 1) {
      moveLayer(index, index + 1);
    }
  };

  const moveLayerDown = (id: string) => {
    if (!canvasData.value) return;
    const index = canvasData.value.layers.findIndex(l => l.id === id);
    if (index > 0) {
      moveLayer(index, index - 1);
    }
  };

  const copySelection = () => {
    if (!canvasData.value || !activeLayer.value || selectionMask.value.length === 0) return;
    
    const width = canvasData.value.width;
    const height = canvasData.value.height;
    
    let minX = width, maxX = 0, minY = height, maxY = 0;
    let hasPixels = false;
    
    for (let i = 0; i < selectionMask.value.length; i++) {
      if (selectionMask.value[i]) {
        const x = i % width;
        const y = Math.floor(i / width);
        minX = Math.min(minX, x);
        maxX = Math.max(maxX, x);
        minY = Math.min(minY, y);
        maxY = Math.max(maxY, y);
        hasPixels = true;
      }
    }
    
    if (!hasPixels) return;
    
    const bw = maxX - minX + 1;
    const bh = maxY - minY + 1;
    const pixels: PixelColor[] = Array(bw * bh).fill({ r: 0, g: 0, b: 0, a: 0 });
    
    for (let y = 0; y < bh; y++) {
      for (let x = 0; x < bw; x++) {
        const canvasIdx = (minY + y) * width + (minX + x);
        if (selectionMask.value[canvasIdx]) {
          pixels[y * bw + x] = { ...activeLayer.value.pixels[canvasIdx] };
        }
      }
    }
    
    clipboard.value = { width: bw, height: bh, pixels };
  };

  const deleteSelectedPixels = () => {
    if (!canvasData.value || !activeLayer.value || activeLayer.value.locked || selectionMask.value.length === 0) return;
    
    const newPixels = [...activeLayer.value.pixels];
    let changed = false;

    for (let i = 0; i < selectionMask.value.length; i++) {
      if (selectionMask.value[i]) {
        if (newPixels[i].a !== 0) {
          newPixels[i] = { r: 0, g: 0, b: 0, a: 0 };
          changed = true;
        }
      }
    }

    if (changed) {
      canvasData.value.layers[activeLayerIndex.value].pixels = newPixels;
      saveHistory();
    }
  };

  const liftSelection = () => {
    if (!canvasData.value || !activeLayer.value || activeLayer.value.locked || selectionMask.value.length === 0) return;
    
    const width = canvasData.value.width;
    const height = canvasData.value.height;
    
    let minX = width, maxX = 0, minY = height, maxY = 0;
    let hasPixels = false;
    
    for (let i = 0; i < selectionMask.value.length; i++) {
      if (selectionMask.value[i]) {
        const x = i % width;
        const y = Math.floor(i / width);
        minX = Math.min(minX, x);
        maxX = Math.max(maxX, x);
        minY = Math.min(minY, y);
        maxY = Math.max(maxY, y);
        hasPixels = true;
      }
    }
    
    if (!hasPixels) return;
    
    const bw = maxX - minX + 1;
    const bh = maxY - minY + 1;
    const pixels: PixelColor[] = Array(bw * bh).fill({ r: 0, g: 0, b: 0, a: 0 });
    const newLayerPixels = [...activeLayer.value.pixels];
    
    for (let y = 0; y < bh; y++) {
      for (let x = 0; x < bw; x++) {
        const canvasIdx = (minY + y) * width + (minX + x);
        if (selectionMask.value[canvasIdx]) {
          pixels[y * bw + x] = { ...activeLayer.value.pixels[canvasIdx] };
          newLayerPixels[canvasIdx] = { r: 0, g: 0, b: 0, a: 0 };
        }
      }
    }
    
    canvasData.value.layers[activeLayerIndex.value].pixels = newLayerPixels;
    floatingSelection.value = {
      pixels,
      width: bw,
      height: bh,
      x: minX,
      y: minY,
      rotation: 0
    };
    
    // Clear mask after lifting, as the content is now in floating layer
    selectionMask.value = Array(width * height).fill(false);
    selectionRect.value = null;
  };

  const stampFloatingSelection = () => {
    if (!canvasData.value || !activeLayer.value || !floatingSelection.value || activeLayer.value.locked) return;
    
    const width = canvasData.value.width;
    const height = canvasData.value.height;
    const newPixels = [...activeLayer.value.pixels];
    const fs = floatingSelection.value;
    
    // Core Rotation Math: Nearest Neighbor Interpolation
    const angleRad = (fs.rotation * Math.PI) / 180;
    const cos = Math.cos(angleRad);
    const sin = Math.sin(angleRad);
    
    // Center of the floating box
    const centerX = fs.x + fs.width / 2;
    const centerY = fs.y + fs.height / 2;

    // We iterate over the potential bounding box of the rotated content
    // For simplicity and performance, we check pixels within a safe margin
    const margin = Math.max(fs.width, fs.height);
    const startX = Math.floor(centerX - margin);
    const endX = Math.ceil(centerX + margin);
    const startY = Math.floor(centerY - margin);
    const endY = Math.ceil(centerY + margin);

    for (let y = startY; y < endY; y++) {
      for (let x = startX; x < endX; x++) {
        if (x < 0 || x >= width || y < 0 || y >= height) continue;
        
        // Reverse transform: from canvas back to source floating pixels
        const relX = x - centerX;
        const relY = y - centerY;
        const srcRelX = relX * cos + relY * sin;
        const srcRelY = -relX * sin + relY * cos;
        
        const srcX = Math.round(srcRelX + fs.width / 2 - 0.5);
        const srcY = Math.round(srcRelY + fs.height / 2 - 0.5);

        if (srcX >= 0 && srcX < fs.width && srcY >= 0 && srcY < fs.height) {
          const srcIdx = srcY * fs.width + srcX;
          const p = fs.pixels[srcIdx];
          if (p.a > 0) {
            newPixels[y * width + x] = p;
          }
        }
      }
    }
    
    canvasData.value.layers[activeLayerIndex.value].pixels = newPixels;
    floatingSelection.value = null;
    saveHistory();
  };

  const cancelFloatingSelection = () => {
    // This is tricky: we cleared the layer pixels when lifting.
    // To cancel properly, we should really undo, but for now we just drop it.
    // Recommended UI: The "叉叉" button just clears the floating layer.
    floatingSelection.value = null;
  };

  const pasteSelection = (targetX: number, targetY: number) => {
    if (!canvasData.value || !clipboard.value || !activeLayer.value || activeLayer.value.locked) return;
    
    floatingSelection.value = {
      pixels: [...clipboard.value.pixels],
      width: clipboard.value.width,
      height: clipboard.value.height,
      x: targetX,
      y: targetY,
      rotation: 0
    };
  };

  const clearActiveLayerPixels = () => {
    if (!canvasData.value || activeLayerIndex.value === -1) return;
    const layer = canvasData.value.layers[activeLayerIndex.value];
    if (!layer || layer.locked) return;
    const newPixels = Array(canvasData.value.width * canvasData.value.height).fill({ r: 0, g: 0, b: 0, a: 0 });
    canvasData.value.layers[activeLayerIndex.value].pixels = newPixels;
    saveHistory();
  };

  const openFile = async () => {
    try {
      const res = await invoke<CanvasData>('open_file');
      if (res) {
        canvasData.value = res;
        activeLayerId.value = res.layers[res.layers.length - 1].id;
        selectionMask.value = Array(res.width * res.height).fill(false);
        floatingSelection.value = null;
        zoom.value = 1.0;
        pan.value = { x: 0, y: 0 };
        history.value = [];
        historyIndex.value = -1;
        isDirty.value = false;
        saveHistory();
        isDirty.value = false;
        return true;
      }
      return false;
    } catch (e) {
      console.error("Open error:", e);
      return false;
    }
  };

  const saveFile = async () => {
    if (!canvasData.value) return false;
    try {
      const res = await invoke<string>('save_file', { canvas: canvasData.value });
      if (res) {
        isDirty.value = false;
        return true;
      }
      return false;
    } catch (e) {
      console.error("Save error:", e);
      return false;
    }
  };

  const exportImage = async () => {
    if (!canvasData.value) return;
    try {
      await invoke('export_image', { canvas: canvasData.value });
    } catch (e) {
      console.error("Export error:", e);
    }
  };

  const importImage = async (width: number, height: number, pixelScale: number) => {
    try {
      const res = await invoke<CanvasData>('import_image', { 
        targetWidth: width, 
        targetHeight: height,
        pixelScale: pixelScale
      });
      if (res) {
        canvasData.value = res;
        activeLayerId.value = res.layers[0].id;
        selectionMask.value = Array(width * height).fill(false);
        floatingSelection.value = null;
        zoom.value = 1.0;
        pan.value = { x: 0, y: 0 };
        history.value = [];
        historyIndex.value = -1;
        isDirty.value = false;
        saveHistory();
        isDirty.value = false;
        return true;
      }
      return false;
    } catch (e) {
      console.error("Import error:", e);
      return false;
    }
  };

  const generatePixelArt = async (prompt: string, width: number, height: number, pixelScale: number, multiAngle: boolean = false) => {
    const engine = localStorage.getItem('pixel-drawer-default-engine') || 'pollinations';
    const apiKey = engine === 'huggingface' 
      ? localStorage.getItem('pixel-drawer-hf-api-key') || ''
      : localStorage.getItem('pixel-drawer-gemini-api-key') || '';
    
    if (engine !== 'pollinations' && !apiKey.trim()) {
      throw new Error(`The selected engine (${engine}) requires an API Key. Please configure it in Settings.`);
    }

    isGenerating.value = true;
    generationProgress.value = 0;
    
    try {
      const res = await invoke<CanvasData>('generate_pixel_art', {
        prompt,
        targetWidth: width,
        targetHeight: height,
        pixelScale: pixelScale,
        engine: engine,
        apiKey: apiKey,
        multiAngle: multiAngle
      });
      if (res) {
        if (canvasData.value && canvasData.value.width === res.width && canvasData.value.height === res.height) {
          canvasData.value.layers.push(...res.layers);
          activeLayerId.value = res.layers[res.layers.length - 1].id;
          saveHistory();
        } else {
          canvasData.value = res;
          activeLayerId.value = res.layers[0].id;
          selectionMask.value = Array(width * height).fill(false);
          floatingSelection.value = null;
          zoom.value = 1.0;
          pan.value = { x: 0, y: 0 };
          history.value = [];
          historyIndex.value = -1;
          isDirty.value = false;
          saveHistory();
        }
        isDirty.value = false;
        return true;
      }
      return false;
    } catch (e) {
      throw e;
    } finally {
      isGenerating.value = false;
      generationProgress.value = 0;
    }
  };

  const pickImageBase64 = async () => {
    try {
      return await invoke<string>('pick_image_base64');
    } catch (e) {
      console.error("Pick image error:", e);
      return null;
    }
  };

  const generate4WayFromImage = async (base64: string, direction: string, width: number, height: number, pixelScale: number) => {
    const engine = localStorage.getItem('pixel-drawer-default-engine') || 'pollinations';
    const apiKey = engine === 'huggingface' 
      ? localStorage.getItem('pixel-drawer-hf-api-key') || ''
      : localStorage.getItem('pixel-drawer-gemini-api-key') || '';
    
    if (engine !== 'pollinations' && !apiKey.trim()) {
      throw new Error(`The selected engine (${engine}) requires an API Key. Please configure it in Settings.`);
    }

    isGenerating.value = true;
    generationProgress.value = 0;
    
    try {
      const res = await invoke<CanvasData>('generate_4way_from_image', {
        base64Image: base64,
        currentDirection: direction,
        targetWidth: width,
        targetHeight: height,
        pixelScale: pixelScale,
        engine: engine,
        apiKey: apiKey
      });
      if (res) {
        if (canvasData.value && canvasData.value.width === res.width && canvasData.value.height === res.height) {
          canvasData.value.layers.push(...res.layers);
          activeLayerId.value = res.layers[res.layers.length - 1].id;
          saveHistory();
        } else {
          canvasData.value = res;
          activeLayerId.value = res.layers[0].id;
          selectionMask.value = Array(width * height).fill(false);
          floatingSelection.value = null;
          zoom.value = 1.0;
          pan.value = { x: 0, y: 0 };
          history.value = [];
          historyIndex.value = -1;
          isDirty.value = false;
          saveHistory();
        }
        isDirty.value = false;
        return true;
      }
      return false;
    } catch (e) {
      throw e;
    } finally {
      isGenerating.value = false;
      generationProgress.value = 0;
    }
  };

  const checkOS = async () => {
    try {
      isMacOS.value = await invoke('is_macos');
    } catch (e) {
      console.warn("Could not detect OS");
    }
  };

  return {
    canvasData,
    isDirty,
    activeLayerId,
    activeLayerIndex,
    activeLayer,
    selectionRect,
    selectionMask,
    floatingSelection,
    isMovingSelection,
    clipboard,
    currentColor,
    currentTool,
    zoom,
    pan,
    isMacOS,
    canUndo: () => historyIndex.value > 0,
    canRedo: () => historyIndex.value < history.value.length - 1,
    hexToRgba,
    openFile,
    importImage,
    pickImageBase64,
    generate4WayFromImage,
    saveFile,
    exportImage,
    checkOS,
    saveHistory,
    undo,
    redo,
    floodFill,
    resizeCanvas,
    newCanvas,
    addLayer,
    removeLayer,
    toggleLayerVisibility,
    toggleLayerLock,
    moveLayerUp,
    moveLayerDown,
    copySelection,
    pasteSelection,
    deleteSelectedPixels,
    liftSelection,
    stampFloatingSelection,
    cancelFloatingSelection,
    clearActiveLayer: clearActiveLayerPixels,
    isGenerating,
    generationProgress,
    generatePixelArt
  };
}
