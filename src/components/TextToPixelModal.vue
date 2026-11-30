<script setup lang="ts">
import { ref, onMounted } from 'vue';
import type { StylePreset } from '../types';

defineProps<{
  isGenerating: boolean;
  progress: number;
  statusText: string;
}>();

const emit = defineEmits<{
  (e: 'generate', prompt: string, stylePreset: StylePreset, multiAngle: boolean): void;
  (e: 'openSettings'): void;
  (e: 'close'): void;
}>();

const prompt = ref('');
const stylePreset = ref<StylePreset>('rpg-16bit');
const multiAngle = ref(false);

const styleOptions: { id: StylePreset; label: string; desc: string }[] = [
  { id: 'rpg-16bit', label: '16-Bit RPG', desc: 'Top-down retro RPG sprite' },
  { id: 'platformer', label: 'Platformer', desc: 'Side-scroller character' },
  { id: 'chibi', label: 'Chibi / Cute', desc: 'Big-head cute game sprite' },
  { id: 'item-icon', label: 'Item / Icon', desc: 'Weapon, potion, prop' },
  { id: 'raw', label: 'Custom', desc: 'Minimal style guidance' },
];

onMounted(() => {
  const saved = localStorage.getItem('pixel-drawer-ai-prompt-settings');
  if (saved) {
    try {
      const data = JSON.parse(saved);
      prompt.value = data.prompt || '';
      stylePreset.value = data.stylePreset || 'rpg-16bit';
      multiAngle.value = !!data.multiAngle;
    } catch {
      // ignore
    }
  }
});

const handleGenerate = () => {
  if (!prompt.value.trim()) return;
  localStorage.setItem(
    'pixel-drawer-ai-prompt-settings',
    JSON.stringify({
      prompt: prompt.value,
      stylePreset: stylePreset.value,
      multiAngle: multiAngle.value,
    }),
  );
  emit('generate', prompt.value, stylePreset.value, multiAngle.value);
};
</script>

<template>
  <div
    class="fixed inset-0 z-50 flex items-center justify-center bg-black/70 backdrop-blur-xs"
    @click.self="!isGenerating && emit('close')"
  >
    <div class="w-[460px] rounded-xl border border-zinc-700/80 bg-surface-850 p-5 shadow-2xl">
      <div class="mb-4 flex items-center justify-between">
        <h3 class="text-sm font-semibold tracking-wide text-blue-400 uppercase">
          AI Sprite Generator (Qwen)
        </h3>
        <button
          type="button"
          class="rounded bg-blue-500/15 px-2 py-0.5 font-mono text-[10px] text-blue-300 transition-colors hover:bg-blue-500/25"
          title="Configure Hugging Face Token & Models"
          @click="emit('openSettings')"
        >
          HF Router
        </button>
      </div>

      <div class="mb-4">
        <label class="mb-1.5 block text-[11px] font-medium text-zinc-400">
          Describe your character or item
        </label>
        <textarea
          v-model="prompt"
          rows="3"
          placeholder="e.g., A little knight wearing blue armor and holding a glowing silver sword"
          :disabled="isGenerating"
          class="w-full resize-none rounded-lg border border-zinc-700 bg-surface-950 p-2.5 text-sm text-white outline-none focus:border-blue-500"
        />
      </div>

      <div class="mb-4">
        <label class="mb-1.5 block text-[11px] font-medium text-zinc-400">Style Preset</label>
        <div class="grid grid-cols-3 gap-1.5">
          <button
            v-for="opt in styleOptions"
            :key="opt.id"
            type="button"
            :disabled="isGenerating"
            class="rounded-lg border p-2 text-left transition-colors"
            :class="
              stylePreset === opt.id
                ? 'border-blue-500 bg-blue-600/15 text-blue-300'
                : 'border-zinc-800 bg-surface-900 text-zinc-300 hover:border-zinc-600'
            "
            @click="stylePreset = opt.id"
          >
            <div class="text-xs font-semibold">{{ opt.label }}</div>
            <div class="mt-0.5 text-[10px] text-zinc-500">{{ opt.desc }}</div>
          </button>
        </div>
      </div>

      <label
        class="mb-4 flex cursor-pointer items-start gap-3 rounded-lg border border-zinc-800 bg-surface-900 p-3"
        :class="{ 'pointer-events-none opacity-50': isGenerating }"
      >
        <input v-model="multiAngle" type="checkbox" :disabled="isGenerating" class="mt-0.5 accent-blue-500" />
        <div>
          <div class="text-xs font-semibold text-zinc-100">
            4-Way Character Turnaround (Front / Left / Right / Back)
          </div>
          <p class="mt-0.5 text-[11px] text-zinc-400">
            Generates Front with Qwen-Image, then Side &amp; Back with Qwen-Image-Edit for consistent proportions.
          </p>
        </div>
      </label>

      <div class="mb-4 rounded-lg border border-dashed border-zinc-700 bg-surface-900 px-3 py-2 text-[11px] text-zinc-400">
        Next step: You will adjust <strong class="text-zinc-200">grid resolution, background removal, palette &amp; outline</strong> in Post-Process Studio before applying to canvas.
      </div>

      <div v-if="isGenerating" class="mb-4">
        <div class="mb-1.5 h-2 overflow-hidden rounded-full bg-surface-950">
          <div class="h-full bg-blue-500 transition-all duration-300" :style="{ width: progress + '%' }" />
        </div>
        <p class="text-center text-[11px] text-zinc-300">
          {{ statusText || 'Generating...' }} ({{ progress }}%)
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
          class="rounded-lg bg-gradient-to-r from-blue-600 to-indigo-600 px-4 py-1.5 text-xs font-medium text-white hover:from-blue-500 hover:to-indigo-500 disabled:cursor-not-allowed disabled:opacity-50"
          :disabled="isGenerating || !prompt.trim()"
          @click="handleGenerate"
        >
          {{ isGenerating ? 'Generating...' : 'Generate Sprite' }}
        </button>
      </div>
    </div>
  </div>
</template>
