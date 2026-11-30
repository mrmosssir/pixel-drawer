<script setup lang="ts">
import { FilePlus2, FolderOpen, ImagePlus, Sparkles, Settings } from 'lucide-vue-next';

defineProps<{
  onNew: () => void;
  onOpen: () => void;
  onImport: () => void;
  onTextToPixel: () => void;
  onSettings: () => void;
}>();
</script>

<template>
  <div class="flex flex-1 flex-col items-center justify-center bg-surface-950 p-8 text-zinc-200">
    <div class="w-full max-w-lg">
      <div class="mb-8 text-center">
        <div
          class="mx-auto mb-3 flex h-12 w-12 items-center justify-center rounded-xl bg-gradient-to-br from-blue-500 to-indigo-600 shadow-lg shadow-blue-500/20"
        >
          <Sparkles class="h-6 w-6 text-white" />
        </div>
        <h1 class="text-xl font-bold tracking-tight text-white">Pixel Drawer</h1>
        <p class="mt-1 text-xs text-zinc-400">
          AI Sprite Production &amp; Pixel Art Studio
        </p>
      </div>

      <div class="grid grid-cols-2 gap-3">
        <button
          type="button"
          class="group flex flex-col items-start rounded-xl border border-zinc-800 bg-surface-900 p-4 text-left transition-all hover:border-blue-500/60 hover:bg-surface-850"
          @click="onTextToPixel"
        >
          <Sparkles class="mb-3 h-5 w-5 text-blue-400 transition-transform group-hover:scale-110" />
          <span class="text-sm font-semibold text-white">AI Generate Sprite</span>
          <span class="mt-0.5 text-[11px] text-zinc-400">Text to pixel art &amp; 4-way character</span>
        </button>

        <button
          type="button"
          class="group flex flex-col items-start rounded-xl border border-zinc-800 bg-surface-900 p-4 text-left transition-all hover:border-blue-500/60 hover:bg-surface-850"
          @click="onImport"
        >
          <ImagePlus class="mb-3 h-5 w-5 text-emerald-400 transition-transform group-hover:scale-110" />
          <span class="text-sm font-semibold text-white">Import Image</span>
          <span class="mt-0.5 text-[11px] text-zinc-400">Pixelate image or generate 4-way views</span>
        </button>

        <button
          type="button"
          class="group flex flex-col items-start rounded-xl border border-zinc-800 bg-surface-900 p-4 text-left transition-all hover:border-zinc-600 hover:bg-surface-850"
          @click="onNew"
        >
          <FilePlus2 class="mb-3 h-5 w-5 text-zinc-300 transition-transform group-hover:scale-110" />
          <span class="text-sm font-semibold text-white">New Canvas</span>
          <span class="mt-0.5 text-[11px] text-zinc-400">Start from scratch (Cmd/Ctrl+N)</span>
        </button>

        <button
          type="button"
          class="group flex flex-col items-start rounded-xl border border-zinc-800 bg-surface-900 p-4 text-left transition-all hover:border-zinc-600 hover:bg-surface-850"
          @click="onOpen"
        >
          <FolderOpen class="mb-3 h-5 w-5 text-amber-400 transition-transform group-hover:scale-110" />
          <span class="text-sm font-semibold text-white">Open Project</span>
          <span class="mt-0.5 text-[11px] text-zinc-400">Open existing .pdr file (Cmd/Ctrl+O)</span>
        </button>
      </div>

      <div class="mt-6 flex justify-center">
        <button
          type="button"
          class="flex items-center gap-1.5 rounded-lg px-3 py-1.5 text-xs text-zinc-400 transition-colors hover:bg-surface-850 hover:text-zinc-200"
          @click="onSettings"
        >
          <Settings class="h-3.5 w-3.5" />
          Configure AI Models &amp; API Keys
        </button>
      </div>
    </div>
  </div>
</template>
