import { ref, computed } from 'vue';
import { invoke } from '@tauri-apps/api/core';
import type { CanvasData, PixelColor, Tool, Layer, SelectionRect, ClipboardData } from '../types';

export function useEditor() {
  const canvasData = ref<CanvasData | null>(null);
  const isDirty = ref(false);

  const activeLayerId = ref('');
  const selectionRect = ref<SelectionRect | null>(null);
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
        selectionRect: selectionRect.value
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
    isDirty.value = true;
  };

  const redo = () => {
    if (!canvasData.value || historyIndex.value >= history.value.length - 1) return;
    historyIndex.value++;
    const state = JSON.parse(history.value[historyIndex.value]);
    canvasData.value.layers = state.layers;
    activeLayerId.value = state.activeLayerId;
    selectionRect.value = state.selectionRect || null;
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
    history.value = [];
    historyIndex.value = -1;
    zoom.value = 1.0;
    pan.value = { x: 0, y: 0 };
    isDirty.value = false;
    saveHistory();
    isDirty.value = false; // Reset after initial saveHistory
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
    if (!canvasData.value || !selectionRect.value || !activeLayer.value) return;
    
    const { x, y, width, height } = selectionRect.value;
    const canvasW = canvasData.value.width;
    const pixels: PixelColor[] = [];
    
    for (let sy = y; sy < y + height; sy++) {
      for (let sx = x; sx < x + width; sx++) {
        if (sx >= 0 && sx < canvasW && sy >= 0 && sy < canvasData.value.height) {
          pixels.push({ ...activeLayer.value.pixels[sy * canvasW + sx] });
        } else {
          pixels.push({ r: 0, g: 0, b: 0, a: 0 });
        }
      }
    }
    
    clipboard.value = { width, height, pixels };
  };

  const deleteSelectedPixels = () => {
    if (!canvasData.value || !selectionRect.value || !activeLayer.value || activeLayer.value.locked) return;
    
    const { x, y, width, height } = selectionRect.value;
    const canvasW = canvasData.value.width;
    const canvasH = canvasData.value.height;
    const newPixels = [...activeLayer.value.pixels];
    let changed = false;

    for (let sy = y; sy < y + height; sy++) {
      for (let sx = x; sx < x + width; sx++) {
        if (sx >= 0 && sx < canvasW && sy >= 0 && sy < canvasH) {
          const idx = sy * canvasW + sx;
          if (newPixels[idx].a !== 0) {
            newPixels[idx] = { r: 0, g: 0, b: 0, a: 0 };
            changed = true;
          }
        }
      }
    }

    if (changed) {
      canvasData.value.layers[activeLayerIndex.value].pixels = newPixels;
      saveHistory();
    }
  };

  const pasteSelection = (targetX: number, targetY: number) => {
    if (!canvasData.value || !clipboard.value || !activeLayer.value || activeLayer.value.locked) return;
    
    const canvasW = canvasData.value.width;
    const canvasH = canvasData.value.height;
    const newPixels = [...activeLayer.value.pixels];
    
    for (let py = 0; py < clipboard.value.height; py++) {
      for (let px = 0; px < clipboard.value.width; px++) {
        const sx = targetX + px;
        const sy = targetY + py;
        if (sx >= 0 && sx < canvasW && sy >= 0 && sy < canvasH) {
          const clipIdx = py * clipboard.value.width + px;
          const canvasIdx = sy * canvasW + sx;
          const p = clipboard.value.pixels[clipIdx];
          if (p.a > 0) {
            newPixels[canvasIdx] = { ...p };
          }
        }
      }
    }
    
    canvasData.value.layers[activeLayerIndex.value].pixels = newPixels;
    selectionRect.value = {
      x: targetX,
      y: targetY,
      width: clipboard.value.width,
      height: clipboard.value.height
    };
    saveHistory();
  };

  const clearActiveLayer = () => {
    if (!canvasData.value || activeLayerIndex.value === -1) return;
    const layer = canvasData.value.layers[activeLayerIndex.value];
    if (!layer || layer.locked) return;
    
    const newPixels = Array(canvasData.value.width * canvasData.value.height).fill({ r: 0, g: 0, b: 0, a: 0 });
    canvasData.value.layers[activeLayerIndex.value].pixels = newPixels;
    saveHistory();
  };

  const flipSelection = (direction: 'horizontal' | 'vertical') => {
    if (!canvasData.value || !selectionRect.value || !activeLayer.value || activeLayer.value.locked) return;
    
    const { x, y, width, height } = selectionRect.value;
    const canvasW = canvasData.value.width;
    const newPixels = [...activeLayer.value.pixels];
    
    const extracted: PixelColor[] = [];
    for (let py = 0; py < height; py++) {
      for (let px = 0; px < width; px++) {
        extracted.push({ ...activeLayer.value.pixels[(y + py) * canvasW + (x + px)] });
      }
    }

    const flipped: PixelColor[] = Array(width * height);
    for (let py = 0; py < height; py++) {
      for (let px = 0; px < width; px++) {
        const targetX = direction === 'horizontal' ? (width - 1 - px) : px;
        const targetY = direction === 'vertical' ? (height - 1 - py) : py;
        flipped[targetY * width + targetX] = extracted[py * width + px];
      }
    }

    for (let py = 0; py < height; py++) {
      for (let px = 0; px < width; px++) {
        newPixels[(y + py) * canvasW + (x + px)] = flipped[py * width + px];
      }
    }

    canvasData.value.layers[activeLayerIndex.value].pixels = newPixels;
    saveHistory();
  };

  const rotateSelection = () => {
    if (!canvasData.value || !selectionRect.value || !activeLayer.value || activeLayer.value.locked) return;
    
    const { x, y, width, height } = selectionRect.value;
    const canvasW = canvasData.value.width;
    const newPixels = [...activeLayer.value.pixels];

    const extracted: PixelColor[] = [];
    for (let py = 0; py < height; py++) {
      for (let px = 0; px < width; px++) {
        extracted.push({ ...activeLayer.value.pixels[(y + py) * canvasW + (x + px)] });
      }
    }

    for (let py = 0; py < height; py++) {
      for (let px = 0; px < width; px++) {
        newPixels[(y + py) * canvasW + (x + px)] = { r: 0, g: 0, b: 0, a: 0 };
      }
    }

    const newW = height;
    const newH = width;
    const rotated: PixelColor[] = Array(newW * newH);
    for (let py = 0; py < height; py++) {
      for (let px = 0; px < width; px++) {
        const tx = (height - 1 - py);
        const ty = px;
        rotated[ty * newW + tx] = extracted[py * width + px];
      }
    }

    for (let py = 0; py < newH; py++) {
      for (let px = 0; px < newW; px++) {
        const tx = x + px;
        const ty = y + py;
        if (tx >= 0 && tx < canvasW && ty >= 0 && ty < canvasData.value.height) {
          newPixels[ty * canvasW + tx] = rotated[py * newW + px];
        }
      }
    }

    canvasData.value.layers[activeLayerIndex.value].pixels = newPixels;
    selectionRect.value = { x, y, width: newW, height: newH };
    saveHistory();
  };

  const openFile = async () => {
    try {
      const res = await invoke<CanvasData>('open_file');
      if (res) {
        canvasData.value = res;
        activeLayerId.value = res.layers[res.layers.length - 1].id;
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
    isGenerating.value = true;
    generationProgress.value = 0;
    
    const engine = localStorage.getItem('pixel-drawer-default-engine') || 'gemini';
    const apiKey = engine === 'huggingface' 
      ? localStorage.getItem('pixel-drawer-hf-api-key') || ''
      : localStorage.getItem('pixel-drawer-gemini-api-key') || '';
    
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
          // If dimensions match, append layers to existing canvas (acts like "pasting" into the board)
          canvasData.value.layers.push(...res.layers);
          activeLayerId.value = res.layers[res.layers.length - 1].id;
          saveHistory();
        } else {
          // Otherwise, replace the whole canvas
          canvasData.value = res;
          activeLayerId.value = res.layers[0].id;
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

  const pickImageBase64 = async () => {
    try {
      return await invoke<string>('pick_image_base64');
    } catch (e) {
      console.error("Pick image error:", e);
      return null;
    }
  };

  const generate8WayFromImage = async (base64: string, direction: string, width: number, height: number, pixelScale: number) => {
    isGenerating.value = true;
    generationProgress.value = 0;
    
    const engine = localStorage.getItem('pixel-drawer-default-engine') || 'gemini';
    const apiKey = engine === 'huggingface' 
      ? localStorage.getItem('pixel-drawer-hf-api-key') || ''
      : localStorage.getItem('pixel-drawer-gemini-api-key') || '';
    
    try {
      const res = await invoke<CanvasData>('generate_8way_from_image', {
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
          // If dimensions match, append layers (like "pasting" the character turnaround into current project)
          canvasData.value.layers.push(...res.layers);
          activeLayerId.value = res.layers[res.layers.length - 1].id;
          saveHistory();
        } else {
          canvasData.value = res;
          activeLayerId.value = res.layers[0].id;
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

  return {
    canvasData,
    isDirty,
    activeLayerId,
    activeLayerIndex,
    activeLayer,
    selectionRect,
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
    generate8WayFromImage,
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
    flipSelection,
    rotateSelection,
    clearActiveLayer,
    isGenerating,
    generationProgress,
    generatePixelArt
  };
}
