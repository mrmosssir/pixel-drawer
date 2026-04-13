<script setup lang="ts">
import { ref, computed } from 'vue';

const props = defineProps<{
  canvasWidth: number;
  canvasHeight: number;
}>();

const emit = defineEmits<{
  (e: 'export', scale: number): void;
  (e: 'close'): void;
}>();

const scale = ref(10); // Default 10x10 per pixel

const finalWidth = computed(() => props.canvasWidth * scale.value);
const finalHeight = computed(() => props.canvasHeight * scale.value);

const handleExport = () => {
  if (scale.value > 0) {
    emit('export', scale.value);
    emit('close');
  }
};
</script>

<template>
  <div class="modal-overlay" @click.self="emit('close')">
    <div class="modal-content">
      <h3>Export PNG</h3>
      <div class="input-group">
        <label>Pixel Size (each grid cell)</label>
        <div class="input-row">
           <input type="number" v-model.number="scale" min="1" max="100" />
           <span>px</span>
        </div>
        <p class="hint">1 means 1:1 pixel art. Higher values scale up the image.</p>
      </div>

      <div class="info-group">
        <div class="info-row">
          <label>Final Image Size:</label>
          <span>{{ finalWidth }} x {{ finalHeight }} px</span>
        </div>
      </div>

      <div class="modal-actions">
        <button class="cancel" @click="emit('close')">Cancel</button>
        <button class="confirm" @click="handleExport">Export</button>
      </div>
    </div>
  </div>
</template>

<style scoped>
.modal-overlay {
  position: fixed;
  top: 0;
  left: 0;
  width: 100vw;
  height: 100vh;
  background: rgba(0, 0, 0, 0.7);
  display: flex;
  justify-content: center;
  align-items: center;
  z-index: 2000;
}

.modal-content {
  background: #2a2a2a;
  padding: 24px;
  border-radius: 12px;
  width: 320px;
  box-shadow: 0 10px 30px rgba(0,0,0,0.5);
  border: 1px solid #444;
}

h3 { margin-top: 0; color: #007aff; font-size: 16px; margin-bottom: 20px; }

.input-group { margin-bottom: 20px; }
label { display: block; margin-bottom: 8px; font-size: 13px; color: #ccc; }

.input-row { display: flex; align-items: center; gap: 8px; }
.input-row span { color: #888; font-size: 13px; }

input {
  background: #1a1a1a;
  border: 1px solid #444;
  color: white;
  padding: 8px;
  border-radius: 4px;
  width: 80px;
  outline: none;
}

.hint { font-size: 11px; color: #666; margin-top: 8px; line-height: 1.4; }

.info-group {
  background: #1a1a1a;
  padding: 12px;
  border-radius: 6px;
  margin-bottom: 24px;
}

.info-row {
  display: flex;
  justify-content: space-between;
  font-size: 13px;
}
.info-row label { margin-bottom: 0; color: #888; }
.info-row span { color: #fff; font-weight: bold; }

.modal-actions { display: flex; justify-content: flex-end; gap: 12px; }

button {
  padding: 8px 16px;
  border-radius: 6px;
  border: none;
  cursor: pointer;
  font-size: 13px;
  transition: all 0.2s;
}

.cancel { background: #444; color: white; }
.cancel:hover { background: #555; }

.confirm { background: #007aff; color: white; }
.confirm:hover { background: #0063cc; }
</style>
