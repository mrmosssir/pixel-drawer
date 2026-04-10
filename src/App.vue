<script setup lang="ts">
import { ref, onMounted, onUnmounted } from 'vue';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import { useEditor } from './composables/useEditor';
import TopBar from './components/TopBar.vue';
import Sidebar from './components/Sidebar.vue';
import CanvasArea from './components/CanvasArea.vue';
import ResizeModal from './components/ResizeModal.vue';
import ImportModal from './components/ImportModal.vue';

const {
  canvasData,
  activeLayerId,
  activeLayerIndex,
  activeLayer,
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
  addLayer,
  removeLayer,
  toggleLayerVisibility,
  toggleLayerLock,
  moveLayerUp,
  moveLayerDown,
  selectionRect,
  copySelection,
  pasteSelection,
  deleteSelectedPixels,
  flipSelection,
  rotateSelection,
  clearActiveLayer
} = useEditor();

const showResizeModal = ref(false);
const showImportModal = ref(false);

let unlistenOpen: UnlistenFn, unlistenSave: UnlistenFn, unlistenExport: UnlistenFn, unlistenResize: UnlistenFn, unlistenImport: UnlistenFn;

const onKeyDown = (e: KeyboardEvent) => {
  const isCtrl = e.metaKey || e.ctrlKey;
  if (isCtrl && e.key === 'z') {
    if (e.shiftKey) redo();
    else undo();
  }
  if (isCtrl && (e.key === 's' || e.key === 'S')) {
    e.preventDefault();
    saveFile();
  }
  if (isCtrl && (e.key === 'c' || e.key === 'C')) {
    copySelection();
  }
  if (isCtrl && (e.key === 'v' || e.key === 'V')) {
    const x = selectionRect.value?.x ?? 0;
    const y = selectionRect.value?.y ?? 0;
    pasteSelection(x, y);
  }
  if (e.key === 'Backspace' || e.key === 'Delete') {
    deleteSelectedPixels();
  }
  if (e.key === 'b') currentTool.value = 'brush';
  if (e.key === 'e') currentTool.value = 'eraser';
  if (e.key === 'g') currentTool.value = 'bucket';
  if (e.key === 'h') {
    if (currentTool.value === 'selection' && selectionRect.value) flipSelection('horizontal');
    else currentTool.value = 'hand';
  }
  if (e.key === 'm') currentTool.value = 'selection';
  if (e.key === 'v') {
    if (currentTool.value === 'selection' && selectionRect.value) flipSelection('vertical');
  }
  if (e.key === 'r') {
    if (currentTool.value === 'selection' && selectionRect.value) rotateSelection();
  }
  if (e.key === 'Escape') selectionRect.value = null;
};

const handleResize = (width: number, height: number) => {
  resizeCanvas(width, height);
  showResizeModal.value = false;
};

const handleImport = async (width: number, height: number) => {
  await importImage(width, height);
  showImportModal.value = false;
};

onMounted(async () => {
  await checkOS();
  saveHistory();

  // Listen for native macOS menu events
  unlistenOpen = await listen('menu-open', openFile);
  unlistenSave = await listen('menu-save', saveFile);
  unlistenExport = await listen('menu-export', exportImage);
  unlistenResize = await listen('menu-resize', () => {
    showResizeModal.value = true;
  });
  unlistenImport = await listen('menu-import', () => {
    showImportModal.value = true;
  });

  window.addEventListener('keydown', onKeyDown);
});

onUnmounted(() => {
  if (unlistenOpen) unlistenOpen();
  if (unlistenSave) unlistenSave();
  if (unlistenExport) unlistenExport();
  if (unlistenResize) unlistenResize();
  if (unlistenImport) unlistenImport();
});
</script>

<template>
  <div class="layout">
    <!-- Hide TopBar on macOS to use system menu -->
    <TopBar 
      v-if="!isMacOS"
      :onOpen="openFile" 
      :onSave="saveFile" 
      :onExport="exportImage"
      :onUndo="undo"
      :onRedo="redo"
      :onShowResize="() => showResizeModal = true"
      :onShowImport="() => showImportModal = true"
      :canUndo="canUndo()"
      :canRedo="canRedo()"
    />

    <div class="app-container" :class="{ 'no-top-bar': isMacOS }">
      <Sidebar 
        v-model:currentTool="currentTool"
        v-model:currentColor="currentColor"
        v-model:activeLayerId="activeLayerId"
        v-model:selectionRect="selectionRect"
        :zoom="zoom"
        :width="canvasData.width"
        :height="canvasData.height"
        :layers="canvasData.layers"
        :onAddLayer="addLayer"
        :onRemoveLayer="removeLayer"
        :onToggleVisibility="toggleLayerVisibility"
        :onToggleLock="toggleLayerLock"
        :onMoveUp="moveLayerUp"
        :onMoveDown="moveLayerDown"
        :onFlipSelection="flipSelection"
        :onRotateSelection="rotateSelection"
        :onClearLayer="clearActiveLayer"
      />

      <CanvasArea 
        v-model:canvasData="canvasData"
        v-model:pan="pan"
        v-model:zoom="zoom"
        v-model:selectionRect="selectionRect"
        :activeLayerId="activeLayerId"
        :currentTool="currentTool"
        :currentColor="currentColor"
        :onSaveHistory="saveHistory"
        :onFloodFill="floodFill"
        :onCopy="copySelection"
        :onPaste="pasteSelection"
        :onDelete="deleteSelectedPixels"
      />
    </div>

    <!-- Modals -->
    <ResizeModal 
      v-if="showResizeModal"
      :currentWidth="canvasData.width"
      :currentHeight="canvasData.height"
      @close="showResizeModal = false"
      @resize="handleResize"
    />

    <ImportModal 
      v-if="showImportModal"
      @close="showImportModal = false"
      @import="handleImport"
    />
  </div>
</template>

<style>
.layout {
  display: flex;
  flex-direction: column;
  height: 100vh;
  width: 100vw;
  background-color: #1e1e1e;
  user-select: none;
}
.app-container {
  display: flex;
  flex: 1;
  overflow: hidden;
}
/* Adjust layout when system menu is used */
.app-container.no-top-bar {
  height: 100vh;
}
</style>
