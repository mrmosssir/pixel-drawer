<script setup lang="ts">
import { ref, computed } from 'vue';

const props = defineProps<{
  canvasWidth: number;
  canvasHeight: number;
  defaultScale: number;
}>();

const emit = defineEmits<{
  (e: 'export', scale: number): void;
  (e: 'close'): void;
}>();

const scale = ref(props.defaultScale || 10);

const finalWidth = computed(() => props.canvasWidth * Math.max(1, scale.value));
const finalHeight = computed(() => props.canvasHeight * Math.max(1, scale.value));

const handleExport = () => {
  if (scale.value > 0) {
    emit('export', scale.value);
    emit('close');
  }
};
</script>

<template>
  <div
    class="fixed inset-0 z-50 flex items-center justify-center bg-black/70 backdrop-blur-xs"
    @click.self="emit('close')"
  >
    <div class="w-84 rounded-xl border border-zinc-700/80 bg-surface-850 p-5 shadow-2xl">
      <h3 class="mb-4 text-sm font-semibold tracking-wide text-blue-400 uppercase">Export PNG</h3>

      <div class="mb-4">
        <label class="mb-1.5 block text-xs font-medium text-zinc-300">
          Scale Factor (px per cell)
        </label>
        <div class="flex items-center gap-2">
          <input
            v-model.number="scale"
            type="number"
            min="1"
            max="64"
            class="w-24 rounded-lg border border-zinc-700 bg-surface-950 px-2.5 py-1.5 text-sm text-white outline-none focus:border-blue-500"
          />
          <div class="flex gap-1">
            <button
              v-for="s in [1, 4, 8, 16]"
              :key="s"
              type="button"
              class="rounded border px-2 py-1 text-xs"
              :class="
                scale === s
                  ? 'border-blue-500 bg-blue-600/20 text-blue-300'
                  : 'border-zinc-700 bg-surface-900 text-zinc-400 hover:text-white'
              "
              @click="scale = s"
            >
              {{ s }}x
            </button>
          </div>
        </div>
        <p class="mt-1.5 text-[11px] text-zinc-500">
          1x exports 1:1 pixel art. Higher values upscale crisply with Nearest Neighbor.
        </p>
      </div>

      <div class="mb-5 flex items-center justify-between rounded-lg border border-dashed border-zinc-700 bg-surface-900 px-3 py-2 text-xs">
        <span class="text-zinc-400">Output Size</span>
        <span class="font-mono font-semibold text-white">{{ finalWidth }} × {{ finalHeight }} px</span>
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
          @click="handleExport"
        >
          Export PNG
        </button>
      </div>
    </div>
  </div>
</template>
