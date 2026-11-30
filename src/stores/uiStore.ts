import { defineStore } from 'pinia';
import { ref } from 'vue';
import { invoke } from '@tauri-apps/api/core';
import type { RawSpriteView } from '../types';

export const useUiStore = defineStore('ui', () => {
  const isMacOS = ref(false);
  const showNewFileModal = ref(false);
  const showResizeModal = ref(false);
  const showImportModal = ref(false);
  const showExportModal = ref(false);
  const showTextToPixelModal = ref(false);
  const showSettingsModal = ref(false);

  const isGenerating = ref(false);
  const generationProgress = ref(0);
  const generationStatus = ref('');

  // Pending raw AI/imported views waiting in Post-Process Studio
  const pendingRawViews = ref<RawSpriteView[] | null>(null);

  const checkOS = async () => {
    try {
      isMacOS.value = await invoke<boolean>('is_macos');
    } catch {
      isMacOS.value = navigator.platform.toLowerCase().includes('mac');
    }
  };

  return {
    isMacOS,
    showNewFileModal,
    showResizeModal,
    showImportModal,
    showExportModal,
    showTextToPixelModal,
    showSettingsModal,
    isGenerating,
    generationProgress,
    generationStatus,
    pendingRawViews,
    checkOS,
  };
});
