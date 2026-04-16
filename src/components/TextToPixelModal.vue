<script setup lang="ts">
import { ref, computed } from 'vue';
import { invoke } from '@tauri-apps/api/core';

const props = defineProps<{
  isGenerating: boolean;
  progress: number;
  downloadProgress: number;
  downloadStatus: string;
  isDownloading: boolean;
}>();

const emit = defineEmits<{
  (e: 'generate', prompt: string, width: number, height: number, pixelScale: number): void;
  (e: 'startDownload'): void;
  (e: 'close'): void;
}>();

const prompt = ref('');
const outputWidth = ref(512);
const outputHeight = ref(512);
const pixelSize = ref(16);

const logicalWidth = computed(() => Math.floor(outputWidth.value / pixelSize.value));
const logicalHeight = computed(() => Math.floor(outputHeight.value / pixelSize.value));

const handleGenerate = () => {
  if (prompt.value.trim() && logicalWidth.value > 0 && logicalHeight.value > 0 && pixelSize.value > 0) {
    emit('generate', prompt.value, logicalWidth.value, logicalHeight.value, pixelSize.value);
  }
};
</script>

<template>
  <div class="modal-overlay" @click.self="!(isGenerating || isDownloading) && emit('close')">
    <div class="modal-content text-to-pixel">
      <h3>AI Text to Pixel Art</h3>
      
      <!-- Download Mode -->
      <div v-if="isDownloading" class="download-section">
        <div class="status-icon"><i class="fas fa-cloud-download-alt"></i></div>
        <p class="status-text">{{ downloadStatus }}</p>
        <div class="progress-bar-bg">
          <div class="progress-bar-fill download" :style="{ width: downloadProgress + '%' }"></div>
        </div>
        <p class="progress-percent">{{ downloadProgress }}%</p>
      </div>

      <!-- Normal Mode -->
      <template v-else>
        <div class="input-group full">
          <label>Prompt (Describe your image)</label>
          <textarea 
            v-model="prompt" 
            placeholder="e.g., A cute robot in a cyber-punk city, retro game style"
            :disabled="isGenerating"
          ></textarea>
        </div>

        <div class="input-grid">
          <div class="input-group">
            <label>Target Width (px)</label>
            <input type="number" v-model.number="outputWidth" min="64" max="1024" :disabled="isGenerating" />
          </div>
          <div class="input-group">
            <label>Target Height (px)</label>
            <input type="number" v-model.number="outputHeight" min="64" max="1024" :disabled="isGenerating" />
          </div>
          <div class="input-group full">
            <label>Pixel Size (px per cell)</label>
            <input type="number" v-model.number="pixelSize" min="1" max="64" :disabled="isGenerating" />
          </div>
        </div>

        <div class="info-group">
          <div class="info-row">
            <label>Resulting Grid:</label>
            <span>{{ logicalWidth }} x {{ logicalHeight }} cells</span>
          </div>
        </div>

        <div v-if="isGenerating" class="progress-section">
          <div class="progress-bar-bg">
            <div class="progress-bar-fill" :style="{ width: progress + '%' }"></div>
          </div>
          <div class="progress-text">AI is thinking... {{ progress }}%</div>
        </div>
      </template>

      <div class="modal-actions">
        <button class="cancel" @click="emit('close')" :disabled="isGenerating || isDownloading">Cancel</button>
        <button 
          v-if="!isDownloading"
          class="confirm generate-btn" 
          @click="handleGenerate" 
          :disabled="isGenerating || !prompt.trim()"
        >
          {{ isGenerating ? 'Generating...' : 'Generate' }}
        </button>
      </div>
    </div>
  </div>
</template>

<style scoped>
.modal-overlay { position: fixed; top: 0; left: 0; width: 100vw; height: 100vh; background: rgba(0, 0, 0, 0.7); display: flex; justify-content: center; align-items: center; z-index: 2000; }
.modal-content { background: #2a2a2a; padding: 24px; border-radius: 12px; width: 400px; box-shadow: 0 10px 30px rgba(0,0,0,0.5); border: 1px solid #444; color: #eee; }
h3 { margin-top: 0; color: #007aff; font-size: 16px; margin-bottom: 20px; text-transform: uppercase; letter-spacing: 0.05em; }

.input-grid { display: grid; grid-template-columns: 1fr 1fr; gap: 16px; margin-bottom: 16px; }
.input-group { margin-bottom: 16px; }
.input-group.full { grid-column: span 2; }
label { display: block; margin-bottom: 8px; font-size: 11px; color: #888; text-transform: uppercase; font-weight: bold; }

input, textarea { 
  background: #1a1a1a; border: 1px solid #444; color: white; padding: 10px; border-radius: 6px; width: 100%; outline: none; transition: border-color 0.2s;
}
input:focus, textarea:focus { border-color: #007aff; }
textarea { height: 80px; resize: none; font-size: 13px; line-height: 1.5; }

.info-group { background: #1a1a1a; padding: 12px; border-radius: 6px; margin-bottom: 20px; border: 1px dashed #444; }
.info-row { display: flex; justify-content: space-between; font-size: 13px; color: #aaa; }
.info-row span { color: #007aff; font-weight: bold; }

.progress-section, .download-section { margin-bottom: 20px; }
.download-section { text-align: center; padding: 20px 0; }
.status-icon { font-size: 40px; color: #007aff; margin-bottom: 12px; }
.status-text { font-size: 14px; color: #ccc; margin-bottom: 16px; }

.progress-bar-bg { height: 8px; background: #1a1a1a; border-radius: 4px; overflow: hidden; margin-bottom: 8px; }
.progress-bar-fill { height: 100%; background: #007aff; transition: width 0.3s ease; }
.progress-bar-fill.download { background: #34c759; }
.progress-text, .progress-percent { font-size: 11px; text-align: center; color: #888; }

.modal-actions { display: flex; justify-content: flex-end; gap: 12px; }
button { padding: 10px 20px; border-radius: 6px; border: none; cursor: pointer; font-size: 13px; font-weight: 500; transition: opacity 0.2s; }
button:disabled { opacity: 0.5; cursor: not-allowed; }
.cancel { background: #444; color: white; }
.confirm { background: #007aff; color: white; }
.generate-btn { background: linear-gradient(135deg, #007aff, #5856d6); }
</style>
