<script setup lang="ts">
import { ref, onMounted, onUnmounted } from 'vue';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import { ask, message } from '@tauri-apps/plugin-dialog';
import { invoke } from '@tauri-apps/api/core';
import { useEditor } from './composables/useEditor';
import TopBar from './components/TopBar.vue';
import Sidebar from './components/Sidebar.vue';
import CanvasArea from './components/CanvasArea.vue';
import ResizeModal from './components/ResizeModal.vue';
import ImportModal from './components/ImportModal.vue';
import NewFileModal from './components/NewFileModal.vue';
import TextToPixelModal from './components/TextToPixelModal.vue';
import SettingsModal from './components/SettingsModal.vue';

console.log("[App] Script Setup start");

const {
  canvasData,
  isDirty,
  activeLayerId,
  currentColor,
  currentTool,
  zoom,
  pan,
  isMacOS,
  canUndo,
  canRedo,
  openFile,
  importImage,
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
  selectionRect,
  selectionMask,
  floatingSelection,
  isMovingSelection,
  copySelection,
  pasteSelection,
  deleteSelectedPixels,
  liftSelection,
  stampFloatingSelection,
  cancelFloatingSelection,
  clearSelection,
  clearActiveLayer,
  isGenerating,
  generationProgress,
  generatePixelArt,
  pickImageBase64,
  generate4WayFromImage
} = useEditor();

const showResizeModal = ref(false);
const showImportModal = ref(false);
const showNewFileModal = ref(false);
const showTextToPixelModal = ref(false);
const showSettingsModal = ref(false);
const rawImagePreview = ref<string | null>(null);

let unlistenNew: UnlistenFn, unlistenOpen: UnlistenFn, unlistenSave: UnlistenFn, unlistenExport: UnlistenFn, unlistenResize: UnlistenFn, unlistenImport: UnlistenFn, unlistenTextToPixel: UnlistenFn, unlistenSettings: UnlistenFn, unlistenProgress: UnlistenFn, unlistenRawPreview: UnlistenFn;

const safeProceed = async (): Promise<boolean> => {
  if (!canvasData.value || !isDirty.value) return true;
  try {
    return await ask("目前的檔案尚未儲存，繼續操作將會遺失所有未儲存的變更。確定要繼續嗎？", { 
      title: "Pixel Drawer", kind: "warning", okLabel: "確定 (Discard)", cancelLabel: "取消" 
    });
  } catch (e) {
    return window.confirm("目前的檔案尚未儲存，確定要放棄變更嗎？");
  }
};

const handleNewMenu = async () => { if (await safeProceed()) showNewFileModal.value = true; };
const handleImportMenu = async () => { if (await safeProceed()) { rawImagePreview.value = null; showImportModal.value = true; } };
const handleOpenMenu = async () => { if (await safeProceed()) await openFile(); };
const handleTextToPixelMenu = async () => { if (await safeProceed()) { rawImagePreview.value = null; showTextToPixelModal.value = true; } };

const handleNewCanvas = (width: number, height: number, pixelScale: number) => {
  newCanvas(width, height, pixelScale);
  showNewFileModal.value = false;
};

const handleImport = async (width: number, height: number, pixelScale: number) => {
  const success = await importImage(width, height, pixelScale);
  if (success) showImportModal.value = false;
};

const handleGenerate4Way = async (base64: string, direction: string, width: number, height: number, pixelScale: number) => {
  try {
    const success = await generate4WayFromImage(base64, direction, width, height, pixelScale);
    if (success) showImportModal.value = false;
  } catch (err: any) {
    await message(`AI 4-Way 生成失敗: ${err}`, { title: "Error", kind: "error" });
  }
};

const handleTextToPixelGenerate = async (prompt: string, width: number, height: number, pixelScale: number, multiAngle: boolean) => {
  try {
    const success = await generatePixelArt(prompt, width, height, pixelScale, multiAngle);
    if (success) showTextToPixelModal.value = false;
  } catch (err: any) {
    await message(`AI 生成失敗: ${err}`, { title: "Error", kind: "error" });
  }
};


const onKeyDown = (e: KeyboardEvent) => {
  const isCtrl = e.metaKey || e.ctrlKey;
  if (isCtrl && e.key === 'n') { e.preventDefault(); handleNewMenu(); }
  if (isCtrl && e.key === 'o') { e.preventDefault(); handleOpenMenu(); }
  if (isCtrl && e.shiftKey && (e.key === 't' || e.key === 'T')) { e.preventDefault(); handleTextToPixelMenu(); }
  if (!canvasData.value) return;
  if (isCtrl && e.key === 'z') { e.preventDefault(); if (e.shiftKey) redo(); else undo(); }
  if (isCtrl && (e.key === 's' || e.key === 'S')) { e.preventDefault(); saveFile(); }
  if (isCtrl && (e.key === 'e' || e.key === 'E')) { e.preventDefault(); exportImage(); }
  if (isCtrl && (e.key === 'c' || e.key === 'C')) copySelection();
  if (isCtrl && (e.key === 'v' || e.key === 'V')) {
    const x = selectionRect.value?.x ?? 0;
    const y = selectionRect.value?.y ?? 0;
    pasteSelection(x, y);
  }
  if (e.key === 'Backspace' || e.key === 'Delete') deleteSelectedPixels();
  if (e.key === 'b') currentTool.value = 'brush';
  if (e.key === 'e') currentTool.value = 'eraser';
  if (e.key === 'g') currentTool.value = 'bucket';
  if (e.key === 'h') { if (currentTool.value === 'selection' && selectionRect.value) flipSelection('horizontal'); else currentTool.value = 'hand'; }
  if (e.key === 'm') currentTool.value = 'selection';
  if (e.key === 'v') { if (currentTool.value === 'selection' && selectionRect.value) flipSelection('vertical'); }
  if (e.key === 'r') { if (currentTool.value === 'selection' && selectionRect.value) rotateSelection(); }
  if (e.key === 'Escape') selectionRect.value = null;
};

onMounted(async () => {
  await checkOS();
  unlistenNew = await listen('menu-new', handleNewMenu);
  unlistenOpen = await listen('menu-open', handleOpenMenu);
  unlistenSave = await listen('menu-save', saveFile);
  unlistenExport = await listen('menu-export', exportImage);
  unlistenResize = await listen('menu-resize', () => { if (canvasData.value) showResizeModal.value = true; });
  unlistenImport = await listen('menu-import', handleImportMenu);
  unlistenTextToPixel = await listen('menu-text-to-pixel', handleTextToPixelMenu);
  unlistenSettings = await listen('menu-models', () => showSettingsModal.value = true);
  unlistenProgress = await listen<number>('generation-progress', (e) => { generationProgress.value = e.payload; });
  unlistenRawPreview = await listen<string>('raw-image-preview', (e) => { rawImagePreview.value = e.payload; });
  window.addEventListener('keydown', onKeyDown);
});

onUnmounted(() => {
  [unlistenNew, unlistenOpen, unlistenSave, unlistenExport, unlistenResize, unlistenImport, unlistenTextToPixel, unlistenSettings, unlistenProgress, unlistenRawPreview].forEach(u => u && u());
  window.removeEventListener('keydown', onKeyDown);
});
</script>

<template>
  <div class="layout">
    <TopBar
      v-if="!isMacOS" :onOpen="handleOpenMenu" :onSave="saveFile" :onExport="exportImage" :onUndo="undo" :onRedo="redo"
      :onShowResize="() => { if (canvasData) showResizeModal = true; }" :onShowImport="handleImportMenu"
      :onShowNew="handleNewMenu" :onShowTextToPixel="handleTextToPixelMenu" :onShowSettings="() => showSettingsModal = true"
      :canUndo="canUndo()" :canRedo="canRedo()" :hasCanvas="!!canvasData"
    />

    <div class="app-container" :class="{ 'no-top-bar': isMacOS }">
      <Sidebar 
        v-model:currentTool="currentTool" v-model:currentColor="currentColor" v-model:activeLayerId="activeLayerId" v-model:selectionRect="selectionRect"
        :zoom="zoom" :width="canvasData?.width ?? 0" :height="canvasData?.height ?? 0" :layers="canvasData?.layers ?? []"
        :onAddLayer="addLayer" :onRemoveLayer="removeLayer" :onToggleVisibility="toggleLayerVisibility" :onToggleLock="toggleLayerLock"
        :onMoveUp="moveLayerUp" :onMoveDown="moveLayerDown" :onFlipSelection="flipSelection" :onRotateSelection="rotateSelection"
        :onClearLayer="clearActiveLayer" :onStampFloatingSelection="stampFloatingSelection" :onCancelFloatingSelection="cancelFloatingSelection"
        :floatingSelection="floatingSelection" :disabled="!canvasData"
      />
      <CanvasArea 
        v-if="canvasData" 
        v-model:canvasData="canvasData" 
        v-model:pan="pan" 
        v-model:zoom="zoom" 
        v-model:selectionRect="selectionRect"
        v-model:selectionMask="selectionMask"
        v-model:floatingSelection="floatingSelection"
        v-model:isMovingSelection="isMovingSelection"
        :activeLayerId="activeLayerId" 
        :currentTool="currentTool" 
        :currentColor="currentColor" 
        :onSaveHistory="saveHistory"
        :onFloodFill="floodFill" 
        :onCopy="copySelection" 
        :onPaste="pasteSelection" 
        :onDelete="deleteSelectedPixels"
        :onLiftSelection="liftSelection"
        :onStampFloatingSelection="stampFloatingSelection"
        :onClearSelection="clearSelection"
      />
      <div v-else class="empty-canvas-placeholder"></div>

      <!-- Raw AI Preview Sidebar (Debug) -->
      <div v-if="rawImagePreview" class="raw-preview-sidebar">
        <div class="sidebar-header">
          <span>Raw AI Output</span>
          <button @click="rawImagePreview = null">×</button>
        </div>
        <div class="sidebar-content">
          <img :src="'data:image/png;base64,' + rawImagePreview" alt="Raw AI Output" />
          <p class="debug-hint">This is the grid AI actually generated before slicing.</p>
        </div>
      </div>
    </div>
    <NewFileModal v-if="showNewFileModal" @close="showNewFileModal = false" @create="handleNewCanvas" />
    <ResizeModal v-if="showResizeModal && canvasData" :currentWidth="canvasData.width" :currentHeight="canvasData.height" @close="showResizeModal = false" @resize="resizeCanvas" />
    <ImportModal 
      v-if="showImportModal" 
      :isGenerating="isGenerating" 
      :progress="generationProgress"
      :rawPreview="rawImagePreview"
      :onPickImage="pickImageBase64"
      @close="showImportModal = false" 
      @import="handleImport" 
      @generate4Way="handleGenerate4Way"
    />
    <TextToPixelModal
      v-if="showTextToPixelModal" :isGenerating="isGenerating" :progress="generationProgress"
      :rawPreview="rawImagePreview"
      @close="showTextToPixelModal = false" @generate="handleTextToPixelGenerate"
    />
    <SettingsModal v-if="showSettingsModal" @close="showSettingsModal = false" />

  </div>
</template>

<style>
.layout { display: flex; flex-direction: column; height: 100vh; width: 100vw; background-color: #1e1e1e; user-select: none; }
.app-container { display: flex; flex: 1; overflow: hidden; }
.app-container.no-top-bar { height: 100vh; }
.empty-canvas-placeholder { flex: 1; background-color: #1a1a1a; }

/* Raw Preview Sidebar Styles */
.raw-preview-sidebar {
  width: 280px;
  background: #252525;
  border-left: 1px solid #333;
  display: flex;
  flex-direction: column;
  box-shadow: -5px 0 15px rgba(0,0,0,0.3);
  z-index: 100;
}
.sidebar-header {
  padding: 12px 16px;
  background: #2a2a2a;
  border-bottom: 1px solid #333;
  display: flex;
  justify-content: space-between;
  align-items: center;
}
.sidebar-header span { font-size: 12px; font-weight: bold; color: #007aff; text-transform: uppercase; letter-spacing: 1px; }
.sidebar-header button { background: none; border: none; color: #888; font-size: 20px; cursor: pointer; padding: 0; line-height: 1; }
.sidebar-header button:hover { color: white; }

.sidebar-content { padding: 16px; flex: 1; overflow-y: auto; }
.sidebar-content img { width: 100%; border: 1px solid #444; border-radius: 4px; background: #111; }
.debug-hint { font-size: 11px; color: #666; margin-top: 12px; line-height: 1.4; font-style: italic; }
</style>
