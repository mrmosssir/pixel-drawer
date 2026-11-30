<script setup lang="ts">
import { ref, computed } from 'vue';

const emit = defineEmits<{
  (e: 'create', width: number, height: number, pixelScale: number): void;
  (e: 'close'): void;
}>();

const width = ref(32);
const height = ref(32);
const pixelScale = ref(10);

const presets = [
  { label: '16×16', w: 16, h: 16 },
  { label: '32×32', w: 32, h: 32 },
  { label: '64×64', w: 64, h: 64 },
  { label: '128×128', w: 128, h: 128 },
];

const exportResolution = computed(
  () => `${width.value * pixelScale.value} × ${height.value * pixelScale.value} px`,
);

const handleCreate = () => {
  if (width.value > 0 && height.value > 0 && pixelScale.value > 0) {
    emit('create', Math.min(512, width.value), Math.min(512, height.value), pixelScale.value);
  }
};
</script>

<template>
  <div
    class="fixed inset-0 z-50 flex items-center justify-center bg-black/70 backdrop-blur-xs"
    @click.self="emit('close')"
  >
    <div class="w-88 rounded-xl border border-zinc-700/80 bg-surface-850 p-5 shadow-2xl">
      <h3 class="mb-4 text-sm font-semibold tracking-wide text-blue-400 uppercase">New Canvas</h3>

      <div class="mb-4 flex gap-1.5">
        <button
          v-for="p in presets"
          :key="p.label"
          type="button"
          class="flex-1 rounded border py-1 text-xs transition-colors"
          :class="
            width === p.w && height === p.h
              ? 'border-blue-500 bg-blue-600/20 text-blue-300'
              : 'border-zinc-700 bg-surface-900 text-zinc-400 hover:border-zinc-600 hover:text-zinc-200'
          "
          @click="
            width = p.w;
            height = p.h;
          "
        >
          {{ p.label }}
        </button>
      </div>

      <div class="mb-4 grid grid-cols-2 gap-3">
        <div>
          <label class="mb-1 block text-[11px] font-medium text-zinc-400">Width (cells)</label>
          <input
            v-model.number="width"
            type="number"
            min="1"
            max="512"
            class="w-full rounded-lg border border-zinc-700 bg-surface-950 px-2.5 py-1.5 text-sm text-white outline-none focus:border-blue-500"
          />
        </div>
        <div>
          <label class="mb-1 block text-[11px] font-medium text-zinc-400">Height (cells)</label>
          <input
            v-model.number="height"
            type="number"
            min="1"
            max="512"
            class="w-full rounded-lg border border-zinc-700 bg-surface-950 px-2.5 py-1.5 text-sm text-white outline-none focus:border-blue-500"
          />
        </div>
        <div class="col-span-2">
          <label class="mb-1 block text-[11px] font-medium text-zinc-400">Default Export Scale</label>
          <input
            v-model.number="pixelScale"
            type="number"
            min="1"
            max="64"
            class="w-full rounded-lg border border-zinc-700 bg-surface-950 px-2.5 py-1.5 text-sm text-white outline-none focus:border-blue-500"
          />
        </div>
      </div>

      <div class="mb-5 flex items-center justify-between rounded-lg border border-dashed border-zinc-700 bg-surface-900 px-3 py-2 text-xs">
        <span class="text-zinc-400">Default Export Size</span>
        <span class="font-mono font-semibold text-blue-400">{{ exportResolution }}</span>
      </div>

      <div class="flex justify-end gap-2">
        <button
          type="button"
          class="rounded-lg bg-zinc-700 px-4 py-1.5 text-xs font-medium text-zinc-200 hover:bg-zinc-600"
          @click="emit('close')"
        >
          Cancel
        </button>
        <button
          type="button"
          class="rounded-lg bg-blue-600 px-4 py-1.5 text-xs font-medium text-white hover:bg-blue-500"
          @click="handleCreate"
        >
          Create
        </button>
      </div>
    </div>
  </div>
</template>
