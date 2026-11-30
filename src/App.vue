<script setup lang="ts">
import { onMounted, onUnmounted } from 'vue';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import { ask, message } from '@tauri-apps/plugin-dialog';
import { useProjectStore } from './stores/projectStore';
import { useToolStore } from './stores/toolStore';
import { useUiStore } from './stores/uiStore';
import type { AiProgressEvent, ProjectPayload, StylePreset } from './types';
import TopBar from './components/TopBar.vue';
import Sidebar from './components/Sidebar.vue';
import CanvasArea from './components/CanvasArea.vue';
import WelcomeScreen from './components/WelcomeScreen.vue';
import NewFileModal from './components/NewFileModal.vue';
import ResizeModal from './components/ResizeModal.vue';
import ExportModal from './components/ExportModal.vue';
import ImportModal from './components/ImportModal.vue';
import TextToPixelModal from './components/TextToPixelModal.vue';
import SettingsModal from './components/SettingsModal.vue';
import AiPostProcessModal from './components/AiPostProcessModal.vue';

const project = useProjectStore();
const tool = useToolStore();
const ui = useUiStore();

const unlisteners: UnlistenFn[] = [];

const safeProceed = async (): Promise<boolean> => {
  if (!project.hasCanvas || !project.isDirty) return true;
  try {
    return await ask('目前的檔案尚未儲存，繼續操作將會遺失未儲存的變更。確定要繼續嗎？', {
      title: 'Pixel Drawer',
      kind: 'warning',
      okLabel: '放棄變更',
      cancelLabel: '取消',
    });
  } catch {
    return window.confirm('目前的檔案尚未儲存，確定要放棄變更嗎？');
  }
};

const handleNewMenu = async () => {
  if (await safeProceed()) ui.showNewFileModal = true;
};

const handleOpenMenu = async () => {
  if (!(await safeProceed())) return;
  try {
    await project.openFile();
  } catch (err) {
    await message(`開啟檔案失敗: ${err}`, { title: 'Error', kind: 'error' });
  }
};

const handleSave = async () => {
  try {
    await project.saveFile();
  } catch (err) {
    await message(`儲存失敗: ${err}`, { title: 'Error', kind: 'error' });
  }
};

const handleSaveAs = async () => {
  try {
    await project.saveFileAs();
  } catch (err) {
    await message(`另存新檔失敗: ${err}`, { title: 'Error', kind: 'error' });
  }
};

const handleExport = async (scale: number) => {
  try {
    await project.exportPng(scale);
  } catch (err) {
    await message(`匯出失敗: ${err}`, { title: 'Error', kind: 'error' });
  }
};

const handleImportMenu = () => {
  ui.showImportModal = true;
};

const handleTextToPixelMenu = () => {
  ui.showTextToPixelModal = true;
};

const handleNewCanvas = (width: number, height: number, pixelScale: number) => {
  project.newCanvas(width, height, pixelScale);
  ui.showNewFileModal = false;
};

const handleImportSingleToStudio = (base64: string, name: string) => {
  ui.showImportModal = false;
  ui.pendingRawViews = [{ name, imageBase64: base64, mirrorName: null }];
};

const handleGenerate4Way = async (
  base64: string,
  direction: string,
  stylePreset: StylePreset,
) => {
  try {
    const rawViews = await project.generateRaw4WayFromImage(base64, direction, stylePreset);
    ui.showImportModal = false;
    ui.pendingRawViews = rawViews;
  } catch (err) {
    await message(`AI 4-Way 生成失敗: ${err}`, { title: 'Error', kind: 'error' });
  }
};

const handleTextToPixelGenerate = async (
  prompt: string,
  stylePreset: StylePreset,
  multiAngle: boolean,
) => {
  try {
    const rawViews = await project.generateRawSpritesFromText(prompt, stylePreset, multiAngle);
    ui.showTextToPixelModal = false;
    ui.pendingRawViews = rawViews;
  } catch (err) {
    await message(`AI 生成失敗: ${err}`, { title: 'Error', kind: 'error' });
  }
};

const handleApplyProcessed = (payload: ProjectPayload) => {
  project.applyProcessedPayload(payload);
  ui.pendingRawViews = null;
};

const isTypingTarget = (target: EventTarget | null): boolean => {
  if (!(target instanceof HTMLElement)) return false;
  const tag = target.tagName;
  return tag === 'INPUT' || tag === 'TEXTAREA' || tag === 'SELECT' || target.isContentEditable;
};

const onKeyDown = (e: KeyboardEvent) => {
  if (isTypingTarget(e.target)) return;

  const isMod = e.metaKey || e.ctrlKey;
  const key = e.key.toLowerCase();

  if (isMod) {
    if (key === 'n') {
      e.preventDefault();
      handleNewMenu();
      return;
    }
    if (key === 'o') {
      e.preventDefault();
      handleOpenMenu();
      return;
    }
    if (e.shiftKey && key === 't') {
      e.preventDefault();
      handleTextToPixelMenu();
      return;
    }
    if (!project.hasCanvas) return;

    if (key === 'z') {
      e.preventDefault();
      if (e.shiftKey) project.redo();
      else project.undo();
      return;
    }
    if (key === 's') {
      e.preventDefault();
      if (e.shiftKey) handleSaveAs();
      else handleSave();
      return;
    }
    if (key === 'e') {
      e.preventDefault();
      ui.showExportModal = true;
      return;
    }
    if (key === 'c') {
      e.preventDefault();
      project.copySelection();
      return;
    }
    if (key === 'v') {
      e.preventDefault();
      project.pasteSelection();
      return;
    }
    return;
  }

  if (!project.hasCanvas) return;

  if (e.key === 'Enter' && project.hasFloatingSelection) {
    e.preventDefault();
    project.stampFloatingSelection();
    return;
  }
  if (e.key === 'Escape') {
    if (project.hasFloatingSelection) {
      project.cancelFloatingSelection();
    } else if (project.hasSelection) {
      project.clearSelection();
    }
    return;
  }
  if (e.key === 'Backspace' || e.key === 'Delete') {
    if (project.hasSelection || project.hasFloatingSelection) {
      e.preventDefault();
      project.deleteSelectedPixels();
    }
    return;
  }

  switch (key) {
    case 'b':
      tool.currentTool = 'brush';
      break;
    case 'e':
      tool.currentTool = 'eraser';
      break;
    case 'i':
      tool.currentTool = 'eyedropper';
      break;
    case 'g':
      tool.currentTool = 'bucket';
      break;
    case 'm':
      tool.currentTool = 'selection-marquee';
      break;
    case 'l':
      tool.currentTool = 'selection-lasso';
      break;
    case 'h':
      tool.currentTool = 'hand';
      break;
    case 'r':
      if (project.hasSelection || project.hasFloatingSelection) {
        project.rotateSelection90();
      }
      break;
  }
};

onMounted(async () => {
  await ui.checkOS();

  const bindings: [string, () => void][] = [
    ['menu-new', handleNewMenu],
    ['menu-open', handleOpenMenu],
    ['menu-save', handleSave],
    ['menu-save-as', handleSaveAs],
    ['menu-export', () => { if (project.hasCanvas) ui.showExportModal = true; }],
    ['menu-resize', () => { if (project.hasCanvas) ui.showResizeModal = true; }],
    ['menu-import', handleImportMenu],
    ['menu-text-to-pixel', handleTextToPixelMenu],
    ['menu-models', () => { ui.showSettingsModal = true; }],
    ['menu-undo', project.undo],
    ['menu-redo', project.redo],
  ];

  for (const [event, handler] of bindings) {
    unlisteners.push(await listen(event, handler));
  }

  unlisteners.push(
    await listen<AiProgressEvent>('ai-progress', (e) => {
      ui.generationProgress = e.payload.progress;
      ui.generationStatus = e.payload.status;
    }),
  );

  window.addEventListener('keydown', onKeyDown);
});

onUnmounted(() => {
  unlisteners.forEach((u) => u());
  window.removeEventListener('keydown', onKeyDown);
});
</script>

<template>
  <div class="flex h-screen w-screen flex-col overflow-hidden bg-surface-950">
    <TopBar
      v-if="!ui.isMacOS"
      :onShowNew="handleNewMenu"
      :onOpen="handleOpenMenu"
      :onSave="handleSave"
      :onSaveAs="handleSaveAs"
      :onShowExport="() => { if (project.hasCanvas) ui.showExportModal = true; }"
      :onShowResize="() => { if (project.hasCanvas) ui.showResizeModal = true; }"
      :onShowImport="handleImportMenu"
      :onShowTextToPixel="handleTextToPixelMenu"
      :onShowSettings="() => { ui.showSettingsModal = true; }"
    />

    <div class="flex min-h-0 flex-1 overflow-hidden">
      <Sidebar />

      <CanvasArea v-if="project.hasCanvas" />
      <WelcomeScreen
        v-else
        :onNew="handleNewMenu"
        :onOpen="handleOpenMenu"
        :onImport="handleImportMenu"
        :onTextToPixel="handleTextToPixelMenu"
        :onSettings="() => { ui.showSettingsModal = true; }"
      />
    </div>

    <!-- Modals -->
    <NewFileModal
      v-if="ui.showNewFileModal"
      @close="ui.showNewFileModal = false"
      @create="handleNewCanvas"
    />
    <ResizeModal
      v-if="ui.showResizeModal && project.hasCanvas"
      :currentWidth="project.width"
      :currentHeight="project.height"
      @close="ui.showResizeModal = false"
      @resize="project.resizeCanvas"
    />
    <ExportModal
      v-if="ui.showExportModal && project.hasCanvas"
      :canvasWidth="project.width"
      :canvasHeight="project.height"
      :defaultScale="project.pixelScale"
      @close="ui.showExportModal = false"
      @export="handleExport"
    />
    <ImportModal
      v-if="ui.showImportModal"
      :isGenerating="ui.isGenerating"
      :progress="ui.generationProgress"
      :statusText="ui.generationStatus"
      :onPickImage="project.pickImageFile"
      @close="ui.showImportModal = false"
      @importSingle="handleImportSingleToStudio"
      @generate4Way="handleGenerate4Way"
    />
    <TextToPixelModal
      v-if="ui.showTextToPixelModal"
      :isGenerating="ui.isGenerating"
      :progress="ui.generationProgress"
      :statusText="ui.generationStatus"
      @openSettings="ui.showTextToPixelModal = false; ui.showSettingsModal = true"
      @close="ui.showTextToPixelModal = false"
      @generate="handleTextToPixelGenerate"
    />
    <AiPostProcessModal
      v-if="ui.pendingRawViews"
      :rawViews="ui.pendingRawViews"
      @close="ui.pendingRawViews = null"
      @apply="handleApplyProcessed"
    />
    <SettingsModal
      v-if="ui.showSettingsModal"
      @close="ui.showSettingsModal = false"
    />
  </div>
</template>
