<script setup lang="ts">
import { ref, watch, onMounted, onUnmounted } from 'vue';
import { invoke } from '@tauri-apps/api/core';
import { Play, Pause, Check, X, SlidersHorizontal, Eye } from 'lucide-vue-next';
import type { PixelProcessOptions, ProjectPayload, RawSpriteView } from '../types';
import { base64ToBytes } from '../engine/pixelUtils';

const props = defineProps<{
  rawViews: RawSpriteView[];
}>();

const emit = defineEmits<{
  (e: 'apply', payload: ProjectPayload): void;
  (e: 'close'): void;
}>();

const options = ref<PixelProcessOptions>({
  targetWidth: 48,
  targetHeight: 48,
  pixelScale: 10,
  removeBg: true,
  bgTolerance: 22,
  edgeClean: 1,
  colorCount: 24,
  downsampleMode: 'crisp',
  autoOutline: true,
  fillRatio: 0.88,
});

const processedPayload = ref<ProjectPayload | null>(null);
const activeLayerIdx = ref(0);
const isProcessing = ref(false);
const errorMsg = ref('');
const isPlaying = ref(false);
const showRawSideBySide = ref(true);

const previewCanvasRef = ref<HTMLCanvasElement | null>(null);
let debounceTimer: number | null = null;
let playInterval: number | null = null;

const gridPresets = [
  { label: '24×24', w: 24, h: 24 },
  { label: '32×32', w: 32, h: 32 },
  { label: '48×48', w: 48, h: 48 },
  { label: '64×64', w: 64, h: 64 },
  { label: '96×96', w: 96, h: 96 },
];

const colorPresets = [
  { label: '8', value: 8 },
  { label: '16', value: 16 },
  { label: '24', value: 24 },
  { label: '32', value: 32 },
  { label: '64', value: 64 },
  { label: 'Full', value: 0 },
];

const drawPreview = () => {
  const canvas = previewCanvasRef.value;
  const payload = processedPayload.value;
  if (!canvas || !payload || payload.layers.length === 0) return;

  const ctx = canvas.getContext('2d');
  if (!ctx) return;

  const idx = Math.min(activeLayerIdx.value, payload.layers.length - 1);
  const layer = payload.layers[idx];
  const bytes = base64ToBytes(layer.dataBase64);

  // Offscreen 1:1 sprite canvas
  const spriteCanvas = document.createElement('canvas');
  spriteCanvas.width = payload.width;
  spriteCanvas.height = payload.height;
  const sCtx = spriteCanvas.getContext('2d');
  if (!sCtx) return;
  sCtx.putImageData(new ImageData(new Uint8ClampedArray(bytes), payload.width, payload.height), 0, 0);

  const cw = canvas.width;
  const ch = canvas.height;
  ctx.clearRect(0, 0, cw, ch);

  // Checkerboard background
  const tile = 16;
  for (let y = 0; y < ch; y += tile) {
    for (let x = 0; x < cw; x += tile) {
      ctx.fillStyle = ((x / tile + y / tile) & 1) === 0 ? '#27272c' : '#1f1f23';
      ctx.fillRect(x, y, tile, tile);
    }
  }

  const scale = Math.floor(Math.min((cw - 24) / payload.width, (ch - 24) / payload.height));
  const finalScale = Math.max(1, scale);
  const drawW = payload.width * finalScale;
  const drawH = payload.height * finalScale;
  const offX = Math.floor((cw - drawW) / 2);
  const offY = Math.floor((ch - drawH) / 2);

  ctx.imageSmoothingEnabled = false;
  ctx.drawImage(spriteCanvas, offX, offY, drawW, drawH);

  // Subtle bounding border
  ctx.strokeStyle = 'rgba(59, 130, 246, 0.35)';
  ctx.lineWidth = 1;
  ctx.strokeRect(offX + 0.5, offY + 0.5, drawW - 1, drawH - 1);
};

const runProcess = async () => {
  if (props.rawViews.length === 0) return;
  isProcessing.value = true;
  errorMsg.value = '';
  try {
    const res = await invoke<ProjectPayload>('process_raw_sprites', {
      views: props.rawViews,
      options: options.value,
    });
    processedPayload.value = res;
    if (activeLayerIdx.value >= res.layers.length) {
      activeLayerIdx.value = 0;
    }
    drawPreview();
  } catch (err) {
    errorMsg.value = String(err);
  } finally {
    isProcessing.value = false;
  }
};

const scheduleProcess = () => {
  if (debounceTimer !== null) window.clearTimeout(debounceTimer);
  debounceTimer = window.setTimeout(runProcess, 120);
};

const togglePlay = () => {
  isPlaying.value = !isPlaying.value;
  if (isPlaying.value) {
    playInterval = window.setInterval(() => {
      const count = processedPayload.value?.layers.length ?? 0;
      if (count > 1) {
        activeLayerIdx.value = (activeLayerIdx.value + 1) % count;
        drawPreview();
      }
    }, 550);
  } else if (playInterval !== null) {
    window.clearInterval(playInterval);
    playInterval = null;
  }
};

const handleApply = () => {
  if (processedPayload.value) {
    emit('apply', processedPayload.value);
  }
};

watch(options, scheduleProcess, { deep: true });
watch(activeLayerIdx, drawPreview);

onMounted(runProcess);
onUnmounted(() => {
  if (debounceTimer !== null) window.clearTimeout(debounceTimer);
  if (playInterval !== null) window.clearInterval(playInterval);
});
</script>

<template>
  <div class="fixed inset-0 z-50 flex items-center justify-center bg-black/75 p-6 backdrop-blur-xs">
    <div
      class="flex max-h-[90vh] w-full max-w-4xl flex-col overflow-hidden rounded-xl border border-zinc-700/80 bg-surface-850 shadow-2xl"
    >
      <!-- Header -->
      <header class="flex items-center justify-between border-b border-zinc-800 px-5 py-3.5">
        <div class="flex items-center gap-2">
          <SlidersHorizontal class="h-4 w-4 text-blue-400" />
          <h3 class="text-xs font-semibold tracking-wider text-zinc-200 uppercase">
            Pixelization &amp; Sprite Post-Process Studio
          </h3>
        </div>
        <div class="flex items-center gap-2">
          <button
            type="button"
            class="flex items-center gap-1 rounded border px-2 py-1 text-[11px] transition-colors"
            :class="
              showRawSideBySide
                ? 'border-blue-500/60 bg-blue-500/15 text-blue-300'
                : 'border-zinc-700 bg-surface-900 text-zinc-400 hover:text-white'
            "
            @click="showRawSideBySide = !showRawSideBySide"
          >
            <Eye class="h-3.5 w-3.5" />
            Raw AI Output
          </button>
          <button type="button" class="text-zinc-500 hover:text-white" @click="emit('close')">
            <X class="h-4 w-4" />
          </button>
        </div>
      </header>

      <!-- Main Split Workspace -->
      <div class="flex min-h-0 flex-1 overflow-hidden">
        <!-- Left: Visual Previews -->
        <div class="flex flex-1 flex-col items-center justify-center gap-4 overflow-y-auto bg-surface-950 p-5">
          <div class="flex flex-wrap items-center justify-center gap-4">
            <!-- Pixelized Live Preview -->
            <div class="flex flex-col items-center">
              <div class="mb-2 flex w-full items-center justify-between">
                <span class="text-[11px] font-semibold tracking-wide text-blue-400 uppercase">
                  Pixel Result ({{ options.targetWidth }}×{{ options.targetHeight }})
                </span>
                <span v-if="isProcessing" class="text-[10px] text-zinc-400">Updating...</span>
              </div>
              <canvas
                ref="previewCanvasRef"
                width="320"
                height="320"
                class="rounded-lg border border-zinc-800 shadow-lg"
              />
            </div>

            <!-- Raw AI Reference(s) -->
            <div v-if="showRawSideBySide" class="flex flex-col">
              <span class="mb-2 text-[11px] font-semibold tracking-wide text-zinc-400 uppercase">
                Raw AI Source ({{ rawViews.length }})
              </span>
              <div
                class="grid max-w-[260px] gap-2"
                :class="rawViews.length > 1 ? 'grid-cols-2' : 'grid-cols-1'"
              >
                <div
                  v-for="(v, i) in rawViews"
                  :key="i"
                  class="overflow-hidden rounded-lg border border-zinc-800 bg-surface-900"
                >
                  <img
                    :src="'data:image/png;base64,' + v.imageBase64"
                    :alt="v.name"
                    class="h-28 w-28 object-contain bg-white/5"
                  />
                  <div class="border-t border-zinc-800 px-2 py-1 text-center text-[10px] text-zinc-400">
                    {{ v.name }}
                  </div>
                </div>
              </div>
            </div>
          </div>

          <!-- Direction / Layer Tabs & Turnaround Playback -->
          <div
            v-if="processedPayload && processedPayload.layers.length > 1"
            class="flex items-center gap-2 rounded-lg border border-zinc-800 bg-surface-900 p-1.5"
          >
            <button
              v-for="(layer, idx) in processedPayload.layers"
              :key="layer.id"
              type="button"
              class="rounded px-3 py-1 text-xs font-medium transition-colors"
              :class="
                activeLayerIdx === idx
                  ? 'bg-blue-600 text-white'
                  : 'text-zinc-400 hover:bg-surface-800 hover:text-white'
              "
              @click="
                isPlaying && togglePlay();
                activeLayerIdx = idx;
              "
            >
              {{ layer.name }}
            </button>
            <div class="mx-1 h-4 w-px bg-zinc-700" />
            <button
              type="button"
              class="flex items-center gap-1 rounded px-2.5 py-1 text-xs font-medium text-emerald-400 hover:bg-surface-800"
              @click="togglePlay"
            >
              <Pause v-if="isPlaying" class="h-3.5 w-3.5" />
              <Play v-else class="h-3.5 w-3.5" />
              {{ isPlaying ? 'Stop' : 'Preview' }}
            </button>
          </div>

          <p v-if="errorMsg" class="text-xs text-red-400">{{ errorMsg }}</p>
        </div>

        <!-- Right: Controls Inspector -->
        <aside class="w-72 shrink-0 space-y-4 overflow-y-auto border-l border-zinc-800 bg-surface-900 p-4">
          <!-- Grid Resolution -->
          <div>
            <label class="mb-1.5 block text-[11px] font-semibold text-zinc-400 uppercase">
              Target Grid Size
            </label>
            <div class="mb-2 grid grid-cols-5 gap-1">
              <button
                v-for="p in gridPresets"
                :key="p.label"
                type="button"
                class="rounded border py-1 text-[10px] font-medium transition-colors"
                :class="
                  options.targetWidth === p.w && options.targetHeight === p.h
                    ? 'border-blue-500 bg-blue-600/20 text-blue-300'
                    : 'border-zinc-700 bg-surface-950 text-zinc-400 hover:text-white'
                "
                @click="
                  options.targetWidth = p.w;
                  options.targetHeight = p.h;
                "
              >
                {{ p.w }}
              </button>
            </div>
            <div class="grid grid-cols-2 gap-2">
              <input
                v-model.number="options.targetWidth"
                type="number"
                min="8"
                max="256"
                class="rounded border border-zinc-700 bg-surface-950 px-2 py-1 text-xs text-white outline-none focus:border-blue-500"
              />
              <input
                v-model.number="options.targetHeight"
                type="number"
                min="8"
                max="256"
                class="rounded border border-zinc-700 bg-surface-950 px-2 py-1 text-xs text-white outline-none focus:border-blue-500"
              />
            </div>
          </div>

          <!-- Background Removal -->
          <div class="rounded-lg border border-zinc-800 bg-surface-950/60 p-3">
            <label class="flex cursor-pointer items-center justify-between text-xs font-medium text-zinc-200">
              <span>Remove Background</span>
              <input v-model="options.removeBg" type="checkbox" class="accent-blue-500" />
            </label>
            <div v-if="options.removeBg" class="mt-2.5 space-y-2.5">
              <div>
                <div class="mb-1 flex justify-between text-[10px] text-zinc-400">
                  <span>Color Tolerance</span>
                  <span class="font-mono">{{ options.bgTolerance }}</span>
                </div>
                <input
                  v-model.number="options.bgTolerance"
                  type="range"
                  min="2"
                  max="80"
                  class="h-1 w-full accent-blue-500"
                />
              </div>
              <div>
                <div class="mb-1 flex justify-between text-[10px] text-zinc-400">
                  <span>Edge Clean (Defringe)</span>
                  <span class="font-mono">{{ options.edgeClean }}</span>
                </div>
                <input
                  v-model.number="options.edgeClean"
                  type="range"
                  min="0"
                  max="4"
                  class="h-1 w-full accent-blue-500"
                />
              </div>
            </div>
          </div>

          <!-- Color Quantization -->
          <div>
            <label class="mb-1.5 block text-[11px] font-semibold text-zinc-400 uppercase">
              Palette Colors (Median Cut)
            </label>
            <div class="grid grid-cols-6 gap-1">
              <button
                v-for="c in colorPresets"
                :key="c.label"
                type="button"
                class="rounded border py-1 text-[10px] font-medium transition-colors"
                :class="
                  options.colorCount === c.value
                    ? 'border-blue-500 bg-blue-600/20 text-blue-300'
                    : 'border-zinc-700 bg-surface-950 text-zinc-400 hover:text-white'
                "
                @click="options.colorCount = c.value"
              >
                {{ c.label }}
              </button>
            </div>
          </div>

          <!-- Downsampling Mode -->
          <div>
            <label class="mb-1.5 block text-[11px] font-semibold text-zinc-400 uppercase">
              Downsample Algorithm
            </label>
            <div class="grid grid-cols-3 gap-1">
              <button
                type="button"
                class="rounded border py-1.5 text-[11px] font-medium transition-colors"
                :class="
                  options.downsampleMode === 'crisp'
                    ? 'border-blue-500 bg-blue-600/20 text-blue-300'
                    : 'border-zinc-700 bg-surface-950 text-zinc-400 hover:text-white'
                "
                @click="options.downsampleMode = 'crisp'"
              >
                Pixel Crisp
              </button>
              <button
                type="button"
                class="rounded border py-1.5 text-[11px] font-medium transition-colors"
                :class="
                  options.downsampleMode === 'nearest'
                    ? 'border-blue-500 bg-blue-600/20 text-blue-300'
                    : 'border-zinc-700 bg-surface-950 text-zinc-400 hover:text-white'
                "
                @click="options.downsampleMode = 'nearest'"
              >
                Nearest
              </button>
              <button
                type="button"
                class="rounded border py-1.5 text-[11px] font-medium transition-colors"
                :class="
                  options.downsampleMode === 'area'
                    ? 'border-blue-500 bg-blue-600/20 text-blue-300'
                    : 'border-zinc-700 bg-surface-950 text-zinc-400 hover:text-white'
                "
                @click="options.downsampleMode = 'area'"
              >
                Smooth
              </button>
            </div>
          </div>

          <!-- Auto Outline & Fill Ratio -->
          <div class="space-y-3 rounded-lg border border-zinc-800 bg-surface-950/60 p-3">
            <label class="flex cursor-pointer items-center justify-between text-xs font-medium text-zinc-200">
              <span>1px Dark Sprite Outline</span>
              <input v-model="options.autoOutline" type="checkbox" class="accent-blue-500" />
            </label>

            <div>
              <div class="mb-1 flex justify-between text-[10px] text-zinc-400">
                <span>Sprite Scale Fill</span>
                <span class="font-mono">{{ Math.round(options.fillRatio * 100) }}%</span>
              </div>
              <input
                v-model.number="options.fillRatio"
                type="range"
                min="0.55"
                max="0.96"
                step="0.02"
                class="h-1 w-full accent-blue-500"
              />
            </div>
          </div>
        </aside>
      </div>

      <!-- Footer -->
      <footer class="flex items-center justify-between border-t border-zinc-800 bg-surface-900 px-5 py-3">
        <span class="text-[11px] text-zinc-500">
          All adjustments recompute locally in Rust without using AI credits.
        </span>
        <div class="flex gap-2">
          <button
            type="button"
            class="rounded-lg bg-zinc-700 px-4 py-1.5 text-xs font-medium text-zinc-200 hover:bg-zinc-600"
            @click="emit('close')"
          >
            Discard
          </button>
          <button
            type="button"
            class="flex items-center gap-1.5 rounded-lg bg-emerald-600 px-4 py-1.5 text-xs font-medium text-white hover:bg-emerald-500 disabled:opacity-50"
            :disabled="!processedPayload || isProcessing"
            @click="handleApply"
          >
            <Check class="h-3.5 w-3.5" />
            Apply to Canvas
          </button>
        </div>
      </footer>
    </div>
  </div>
</template>
