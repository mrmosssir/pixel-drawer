<script setup lang="ts">
import { ref } from 'vue';
import { ImagePlus } from 'lucide-vue-next';
import type { StylePreset } from '../types';

const props = defineProps<{
  isGenerating: boolean;
  progress: number;
  statusText: string;
  onPickImage: () => Promise<{ path: string; base64: string } | null>;
}>();

const emit = defineEmits<{
  (e: 'importSingle', base64: string, name: string): void;
  (e: 'generate4Way', base64: string, direction: string, stylePreset: StylePreset): void;
  (e: 'close'): void;
}>();

const imagePath = ref<string | null>(null);
const base64Image = ref<string | null>(null);
const multiAngle = ref(false);
const currentDirection = ref('Front');
const stylePreset = ref<StylePreset>('rpg-16bit');

const directions = ['Front', 'Back', 'Left', 'Right'];

const handlePickImage = async () => {
  const picked = await props.onPickImage();
  if (picked) {
    imagePath.value = picked.path;
    base64Image.value = picked.base64;
  }
};

const handleAction = () => {
  if (!imagePath.value || !base64Image.value) return;
  if (multiAngle.value) {
    emit('generate4Way', base64Image.value, currentDirection.value, stylePreset.value);
  } else {
    const fileName = imagePath.value.split(/[\\/]/).pop()?.replace(/\.[^.]+$/, '') || 'Imported';
    emit('importSingle', base64Image.value, fileName);
  }
};
</script>

<template>
  <div
    class="fixed inset-0 z-50 flex items-center justify-center bg-black/70 backdrop-blur-xs"
    @click.self="!isGenerating && emit('close')"
  >
    <div class="w-[420px] rounded-xl border border-zinc-700/80 bg-surface-850 p-5 shadow-2xl">
      <h3 class="mb-4 text-sm font-semibold tracking-wide text-blue-400 uppercase">Import Image</h3>

      <div class="mb-4">
        <div
          v-if="base64Image"
          class="relative flex aspect-video w-full items-center justify-center overflow-hidden rounded-lg border border-zinc-700 bg-surface-950"
        >
          <img
            :src="'data:image/png;base64,' + base64Image"
            alt="Preview"
            class="max-h-full max-w-full object-contain"
          />
          <button
            type="button"
            class="absolute right-2 bottom-2 rounded bg-black/70 px-2 py-1 text-[11px] text-white hover:bg-black"
            :disabled="isGenerating"
            @click="handlePickImage"
          >
            Change Image
          </button>
        </div>
        <button
          v-else
          type="button"
          class="flex aspect-video w-full flex-col items-center justify-center rounded-lg border-2 border-dashed border-zinc-700 bg-surface-900 text-zinc-400 transition-colors hover:border-blue-500 hover:text-zinc-200"
          @click="handlePickImage"
        >
          <ImagePlus class="mb-2 h-6 w-6 text-zinc-500" />
          <span class="text-xs">Click to select an image</span>
        </button>
      </div>

      <label
        class="mb-4 flex cursor-pointer items-start gap-3 rounded-lg border border-zinc-800 bg-surface-900 p-3"
        :class="{ 'pointer-events-none opacity-50': isGenerating }"
      >
        <input v-model="multiAngle" type="checkbox" :disabled="isGenerating" class="mt-0.5 accent-blue-500" />
        <div>
          <div class="text-xs font-semibold text-zinc-100">
            Generate 4-Way Turnaround (Qwen-Image-Edit)
          </div>
          <p class="mt-0.5 text-[11px] text-zinc-400">
            Uses Qwen-Image-Edit to generate matching Front, Back, Left, Right views from this image.
          </p>
        </div>
      </label>

      <div v-if="multiAngle" class="mb-4">
        <label class="mb-1.5 block text-[11px] font-medium text-zinc-400">
          Character in this image is facing:
        </label>
        <div class="grid grid-cols-4 gap-1.5">
          <button
            v-for="dir in directions"
            :key="dir"
            type="button"
            class="rounded border py-1.5 text-xs transition-colors"
            :class="
              currentDirection === dir
                ? 'border-blue-500 bg-blue-600 text-white'
                : 'border-zinc-700 bg-surface-900 text-zinc-400 hover:text-white'
            "
            :disabled="isGenerating"
            @click="currentDirection = dir"
          >
            {{ dir }}
          </button>
        </div>
      </div>

      <div class="mb-4 rounded-lg border border-dashed border-zinc-700 bg-surface-900 px-3 py-2 text-[11px] text-zinc-400">
        Opens in <strong class="text-zinc-200">Post-Process Studio</strong> so you can tune resolution, background removal, palette &amp; outline live.
      </div>

      <div v-if="isGenerating" class="mb-4">
        <div class="mb-1.5 h-2 overflow-hidden rounded-full bg-surface-950">
          <div class="h-full bg-blue-500 transition-all duration-300" :style="{ width: progress + '%' }" />
        </div>
        <p class="text-center text-[11px] text-zinc-300">
          {{ statusText || 'Generating turnaround...' }} ({{ progress }}%)
        </p>
      </div>

      <div class="flex justify-end gap-2">
        <button
          type="button"
          class="rounded-lg bg-zinc-700 px-4 py-1.5 text-xs font-medium text-zinc-200 hover:bg-zinc-600 disabled:opacity-50"
          :disabled="isGenerating"
          @click="emit('close')"
        >
          Cancel
        </button>
        <button
          type="button"
          class="rounded-lg bg-blue-600 px-4 py-1.5 text-xs font-medium text-white hover:bg-blue-500 disabled:cursor-not-allowed disabled:opacity-50"
          :disabled="isGenerating || !imagePath"
          @click="handleAction"
        >
          {{ isGenerating ? 'Generating...' : multiAngle ? 'Generate 4-Way' : 'Next: Pixelize' }}
        </button>
      </div>
    </div>
  </div>
</template>
