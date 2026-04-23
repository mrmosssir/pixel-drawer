<script setup lang="ts">
import { ref, onMounted } from 'vue';

const emit = defineEmits<{
  (e: 'close'): void;
}>();

const geminiApiKey = ref('');
const hfApiKey = ref('');
const defaultEngine = ref<'gemini' | 'huggingface' | 'pollinations'>('pollinations');
const errorMsg = ref('');

onMounted(() => {
  geminiApiKey.value = localStorage.getItem('pixel-drawer-gemini-api-key') || '';
  hfApiKey.value = localStorage.getItem('pixel-drawer-hf-api-key') || '';
  defaultEngine.value = (localStorage.getItem('pixel-drawer-default-engine') as any) || 'pollinations';
});

const handleSave = () => {
  errorMsg.value = '';
  if (defaultEngine.value === 'gemini' && !geminiApiKey.value.trim()) {
    errorMsg.value = 'Google Gemini requires an API Key.';
    return;
  }
  if (defaultEngine.value === 'huggingface' && !hfApiKey.value.trim()) {
    errorMsg.value = 'Hugging Face requires a Token.';
    return;
  }

  localStorage.setItem('pixel-drawer-gemini-api-key', geminiApiKey.value);
  localStorage.setItem('pixel-drawer-hf-api-key', hfApiKey.value);
  localStorage.setItem('pixel-drawer-default-engine', defaultEngine.value);
  emit('close');
};
</script>

<template>
  <div class="modal-overlay" @click.self="emit('close')">
    <div class="modal-content model-settings">
      <header class="modal-header">
        <h3>AI Model Settings</h3>
        <button class="close-btn" @click="emit('close')">×</button>
      </header>

      <div class="modal-body">
        <div class="input-group">
          <label>Default AI Engine</label>
          <div class="engine-selector">
            <button 
              :class="{ active: defaultEngine === 'gemini' }" 
              @click="defaultEngine = 'gemini'"
            >
              <strong>Google Gemini</strong>
              <span>Requires API Key</span>
            </button>
            <button 
              :class="{ active: defaultEngine === 'huggingface' }" 
              @click="defaultEngine = 'huggingface'"
            >
              <strong>Hugging Face</strong>
              <span>Requires Token</span>
            </button>
            <button 
              :class="{ active: defaultEngine === 'pollinations' }" 
              @click="defaultEngine = 'pollinations'"
            >
              <strong>Pollinations</strong>
              <span>Free / No Key</span>
            </button>
          </div>
        </div>

        <div v-if="defaultEngine === 'gemini'" class="input-group fade-in">
          <label>Gemini API Key <span class="required">*</span></label>
          <input 
            type="password" 
            v-model="geminiApiKey" 
            placeholder="Enter your Gemini Key"
          />
          <p class="help-text">
            Get a free key from <a href="https://aistudio.google.com/app/apikey" target="_blank">Google AI Studio</a>.
          </p>
        </div>

        <div v-if="defaultEngine === 'huggingface'" class="input-group fade-in">
          <label>Hugging Face Token <span class="required">*</span></label>
          <input 
            type="password" 
            v-model="hfApiKey" 
            placeholder="Enter HF Access Token (hf_...)"
          />
          <p class="help-text">
            Get a token from <a href="https://huggingface.co/settings/tokens" target="_blank">HF Settings</a>.
          </p>
        </div>

        <div v-if="defaultEngine === 'pollinations'" class="input-group fade-in info-box">
          <p>Pollinations.ai is used as a fallback engine. It does not require any API Key or configuration.</p>
        </div>

        <div v-if="errorMsg" class="error-msg fade-in">{{ errorMsg }}</div>
      </div>

      <footer class="modal-footer">
        <button class="cancel" @click="emit('close')">Cancel</button>
        <button class="confirm" @click="handleSave">Save Changes</button>
      </footer>
    </div>
  </div>
</template>

<style scoped>
.modal-overlay { 
  position: fixed; top: 0; left: 0; width: 100vw; height: 100vh; 
  background: rgba(0, 0, 0, 0.7); display: flex; justify-content: center; 
  align-items: center; z-index: 2000; 
}

.modal-content { 
  background: #2a2a2a; border-radius: 12px; width: 420px;
  box-shadow: 0 10px 40px rgba(0,0,0,0.6); border: 1px solid #444; 
  color: #eee; display: flex; flex-direction: column; overflow: hidden;
}

.modal-header { 
  padding: 16px 20px; border-bottom: 1px solid #333; 
  display: flex; justify-content: space-between; align-items: center;
}
.modal-header h3 { margin: 0; font-size: 14px; text-transform: uppercase; letter-spacing: 0.1em; color: #aaa; }
.close-btn { background: none; border: none; color: #666; font-size: 24px; cursor: pointer; line-height: 1; }
.close-btn:hover { color: white; }

.modal-body { padding: 24px; }
.modal-footer { padding: 16px 20px; border-top: 1px solid #333; display: flex; justify-content: flex-end; gap: 12px; background: #222; }

.input-group { margin-bottom: 24px; }
label { display: block; margin-bottom: 10px; font-size: 11px; color: #666; text-transform: uppercase; font-weight: bold; }

.engine-selector { display: flex; gap: 10px; }
.engine-selector button { 
  flex: 1; background: #1a1a1a; border: 1px solid #333; padding: 10px; 
  border-radius: 8px; text-align: left; cursor: pointer; transition: all 0.2s;
}
.engine-selector button:hover { border-color: #555; }
.engine-selector button.active { border-color: #007aff; background: #252525; }

.engine-selector strong { display: block; color: #eee; font-size: 12px; margin-bottom: 2px; }
.engine-selector span { font-size: 9px; color: #555; }
.engine-selector button.active strong { color: #007aff; }

.required { color: #ff3b30; }
.error-msg { color: #ff3b30; font-size: 12px; margin-top: -12px; margin-bottom: 12px; font-weight: bold; }
.info-box { background: #1a1a1a; padding: 12px; border-radius: 8px; border-left: 3px solid #007aff; }
.info-box p { margin: 0; font-size: 12px; color: #888; line-height: 1.5; }

input { 
  background: #1a1a1a; border: 1px solid #333; color: white; padding: 12px; 
  border-radius: 6px; width: 100%; outline: none; font-size: 13px;
}
input:focus { border-color: #007aff; }

.help-text { font-size: 11px; color: #555; margin-top: 10px; line-height: 1.5; }
.help-text a { color: #007aff; text-decoration: none; }

button.cancel { background: transparent; color: #888; border: none; cursor: pointer; font-size: 13px; }
button.confirm { background: #007aff; color: white; border: none; padding: 8px 16px; border-radius: 6px; font-weight: bold; cursor: pointer; font-size: 13px; }

.fade-in { animation: fadeIn 0.3s ease-in-out; }
@keyframes fadeIn { from { opacity: 0; transform: translateY(5px); } to { opacity: 1; transform: translateY(0); } }
</style>
