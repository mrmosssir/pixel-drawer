<script setup lang="ts">
import { ref } from 'vue';

const emit = defineEmits<{
  (e: 'close'): void;
  (e: 'import', width: number, height: number): void;
}>();

const targetWidth = ref(32);
const targetHeight = ref(32);

const handleImport = () => {
  if (targetWidth.value > 0 && targetHeight.value > 0) {
    emit('import', targetWidth.value, targetHeight.value);
  }
};
</script>

<template>
  <div class="modal-overlay" @click.self="emit('close')">
    <div class="modal-content">
      <h3>Import as Pixel Art</h3>
      <div class="form-group">
        <label>Target Width</label>
        <input type="number" v-model.number="targetWidth" min="1" max="512" />
      </div>
      <div class="form-group">
        <label>Target Height</label>
        <input type="number" v-model.number="targetHeight" min="1" max="512" />
      </div>
      <p class="description">
        Large sizes may take longer to process and slow down the editor.
      </p>
      <div class="actions">
        <button class="cancel" @click="emit('close')">Cancel</button>
        <button class="confirm" @click="handleImport">Select Image...</button>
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
  align-items: center;
  justify-content: center;
  z-index: 1000;
}

.modal-content {
  background: #2d2d2d;
  padding: 25px;
  border-radius: 8px;
  border: 1px solid #444;
  width: 320px;
  box-shadow: 0 10px 30px rgba(0,0,0,0.5);
}

h3 { margin-top: 0; color: #007aff; font-size: 16px; margin-bottom: 20px; }

.form-group {
  margin-bottom: 15px;
  display: flex;
  align-items: center;
  justify-content: space-between;
}

label { font-size: 13px; color: #ccc; }

input {
  background: #1a1a1a;
  border: 1px solid #444;
  color: white;
  padding: 5px 10px;
  border-radius: 4px;
  width: 80px;
  outline: none;
}

input:focus { border-color: #007aff; }

.description {
  font-size: 11px;
  color: #888;
  margin-top: 10px;
  line-height: 1.4;
}

.actions {
  display: flex;
  justify-content: flex-end;
  gap: 10px;
  margin-top: 25px;
}

button {
  padding: 8px 16px;
  border-radius: 4px;
  border: none;
  cursor: pointer;
  font-size: 13px;
}

.cancel { background: #444; color: white; }
.cancel:hover { background: #555; }

.confirm { background: #007aff; color: white; }
.confirm:hover { background: #006ae6; }
</style>
