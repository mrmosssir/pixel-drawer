<script setup lang="ts">
import { ref } from 'vue';

const props = defineProps<{
  currentWidth: number;
  currentHeight: number;
}>();

const emit = defineEmits<{
  (e: 'close'): void;
  (e: 'resize', width: number, height: number): void;
}>();

const newWidth = ref(props.currentWidth);
const newHeight = ref(props.currentHeight);

const handleResize = () => {
  if (newWidth.value > 0 && newHeight.value > 0) {
    emit('resize', Math.min(512, newWidth.value), Math.min(512, newHeight.value));
    emit('close');
  }
};
</script>

<template>
  <div
    class="fixed inset-0 z-50 flex items-center justify-center bg-black/70 backdrop-blur-xs"
    @click.self="emit('close')"
  >
    <div class="w-80 rounded-xl border border-zinc-700/80 bg-surface-850 p-5 shadow-2xl">
      <h3 class="mb-4 text-sm font-semibold tracking-wide text-blue-400 uppercase">Canvas Size</h3>

      <div class="mb-5 space-y-3">
        <div class="flex items-center justify-between">
          <label class="text-xs text-zinc-300">Width (cells)</label>
          <input
            v-model.number="newWidth"
            type="number"
            min="1"
            max="512"
            class="w-24 rounded-lg border border-zinc-700 bg-surface-950 px-2.5 py-1.5 text-sm text-white outline-none focus:border-blue-500"
          />
        </div>
        <div class="flex items-center justify-between">
          <label class="text-xs text-zinc-300">Height (cells)</label>
          <input
            v-model.number="newHeight"
            type="number"
            min="1"
            max="512"
            class="w-24 rounded-lg border border-zinc-700 bg-surface-950 px-2.5 py-1.5 text-sm text-white outline-none focus:border-blue-500"
          />
        </div>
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
          @click="handleResize"
        >
          Resize
        </button>
      </div>
    </div>
  </div>
</template>
