<script setup lang="ts">
import { ref, computed } from 'vue';

const props = defineProps<{
  isGenerating: boolean;
  progress: number;
  rawPreview?: string | null;
  onPickImage: () => Promise<string | null>;
}>();

const emit = defineEmits<{
  (e: 'import', width: number, height: number, pixelScale: number): void;
  (e: 'generate8Way', base64: string, direction: string, width: number, height: number, pixelScale: number): void;
  (e: 'close'): void;
}>();

const base64Image = ref<string | null>(null);
const multiAngle = ref(false);
const currentDirection = ref('Front');
const outputWidth = ref(320);
const outputHeight = ref(320);
const pixelSize = ref(10);

const logicalWidth = computed(() => Math.floor(outputWidth.value / pixelSize.value));
const logicalHeight = computed(() => Math.floor(outputHeight.value / pixelSize.value));

const handlePickImage = async () => {
  const b64 = await props.onPickImage();
  if (b64) base64Image.value = b64;
};

const handleAction = () => {
  if (multiAngle.value && base64Image.value) {
    emit('generate8Way', base64Image.value, currentDirection.value, logicalWidth.value, logicalHeight.value, pixelSize.value);
  } else {
    emit('import', logicalWidth.value, logicalHeight.value, pixelSize.value);
  }
};

const directions = [
  { id: 'Front', label: 'Front' },
  { id: 'Front-Right', label: 'Front-Right' },
  { id: 'Right', label: 'Right' },
  { id: 'Back-Right', label: 'Back-Right' },
  { id: 'Back', label: 'Back' },
  { id: 'Back-Left', label: 'Back-Left' },
  { id: 'Left', label: 'Left' },
  { id: 'Front-Left', label: 'Front-Left' },
];
</script>

<template>
  <div class="modal-overlay" @click.self="!isGenerating && emit('close')">
    <div class="modal-content import-modal">
      <h3>Import as Pixel Art</h3>

      <div class="preview-section">
        <div v-if="base64Image" class="image-preview">
          <img :src="'data:image/png;base64,' + base64Image" alt="Preview" />
          <button class="change-btn" @click="handlePickImage" :disabled="isGenerating">Change Image</button>
        </div>
        <div v-else class="empty-preview" @click="handlePickImage">
          <i class="fas fa-image"></i>
          <span>Click to select an image</span>
        </div>
      </div>

      <div class="input-grid">
        <div class="input-group">
          <label>Target Width (px)</label>
          <input type="number" v-model.number="outputWidth" min="1" :disabled="isGenerating" />
        </div>
        <div class="input-group">
          <label>Target Height (px)</label>
          <input type="number" v-model.number="outputHeight" min="1" :disabled="isGenerating" />
        </div>
        <div class="input-group full">
          <label>Pixel Size (px per cell)</label>
          <input type="number" v-model.number="pixelSize" min="1" max="100" :disabled="isGenerating" />
        </div>
      </div>

      <div class="toggle-group" :class="{ disabled: isGenerating }">
        <label class="toggle-switch">
          <input type="checkbox" v-model="multiAngle" :disabled="isGenerating">
          <span class="slider"></span>
        </label>
        <div class="toggle-label">
          <strong>Generate 8-Angle Character</strong>
          <p>Use AI to create other views from this image</p>
        </div>
      </div>

      <div v-if="multiAngle" class="direction-selector">
        <label>The character in the image is facing:</label>
        <div class="direction-grid">
          <button 
            v-for="dir in directions" 
            :key="dir.id"
            :class="{ active: currentDirection === dir.id }"
            @click="currentDirection = dir.id"
            :disabled="isGenerating"
          >
            {{ dir.label }}
          </button>
        </div>
      </div>

      <div class="info-group">
        <div class="info-row">
          <label>Grid Resolution:</label>
          <span>{{ logicalWidth }} x {{ logicalHeight }} cells</span>
        </div>
      </div>

      <div v-if="rawPreview" class="raw-preview-container">
        <label>Raw AI Output (Debug)</label>
        <div class="raw-preview-box">
          <img :src="'data:image/png;base64,' + rawPreview" alt="Raw AI Output" />
        </div>
      </div>

      <div v-if="isGenerating" class="progress-section">

        <div class="progress-bar-bg">
          <div class="progress-bar-fill" :style="{ width: progress + '%' }"></div>
        </div>
        <div class="progress-text">AI is generating turnaround... {{ progress }}%</div>
      </div>

      <div class="modal-actions">
        <button class="cancel" @click="emit('close')" :disabled="isGenerating">Cancel</button>
        <button 
          class="confirm" 
          @click="handleAction" 
          :disabled="isGenerating || (multiAngle && !base64Image)"
        >
          {{ isGenerating ? 'Processing...' : (multiAngle ? 'Generate 8-Way' : 'Import Now') }}
        </button>
      </div>
    </div>
  </div>
</template>

<style scoped>
.modal-overlay { position: fixed; top: 0; left: 0; width: 100vw; height: 100vh; background: rgba(0, 0, 0, 0.7); display: flex; justify-content: center; align-items: center; z-index: 2000; }
.modal-content { background: #2a2a2a; padding: 24px; border-radius: 12px; width: 380px; box-shadow: 0 10px 30px rgba(0,0,0,0.5); border: 1px solid #444; color: #eee; }
h3 { margin-top: 0; color: #007aff; font-size: 16px; margin-bottom: 20px; text-transform: uppercase; letter-spacing: 0.05em; }

.preview-section { margin-bottom: 20px; }
.image-preview { position: relative; width: 100%; aspect-ratio: 16/9; background: #111; border-radius: 8px; overflow: hidden; display: flex; justify-content: center; align-items: center; }
.image-preview img { max-width: 100%; max-height: 100%; object-fit: contain; }
.change-btn { position: absolute; bottom: 8px; right: 8px; background: rgba(0,0,0,0.6); color: white; border: none; padding: 4px 8px; border-radius: 4px; font-size: 10px; cursor: pointer; }

.empty-preview { width: 100%; aspect-ratio: 16/9; background: #1a1a1a; border: 2px dashed #444; border-radius: 8px; display: flex; flex-direction: column; justify-content: center; align-items: center; cursor: pointer; transition: border-color 0.2s; }
.empty-preview:hover { border-color: #007aff; }
.empty-preview i { font-size: 24px; color: #444; margin-bottom: 8px; }
.empty-preview span { font-size: 12px; color: #888; }

.input-grid { display: grid; grid-template-columns: 1fr 1fr; gap: 16px; margin-bottom: 16px; }
.input-group.full { grid-column: span 2; }
label { display: block; margin-bottom: 8px; font-size: 11px; color: #888; text-transform: uppercase; font-weight: bold; }
input { background: #1a1a1a; border: 1px solid #444; color: white; padding: 8px; border-radius: 6px; width: 100%; outline: none; font-size: 13px; }

.toggle-group { display: flex; align-items: flex-start; gap: 12px; background: #1a1a1a; padding: 12px; border-radius: 8px; margin-bottom: 16px; border: 1px solid #333; }
.toggle-group.disabled { opacity: 0.5; }
.toggle-label strong { display: block; font-size: 13px; color: #eee; margin-bottom: 2px; }
.toggle-label p { font-size: 11px; color: #888; margin: 0; }

.toggle-switch { position: relative; display: inline-block; width: 40px; height: 20px; flex-shrink: 0; margin-top: 2px; }
.toggle-switch input { opacity: 0; width: 0; height: 0; }
.slider { position: absolute; cursor: pointer; top: 0; left: 0; right: 0; bottom: 0; background-color: #333; transition: .3s; border-radius: 20px; }
.slider:before { position: absolute; content: ""; height: 14px; width: 14px; left: 3px; bottom: 3px; background-color: white; transition: .3s; border-radius: 50%; }
input:checked + .slider { background-color: #007aff; }
input:checked + .slider:before { transform: translateX(20px); }

/* Raw Preview Styles */
.raw-preview-container { margin-bottom: 20px; border-top: 1px solid #333; padding-top: 16px; }
.raw-preview-box { width: 100%; aspect-ratio: 1; background: #111; border-radius: 8px; overflow: hidden; display: flex; justify-content: center; align-items: center; border: 1px solid #444; }
.raw-preview-box img { max-width: 100%; max-height: 100%; object-fit: contain; }

.direction-selector { margin-bottom: 20px; }
.direction-grid { display: grid; grid-template-columns: repeat(4, 1fr); gap: 4px; margin-top: 8px; }
.direction-grid button { padding: 6px 2px; font-size: 9px; background: #333; color: #888; border-radius: 4px; border: 1px solid #444; }
.direction-grid button.active { background: #007aff; color: white; border-color: #007aff; }

.info-group { background: #1a1a1a; padding: 12px; border-radius: 6px; margin-bottom: 20px; border: 1px dashed #444; }
.info-row { display: flex; justify-content: space-between; font-size: 12px; color: #aaa; }
.info-row span { color: #007aff; font-weight: bold; }

.progress-section { margin-bottom: 20px; }
.progress-bar-bg { height: 6px; background: #1a1a1a; border-radius: 3px; overflow: hidden; margin-bottom: 8px; }
.progress-bar-fill { height: 100%; background: #007aff; transition: width 0.3s ease; }
.progress-text { font-size: 10px; text-align: center; color: #888; }

.modal-actions { display: flex; justify-content: flex-end; gap: 12px; }
button { padding: 8px 16px; border-radius: 6px; border: none; cursor: pointer; font-size: 13px; font-weight: 500; transition: opacity 0.2s; }
button:disabled { opacity: 0.5; cursor: not-allowed; }
.cancel { background: #444; color: white; }
.confirm { background: #007aff; color: white; }
</style>
