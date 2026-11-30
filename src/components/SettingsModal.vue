<script setup lang="ts">
import { ref, onMounted } from 'vue';
import { X, KeyRound, Sparkles } from 'lucide-vue-next';

const emit = defineEmits<{
  (e: 'close'): void;
}>();

const DEFAULT_T2I = 'fal-ai/qwen-image-2512';
const DEFAULT_EDIT = 'fal-ai/qwen-image-edit-2511';

const hfToken = ref('');
const t2iModel = ref(DEFAULT_T2I);
const editModel = ref(DEFAULT_EDIT);
const errorMsg = ref('');

const t2iPresets = [
  { id: 'fal-ai/qwen-image-2512', label: 'Qwen-Image 2512 (Recommended)' },
  { id: 'fal-ai/qwen-image', label: 'Qwen-Image' },
  { id: 'Qwen/Qwen-Image-2.1', label: 'Qwen-Image 2.1 (HF Inference)' },
];

const editPresets = [
  { id: 'fal-ai/qwen-image-edit-2511', label: 'Qwen-Image-Edit 2511 (Recommended)' },
  { id: 'fal-ai/qwen-image-edit', label: 'Qwen-Image-Edit' },
  { id: 'Qwen/Qwen-Image-2.1', label: 'Qwen-Image 2.1 (HF Inference)' },
];

onMounted(() => {
  hfToken.value = localStorage.getItem('pixel-drawer-hf-api-key') || '';
  t2iModel.value = localStorage.getItem('pixel-drawer-hf-t2i-model') || DEFAULT_T2I;
  editModel.value = localStorage.getItem('pixel-drawer-hf-edit-model') || DEFAULT_EDIT;
});

const handleSave = () => {
  errorMsg.value = '';
  if (!hfToken.value.trim()) {
    errorMsg.value = 'Hugging Face Access Token is required.';
    return;
  }

  localStorage.setItem('pixel-drawer-hf-api-key', hfToken.value.trim());
  localStorage.setItem('pixel-drawer-hf-t2i-model', t2iModel.value.trim() || DEFAULT_T2I);
  localStorage.setItem('pixel-drawer-hf-edit-model', editModel.value.trim() || DEFAULT_EDIT);
  emit('close');
};
</script>

<template>
  <div
    class="fixed inset-0 z-50 flex items-center justify-center bg-black/70 backdrop-blur-xs"
    @click.self="emit('close')"
  >
    <div class="w-[460px] overflow-hidden rounded-xl border border-zinc-700/80 bg-surface-850 shadow-2xl">
      <header class="flex items-center justify-between border-b border-zinc-800 px-5 py-3.5">
        <div class="flex items-center gap-2">
          <Sparkles class="h-4 w-4 text-blue-400" />
          <h3 class="text-xs font-semibold tracking-wider text-zinc-200 uppercase">
            Hugging Face AI Settings (Qwen)
          </h3>
        </div>
        <button type="button" class="text-zinc-500 hover:text-white" @click="emit('close')">
          <X class="h-4 w-4" />
        </button>
      </header>

      <div class="space-y-4 p-5">
        <div>
          <label class="mb-1.5 flex items-center gap-1.5 text-[11px] font-semibold text-zinc-300 uppercase">
            <KeyRound class="h-3.5 w-3.5 text-amber-400" />
            Hugging Face Access Token <span class="text-red-500">*</span>
          </label>
          <input
            v-model="hfToken"
            type="password"
            placeholder="hf_..."
            class="w-full rounded-lg border border-zinc-700 bg-surface-950 px-3 py-2 text-sm text-white outline-none focus:border-blue-500"
          />
          <p class="mt-1.5 text-[11px] text-zinc-500">
            Requires a token with <strong class="text-zinc-300">Inference Providers</strong> permission and active credits / PRO from
            <a
              href="https://huggingface.co/settings/tokens"
              target="_blank"
              class="text-blue-400 hover:underline"
            >
              Hugging Face Tokens
            </a>.
          </p>
        </div>

        <div class="rounded-lg border border-zinc-800 bg-surface-900 p-3">
          <label class="mb-1.5 block text-[11px] font-semibold text-zinc-300 uppercase">
            Text-to-Image Model
          </label>
          <div class="mb-2 flex flex-wrap gap-1.5">
            <button
              v-for="p in t2iPresets"
              :key="p.id"
              type="button"
              class="rounded border px-2 py-1 text-[11px] transition-colors"
              :class="
                t2iModel === p.id
                  ? 'border-blue-500 bg-blue-600/20 text-blue-300'
                  : 'border-zinc-700 bg-surface-950 text-zinc-400 hover:text-zinc-200'
              "
              @click="t2iModel = p.id"
            >
              {{ p.label }}
            </button>
          </div>
          <input
            v-model="t2iModel"
            type="text"
            placeholder="fal-ai/qwen-image-2512"
            class="w-full rounded border border-zinc-700 bg-surface-950 px-2.5 py-1.5 font-mono text-xs text-zinc-200 outline-none focus:border-blue-500"
          />
        </div>

        <div class="rounded-lg border border-zinc-800 bg-surface-900 p-3">
          <label class="mb-1.5 block text-[11px] font-semibold text-zinc-300 uppercase">
            Image-Edit Model (4-Way Turnaround)
          </label>
          <div class="mb-2 flex flex-wrap gap-1.5">
            <button
              v-for="p in editPresets"
              :key="p.id"
              type="button"
              class="rounded border px-2 py-1 text-[11px] transition-colors"
              :class="
                editModel === p.id
                  ? 'border-blue-500 bg-blue-600/20 text-blue-300'
                  : 'border-zinc-700 bg-surface-950 text-zinc-400 hover:text-zinc-200'
              "
              @click="editModel = p.id"
            >
              {{ p.label }}
            </button>
          </div>
          <input
            v-model="editModel"
            type="text"
            placeholder="fal-ai/qwen-image-edit-2511"
            class="w-full rounded border border-zinc-700 bg-surface-950 px-2.5 py-1.5 font-mono text-xs text-zinc-200 outline-none focus:border-blue-500"
          />
        </div>

        <p v-if="errorMsg" class="text-xs font-medium text-red-400">{{ errorMsg }}</p>
      </div>

      <footer class="flex justify-end gap-2 border-t border-zinc-800 bg-surface-900 px-5 py-3">
        <button
          type="button"
          class="rounded-lg px-3.5 py-1.5 text-xs font-medium text-zinc-400 hover:text-white"
          @click="emit('close')"
        >
          Cancel
        </button>
        <button
          type="button"
          class="rounded-lg bg-blue-600 px-4 py-1.5 text-xs font-medium text-white hover:bg-blue-500"
          @click="handleSave"
        >
          Save Settings
        </button>
      </footer>
    </div>
  </div>
</template>
