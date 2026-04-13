<script setup lang="ts">
import { ref, computed } from 'vue';

const emit = defineEmits<{
  (e: 'create', width: number, height: number, pixelScale: number): void;
  (e: 'close'): void;
}>();

const outputWidth = ref(320);
const outputHeight = ref(320);
const pixelSize = ref(10);

const logicalWidth = computed(() => Math.floor(outputWidth.value / pixelSize.value));
const logicalHeight = computed(() => Math.floor(outputHeight.value / pixelSize.value));

const handleCreate = () => {
  if (logicalWidth.value > 0 && logicalHeight.value > 0 && pixelSize.value > 0) {
    emit('create', logicalWidth.value, logicalHeight.value, pixelSize.value);
  }
};
</script>

<template>
  <div class="modal-overlay" @click.self="emit('close')">
    <div class="modal-content">
      <h3>New Project</h3>
      <div class="input-grid">
        <div class="input-group">
          <label>Output Width (px)</label>
          <input type="number" v-model.number="outputWidth" min="1" />
        </div>
        <div class="input-group">
          <label>Output Height (px)</label>
          <input type="number" v-model.number="outputHeight" min="1" />
        </div>
        <div class="input-group full">
          <label>Pixel Size (px per cell)</label>
          <input type="number" v-model.number="pixelSize" min="1" max="100" />
        </div>
      </div>

      <div class="info-group">
        <div class="info-row">
          <label>Resulting Grid:</label>
          <span>{{ logicalWidth }} x {{ logicalHeight }} cells</span>
        </div>
      </div>

      <div class="modal-actions">
        <button class="cancel" @click="emit('close')">Cancel</button>
        <button class="confirm" @click="handleCreate">Create</button>
      </div>
    </div>
  </div>
</template>

<style scoped>
.modal-overlay { position: fixed; top: 0; left: 0; width: 100vw; height: 100vh; background: rgba(0, 0, 0, 0.7); display: flex; justify-content: center; align-items: center; z-index: 2000; }
.modal-content { background: #2a2a2a; padding: 24px; border-radius: 12px; width: 320px; box-shadow: 0 10px 30px rgba(0,0,0,0.5); border: 1px solid #444; }
h3 { margin-top: 0; color: #007aff; font-size: 16px; margin-bottom: 20px; }
.input-grid { display: grid; grid-template-columns: 1fr 1fr; gap: 16px; margin-bottom: 16px; }
.input-group.full { grid-column: span 2; }
label { display: block; margin-bottom: 8px; font-size: 12px; color: #888; }
input { background: #1a1a1a; border: 1px solid #444; color: white; padding: 8px; border-radius: 4px; width: 100%; outline: none; }
.info-group { background: #1a1a1a; padding: 12px; border-radius: 6px; margin-bottom: 24px; border: 1px dashed #444; }
.info-row { display: flex; justify-content: space-between; font-size: 13px; color: #aaa; }
.info-row span { color: #007aff; font-weight: bold; }
.modal-actions { display: flex; justify-content: flex-end; gap: 12px; }
button { padding: 8px 16px; border-radius: 6px; border: none; cursor: pointer; font-size: 13px; }
.cancel { background: #444; color: white; }
.confirm { background: #007aff; color: white; }
</style>
