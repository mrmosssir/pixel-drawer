<script setup lang="ts">
import { ref } from 'vue';
import { useProjectStore } from '../stores/projectStore';

const props = defineProps<{
  onShowNew: () => void;
  onOpen: () => void;
  onSave: () => void;
  onSaveAs: () => void;
  onShowExport: () => void;
  onShowResize: () => void;
  onShowImport: () => void;
  onShowTextToPixel: () => void;
  onShowSettings: () => void;
}>();

const project = useProjectStore();
const activeMenu = ref<string | null>(null);

const toggleMenu = (menu: string) => {
  activeMenu.value = activeMenu.value === menu ? null : menu;
};

const run = (fn: () => void) => {
  fn();
  activeMenu.value = null;
};
</script>

<template>
  <nav
    class="relative z-50 flex h-8 shrink-0 items-center justify-between border-b border-zinc-800 bg-surface-900 px-2 text-xs text-zinc-300"
    @mouseleave="activeMenu = null"
  >
    <div class="flex h-full items-center">
      <!-- File Menu -->
      <div class="relative h-full">
        <button
          type="button"
          class="h-full px-3 hover:bg-surface-750 hover:text-white"
          :class="{ 'bg-surface-750 text-white': activeMenu === 'file' }"
          @click="toggleMenu('file')"
        >
          File
        </button>
        <div
          v-if="activeMenu === 'file'"
          class="absolute top-full left-0 min-w-56 border border-zinc-800 bg-surface-850 py-1 shadow-xl"
        >
          <button
            type="button"
            class="flex w-full items-center justify-between px-3 py-1.5 text-left hover:bg-blue-600 hover:text-white"
            @click="run(props.onShowNew)"
          >
            <span>New Canvas...</span>
            <span class="text-[11px] text-zinc-500">Ctrl+N</span>
          </button>
          <button
            type="button"
            class="flex w-full items-center justify-between px-3 py-1.5 text-left hover:bg-blue-600 hover:text-white"
            @click="run(props.onOpen)"
          >
            <span>Open...</span>
            <span class="text-[11px] text-zinc-500">Ctrl+O</span>
          </button>
          <div class="my-1 border-t border-zinc-800" />
          <button
            type="button"
            class="flex w-full items-center justify-between px-3 py-1.5 text-left hover:bg-blue-600 hover:text-white"
            @click="run(props.onShowTextToPixel)"
          >
            <span>AI Text to Pixel Art...</span>
            <span class="text-[11px] text-zinc-500">Ctrl+Shift+T</span>
          </button>
          <button
            type="button"
            class="flex w-full items-center justify-between px-3 py-1.5 text-left hover:bg-blue-600 hover:text-white"
            @click="run(props.onShowImport)"
          >
            <span>Import Image...</span>
          </button>
          <div class="my-1 border-t border-zinc-800" />
          <button
            type="button"
            :disabled="!project.hasCanvas"
            class="flex w-full items-center justify-between px-3 py-1.5 text-left hover:bg-blue-600 hover:text-white disabled:pointer-events-none disabled:opacity-40"
            @click="run(props.onSave)"
          >
            <span>Save</span>
            <span class="text-[11px] text-zinc-500">Ctrl+S</span>
          </button>
          <button
            type="button"
            :disabled="!project.hasCanvas"
            class="flex w-full items-center justify-between px-3 py-1.5 text-left hover:bg-blue-600 hover:text-white disabled:pointer-events-none disabled:opacity-40"
            @click="run(props.onSaveAs)"
          >
            <span>Save As...</span>
            <span class="text-[11px] text-zinc-500">Ctrl+Shift+S</span>
          </button>
          <div class="my-1 border-t border-zinc-800" />
          <button
            type="button"
            :disabled="!project.hasCanvas"
            class="flex w-full items-center justify-between px-3 py-1.5 text-left hover:bg-blue-600 hover:text-white disabled:pointer-events-none disabled:opacity-40"
            @click="run(props.onShowResize)"
          >
            <span>Canvas Size...</span>
          </button>
          <button
            type="button"
            :disabled="!project.hasCanvas"
            class="flex w-full items-center justify-between px-3 py-1.5 text-left hover:bg-blue-600 hover:text-white disabled:pointer-events-none disabled:opacity-40"
            @click="run(props.onShowExport)"
          >
            <span>Export PNG...</span>
            <span class="text-[11px] text-zinc-500">Ctrl+E</span>
          </button>
        </div>
      </div>

      <!-- Edit Menu -->
      <div class="relative h-full">
        <button
          type="button"
          class="h-full px-3 hover:bg-surface-750 hover:text-white"
          :class="{ 'bg-surface-750 text-white': activeMenu === 'edit' }"
          @click="toggleMenu('edit')"
        >
          Edit
        </button>
        <div
          v-if="activeMenu === 'edit'"
          class="absolute top-full left-0 min-w-48 border border-zinc-800 bg-surface-850 py-1 shadow-xl"
        >
          <button
            type="button"
            :disabled="!project.canUndo"
            class="flex w-full items-center justify-between px-3 py-1.5 text-left hover:bg-blue-600 hover:text-white disabled:pointer-events-none disabled:opacity-40"
            @click="run(project.undo)"
          >
            <span>Undo</span>
            <span class="text-[11px] text-zinc-500">Ctrl+Z</span>
          </button>
          <button
            type="button"
            :disabled="!project.canRedo"
            class="flex w-full items-center justify-between px-3 py-1.5 text-left hover:bg-blue-600 hover:text-white disabled:pointer-events-none disabled:opacity-40"
            @click="run(project.redo)"
          >
            <span>Redo</span>
            <span class="text-[11px] text-zinc-500">Ctrl+Shift+Z</span>
          </button>
        </div>
      </div>

      <!-- Settings Menu -->
      <div class="relative h-full">
        <button
          type="button"
          class="h-full px-3 hover:bg-surface-750 hover:text-white"
          @click="run(props.onShowSettings)"
        >
          Settings
        </button>
      </div>
    </div>

    <div class="pointer-events-none absolute left-1/2 -translate-x-1/2 text-[11px] text-zinc-400">
      Pixel Drawer{{ project.isDirty ? ' •' : '' }}
    </div>
    <div />
  </nav>
</template>
