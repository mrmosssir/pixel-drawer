import { defineStore } from 'pinia';
import { ref } from 'vue';
import { invoke } from '@tauri-apps/api/core';
import { open, save } from '@tauri-apps/plugin-dialog';
import { CanvasEngine } from '../engine/CanvasEngine';
import { hexToRgba, type Point } from '../engine/pixelUtils';
import type { LayerMeta, ProjectPayload, RawSpriteView, StylePreset } from '../types';
import { useToolStore } from './toolStore';
import { useUiStore } from './uiStore';

// Keep CanvasEngine completely outside Vue's reactive Proxy system for max performance
const engine = new CanvasEngine();

export const useProjectStore = defineStore('project', () => {
  const hasCanvas = ref(false);
  const width = ref(0);
  const height = ref(0);
  const pixelScale = ref(10);
  const layersMeta = ref<LayerMeta[]>([]);
  const activeLayerId = ref('');
  const currentFilePath = ref<string | null>(null);
  const isDirty = ref(false);
  const canUndo = ref(false);
  const canRedo = ref(false);
  const hasSelection = ref(false);
  const hasFloatingSelection = ref(false);
  const renderVersion = ref(0);

  const syncMeta = () => {
    hasCanvas.value = engine.hasCanvas;
    width.value = engine.width;
    height.value = engine.height;
    pixelScale.value = engine.pixelScale;
    layersMeta.value = engine.getLayersMeta();
    activeLayerId.value = engine.activeLayerId;
    canUndo.value = engine.canUndo;
    canRedo.value = engine.canRedo;
    hasSelection.value = engine.hasSelection();
    hasFloatingSelection.value = engine.floatingSelection !== null;
  };

  const bumpRender = () => {
    renderVersion.value++;
  };

  const getEngine = () => engine;

  // --- Project Lifecycle ---

  const newCanvas = (w: number, h: number, scale: number) => {
    const toolStore = useToolStore();
    engine.initNew(w, h, scale);
    currentFilePath.value = null;
    isDirty.value = false;
    toolStore.resetView();
    syncMeta();
    bumpRender();
  };

  const resizeCanvas = (newWidth: number, newHeight: number) => {
    if (!engine.hasCanvas) return;
    engine.resizeCanvas(newWidth, newHeight);
    isDirty.value = true;
    syncMeta();
    bumpRender();
  };

  // --- History ---

  const undo = () => {
    if (engine.undo()) {
      isDirty.value = true;
      syncMeta();
      bumpRender();
    }
  };

  const redo = () => {
    if (engine.redo()) {
      isDirty.value = true;
      syncMeta();
      bumpRender();
    }
  };

  // --- Drawing Helpers (called by CanvasArea) ---

  const commitStroke = () => {
    if (engine.commitStroke()) {
      isDirty.value = true;
      syncMeta();
      bumpRender();
    }
  };

  const floodFill = (gx: number, gy: number) => {
    const toolStore = useToolStore();
    if (engine.floodFill(gx, gy, hexToRgba(toolStore.currentColor))) {
      isDirty.value = true;
      syncMeta();
      bumpRender();
    }
  };

  const drawShape = (pixels: Point[]) => {
    const toolStore = useToolStore();
    if (engine.drawShapePixels(pixels, hexToRgba(toolStore.currentColor))) {
      isDirty.value = true;
      syncMeta();
      bumpRender();
    }
  };

  const pickColorAt = (gx: number, gy: number) => {
    const picked = engine.pickColor(gx, gy);
    if (picked) {
      useToolStore().setColor(picked);
    }
  };

  // --- Layer Management ---

  const setActiveLayer = (id: string) => {
    engine.activeLayerId = id;
    syncMeta();
  };

  const addLayer = () => {
    if (!engine.hasCanvas) return;
    engine.addLayer();
    isDirty.value = true;
    syncMeta();
    bumpRender();
  };

  const removeLayer = (id: string) => {
    if (engine.removeLayer(id)) {
      isDirty.value = true;
      syncMeta();
      bumpRender();
    }
  };

  const duplicateLayer = (id: string) => {
    if (engine.duplicateLayer(id)) {
      isDirty.value = true;
      syncMeta();
      bumpRender();
    }
  };

  const toggleLayerVisibility = (id: string) => {
    engine.toggleLayerVisibility(id);
    isDirty.value = true;
    syncMeta();
    bumpRender();
  };

  const toggleLayerLock = (id: string) => {
    engine.toggleLayerLock(id);
    isDirty.value = true;
    syncMeta();
  };

  const renameLayer = (id: string, name: string) => {
    engine.renameLayer(id, name);
    isDirty.value = true;
    syncMeta();
  };

  const setLayerOpacity = (id: string, opacity: number) => {
    engine.setLayerOpacity(id, opacity);
    isDirty.value = true;
    syncMeta();
    bumpRender();
  };

  const moveLayerUp = (id: string) => {
    if (engine.moveLayer(id, 1)) {
      isDirty.value = true;
      syncMeta();
      bumpRender();
    }
  };

  const moveLayerDown = (id: string) => {
    if (engine.moveLayer(id, -1)) {
      isDirty.value = true;
      syncMeta();
      bumpRender();
    }
  };

  const clearActiveLayer = () => {
    if (engine.clearActiveLayer()) {
      isDirty.value = true;
      syncMeta();
      bumpRender();
    }
  };

  // --- Selection & Floating Layer ---

  const clearSelection = () => {
    engine.clearSelection();
    syncMeta();
    bumpRender();
  };

  const copySelection = () => {
    engine.copySelection();
  };

  const pasteSelection = () => {
    const x = engine.selectionRect?.x;
    const y = engine.selectionRect?.y;
    if (engine.pasteSelection(x, y)) {
      syncMeta();
      bumpRender();
    }
  };

  const deleteSelectedPixels = () => {
    if (engine.deleteSelectedPixels()) {
      isDirty.value = true;
      syncMeta();
      bumpRender();
    }
  };

  const liftSelection = () => {
    if (engine.liftSelection()) {
      syncMeta();
      bumpRender();
    }
  };

  const stampFloatingSelection = () => {
    if (engine.stampFloatingSelection()) {
      isDirty.value = true;
      syncMeta();
      bumpRender();
    }
  };

  const cancelFloatingSelection = () => {
    if (engine.cancelFloatingSelection()) {
      syncMeta();
      bumpRender();
    }
  };

  const flipSelection = (dir: 'horizontal' | 'vertical') => {
    if (engine.flipSelection(dir)) {
      syncMeta();
      bumpRender();
    }
  };

  const rotateSelection90 = () => {
    if (engine.rotateSelection90()) {
      syncMeta();
      bumpRender();
    }
  };

  // --- File I/O ---

  const openFile = async (): Promise<boolean> => {
    const selected = await open({
      multiple: false,
      filters: [{ name: 'Pixel Drawer Project', extensions: ['pdr'] }],
    });
    if (!selected || typeof selected !== 'string') return false;

    const payload = await invoke<ProjectPayload>('read_project_file', { path: selected });
    engine.loadFromPayload(payload);
    currentFilePath.value = selected;
    isDirty.value = false;
    useToolStore().resetView();
    syncMeta();
    bumpRender();
    return true;
  };

  const saveFileAs = async (): Promise<boolean> => {
    if (!engine.hasCanvas) return false;
    const targetPath = await save({
      filters: [{ name: 'Pixel Drawer Project', extensions: ['pdr'] }],
      defaultPath: currentFilePath.value ?? 'untitled.pdr',
    });
    if (!targetPath) return false;

    await invoke<string>('write_project_file', {
      path: targetPath,
      project: engine.toPayload(),
    });
    currentFilePath.value = targetPath;
    isDirty.value = false;
    return true;
  };

  const saveFile = async (): Promise<boolean> => {
    if (!engine.hasCanvas) return false;
    if (!currentFilePath.value) {
      return saveFileAs();
    }
    await invoke<string>('write_project_file', {
      path: currentFilePath.value,
      project: engine.toPayload(),
    });
    isDirty.value = false;
    return true;
  };

  const exportPng = async (scale: number): Promise<boolean> => {
    if (!engine.hasCanvas) return false;
    const targetPath = await save({
      filters: [{ name: 'PNG Image', extensions: ['png'] }],
      defaultPath: 'export.png',
    });
    if (!targetPath) return false;

    await invoke<string>('export_png', {
      path: targetPath,
      project: engine.toPayload(),
      scale,
    });
    return true;
  };

  const pickImageFile = async (): Promise<{ path: string; base64: string } | null> => {
    const selected = await open({
      multiple: false,
      filters: [{ name: 'Images', extensions: ['png', 'jpg', 'jpeg', 'webp'] }],
    });
    if (!selected || typeof selected !== 'string') return null;

    const base64 = await invoke<string>('read_image_base64', { path: selected });
    return { path: selected, base64 };
  };

  const importImageFromPath = async (
    path: string,
    targetWidth: number,
    targetHeight: number,
    scale: number,
  ): Promise<boolean> => {
    const payload = await invoke<ProjectPayload>('import_image_file', {
      path,
      targetWidth,
      targetHeight,
      pixelScale: scale,
    });
    engine.loadFromPayload(payload);
    currentFilePath.value = null;
    isDirty.value = true;
    useToolStore().resetView();
    syncMeta();
    bumpRender();
    return true;
  };

  // --- AI Pipeline (Hugging Face Qwen via HF Router + Post-Process Studio) ---

  const getHfConfig = () => {
    const apiKey = (localStorage.getItem('pixel-drawer-hf-api-key') || '').trim();
    const t2iModel =
      (localStorage.getItem('pixel-drawer-hf-t2i-model') || '').trim() || 'fal-ai/qwen-image-2512';
    const editModel =
      (localStorage.getItem('pixel-drawer-hf-edit-model') || '').trim() ||
      'fal-ai/qwen-image-edit-2511';

    if (!apiKey) {
      throw new Error('Hugging Face Access Token is required. Please configure it in Settings.');
    }
    return { apiKey, t2iModel, editModel };
  };

  const generateRawSpritesFromText = async (
    prompt: string,
    stylePreset: StylePreset,
    multiAngle: boolean,
  ): Promise<RawSpriteView[]> => {
    const uiStore = useUiStore();
    const { apiKey, t2iModel, editModel } = getHfConfig();

    uiStore.isGenerating = true;
    uiStore.generationProgress = 5;
    uiStore.generationStatus = 'Connecting to Hugging Face Router...';
    try {
      return await invoke<RawSpriteView[]>('ai_generate_raw_sprites', {
        prompt,
        stylePreset,
        multiAngle,
        apiKey,
        t2iModel,
        editModel,
      });
    } finally {
      uiStore.isGenerating = false;
      uiStore.generationProgress = 0;
      uiStore.generationStatus = '';
    }
  };

  const generateRaw4WayFromImage = async (
    base64Image: string,
    currentDirection: string,
    stylePreset: StylePreset,
  ): Promise<RawSpriteView[]> => {
    const uiStore = useUiStore();
    const { apiKey, editModel } = getHfConfig();

    uiStore.isGenerating = true;
    uiStore.generationProgress = 5;
    uiStore.generationStatus = 'Connecting to Hugging Face Router...';
    try {
      return await invoke<RawSpriteView[]>('ai_generate_4way_from_image', {
        base64Image,
        currentDirection,
        stylePreset,
        apiKey,
        editModel,
      });
    } finally {
      uiStore.isGenerating = false;
      uiStore.generationProgress = 0;
      uiStore.generationStatus = '';
    }
  };

  const applyProcessedPayload = (payload: ProjectPayload) => {
    if (engine.hasCanvas && engine.width === payload.width && engine.height === payload.height) {
      engine.appendLayersFromPayload(payload);
    } else {
      engine.loadFromPayload(payload);
      currentFilePath.value = null;
      useToolStore().resetView();
    }
    isDirty.value = true;
    syncMeta();
    bumpRender();
  };

  return {
    hasCanvas,
    width,
    height,
    pixelScale,
    layersMeta,
    activeLayerId,
    currentFilePath,
    isDirty,
    canUndo,
    canRedo,
    hasSelection,
    hasFloatingSelection,
    renderVersion,
    getEngine,
    syncMeta,
    bumpRender,
    newCanvas,
    resizeCanvas,
    undo,
    redo,
    commitStroke,
    floodFill,
    drawShape,
    pickColorAt,
    setActiveLayer,
    addLayer,
    removeLayer,
    duplicateLayer,
    toggleLayerVisibility,
    toggleLayerLock,
    renameLayer,
    setLayerOpacity,
    moveLayerUp,
    moveLayerDown,
    clearActiveLayer,
    clearSelection,
    copySelection,
    pasteSelection,
    deleteSelectedPixels,
    liftSelection,
    stampFloatingSelection,
    cancelFloatingSelection,
    flipSelection,
    rotateSelection90,
    openFile,
    saveFile,
    saveFileAs,
    exportPng,
    pickImageFile,
    importImageFromPath,
    generateRawSpritesFromText,
    generateRaw4WayFromImage,
    applyProcessedPayload,
  };
});
