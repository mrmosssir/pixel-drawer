<script setup lang="ts">
import { ref, onMounted } from 'vue';

const emit = defineEmits<{
  (e: 'close'): void;
}>();

const geminiApiKey = ref('');

onMounted(() => {
  geminiApiKey.value = localStorage.getItem('pixel-drawer-gemini-api-key') || '';
});

const handleSave = () => {
  localStorage.setItem('pixel-drawer-gemini-api-key', geminiApiKey.value);
  emit('close');
};
</script>

<template>
  <div class="modal-overlay" @click.self="emit('close')">
    <div class="modal-content settings-modal">
      <h3>Settings</h3>
      
      <div class="input-group full">
        <label>Google Gemini API Key</label>
        <input 
          type="password" 
          v-model="geminiApiKey" 
          placeholder="Enter your API Key (e.g., AIza...)"
        />
        <p class="help-text">
          You can get a free API Key from <a href="https://aistudio.google.com/app/apikey" target="_blank">Google AI Studio</a>.
          Used for high-quality image generation with Gemini 2.0 Flash.
        </p>
      </div>

      <div class="modal-actions">
        <button class="cancel" @click="emit('close')">Cancel</button>
        <button class="confirm" @click="handleSave">Save Settings</button>
      </div>
    </div>
  </div>
</template>

<style scoped>
.modal-overlay { position: fixed; top: 0; left: 0; width: 100vw; height: 100vh; background: rgba(0, 0, 0, 0.7); display: flex; justify-content: center; align-items: center; z-index: 2000; }
.modal-content { background: #2a2a2a; padding: 24px; border-radius: 12px; width: 450px; box-shadow: 0 10px 30px rgba(0,0,0,0.5); border: 1px solid #444; color: #eee; }
h3 { margin-top: 0; color: #007aff; font-size: 16px; margin-bottom: 20px; text-transform: uppercase; letter-spacing: 0.05em; }

.input-group { margin-bottom: 16px; }
label { display: block; margin-bottom: 8px; font-size: 11px; color: #888; text-transform: uppercase; font-weight: bold; }
input { background: #1a1a1a; border: 1px solid #444; color: white; padding: 10px; border-radius: 6px; width: 100%; outline: none; }
input:focus { border-color: #007aff; }

.help-text { font-size: 11px; color: #666; margin-top: 8px; line-height: 1.4; }
.help-text a { color: #007aff; text-decoration: none; }
.help-text a:hover { text-decoration: underline; }

.modal-actions { display: flex; justify-content: flex-end; gap: 12px; margin-top: 20px; }
button { padding: 10px 20px; border-radius: 6px; border: none; cursor: pointer; font-size: 13px; font-weight: 500; }
.cancel { background: #444; color: white; }
.confirm { background: #007aff; color: white; }
</style>
