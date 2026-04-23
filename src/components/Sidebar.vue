<script setup lang="ts">
import type { Tool, Layer, SelectionRect } from '../types';

const props = defineProps<{
  currentTool: Tool;
  currentColor: string;
  zoom: number;
  width: number;
  height: number;
  layers: Layer[];
  activeLayerId: string;
  selectionRect: SelectionRect | null;
  onAddLayer: () => void;
  onRemoveLayer: (id: string) => void;
  onToggleVisibility: (id: string) => void;
  onToggleLock: (id: string) => void;
  onMoveUp: (id: string) => void;
  onMoveDown: (id: string) => void;
  onFlipSelection: (dir: 'horizontal' | 'vertical') => void;
  onRotateSelection: () => void;
  onClearLayer: () => void;
  onStampFloatingSelection: () => void;
  onCancelFloatingSelection: () => void;
  floatingSelection: any | null;
  disabled?: boolean;
}>();

const emit = defineEmits<{
  (e: 'update:currentTool', tool: Tool): void;
  (e: 'update:currentColor', color: string): void;
  (e: 'update:activeLayerId', id: string): void;
  (e: 'update:selectionRect', rect: SelectionRect | null): void;
}>();
</script>

<template>
  <aside class="sidebar" :class="{ 'is-disabled': disabled }">
    <div class="section">
      <label class="section-label">Tools</label>
      <div class="tool-grid">
        <button 
          title="Brush (B)"
          :class="{ active: currentTool === 'brush' }" 
          @click="!disabled && emit('update:currentTool', 'brush')"
        >
          <i class="fas fa-paint-brush"></i>
        </button>
        <button 
          title="Eraser (E)"
          :class="{ active: currentTool === 'eraser' }" 
          @click="!disabled && emit('update:currentTool', 'eraser')"
        >
          <i class="fas fa-eraser"></i>
        </button>
        <button 
          title="Bucket (G)"
          :class="{ active: currentTool === 'bucket' }" 
          @click="!disabled && emit('update:currentTool', 'bucket')"
        >
          <i class="fas fa-fill-drip"></i>
        </button>
        <button 
          title="Hand (H)"
          :class="{ active: currentTool === 'hand' }" 
          @click="!disabled && emit('update:currentTool', 'hand')"
        >
          <i class="fas fa-hand"></i>
        </button>
        <button 
          title="Line"
          :class="{ active: currentTool === 'line' }" 
          @click="!disabled && emit('update:currentTool', 'line')"
        >
          <i class="fas fa-slash"></i>
        </button>
        <button 
          title="Rectangle"
          :class="{ active: currentTool === 'rectangle' }" 
          @click="!disabled && emit('update:currentTool', 'rectangle')"
        >
          <i class="far fa-square"></i>
        </button>
        <button 
          title="Ellipse"
          :class="{ active: currentTool === 'ellipse' }" 
          @click="!disabled && emit('update:currentTool', 'ellipse')"
        >
          <i class="far fa-circle"></i>
        </button>
        <button 
          title="Rect Select (M)"
          :class="{ active: currentTool === 'selection-marquee' || currentTool === 'selection' }" 
          @click="!disabled && emit('update:currentTool', 'selection-marquee')"
        >
          <i class="fas fa-vector-square"></i>
        </button>
        <button 
          title="Lasso Select (L)"
          :class="{ active: currentTool === 'selection-lasso' }" 
          @click="!disabled && emit('update:currentTool', 'selection-lasso')"
        >
          <i class="fas fa-magic"></i>
        </button>
      </div>
    </div>

    <div v-if="selectionRect || floatingSelection" class="section selection-actions">
      <label class="section-label">Selection</label>
      <div v-if="floatingSelection" class="floating-confirm-row">
        <button @click="onStampFloatingSelection" class="confirm-btn" title="Confirm (Enter)">
          <i class="fas fa-check"></i>
        </button>
        <button @click="onCancelFloatingSelection" class="cancel-btn" title="Cancel (Esc)">
          <i class="fas fa-times"></i>
        </button>
      </div>
      <div v-else class="action-grid">
        <button @click="onFlipSelection('horizontal')" title="Flip Horizontal (H)">
          <i class="fas fa-arrows-left-right"></i>
        </button>
        <button @click="onFlipSelection('vertical')" title="Flip Vertical (V)">
          <i class="fas fa-arrows-up-down"></i>
        </button>
        <button @click="onRotateSelection" title="Rotate 90° (R)">
          <i class="fas fa-rotate-right"></i>
        </button>
        <button @click="onClearLayer" title="Clear Pixels (Del)">
          <i class="fas fa-eraser"></i>
        </button>
        <button @click="emit('update:selectionRect', null)" title="Deselect (Esc)">
          <i class="fas fa-times"></i>
        </button>
      </div>
    </div>
    
    <div class="section">
      <label class="section-label">Color</label>
      <div class="color-picker-row">
        <input 
          type="color" 
          :value="currentColor" 
          @input="e => !disabled && emit('update:currentColor', (e.target as HTMLInputElement).value)" 
          :disabled="disabled"
        />
        <span class="color-hex">{{ currentColor.toUpperCase() }}</span>
      </div>
    </div>

    <div class="layers-panel">
      <div class="layers-header">
        <span class="panel-title">LAYERS</span>
      </div>
      
      <div class="layers-list">
        <div 
          v-for="layer in [...layers].reverse()" 
          :key="layer.id" 
          class="layer-item"
          :class="{ active: activeLayerId === layer.id, locked: layer.locked, hidden: !layer.visible }"
          @click="!disabled && emit('update:activeLayerId', layer.id)"
        >
          <div class="layer-main">
            <span 
              class="layer-vis-toggle" 
              @click.stop="!disabled && onToggleVisibility(layer.id)"
              :title="layer.visible ? 'Hide' : 'Show'"
            >
              <i :class="layer.visible ? 'fas fa-eye' : 'fas fa-eye-slash'"></i>
            </span>
            <div class="layer-thumb"></div>
            <span class="layer-name">{{ layer.name }}</span>
            <span 
              v-if="layer.locked"
              class="layer-lock-status" 
              @click.stop="!disabled && onToggleLock(layer.id)"
              title="Locked"
            >
              <i class="fas fa-lock"></i>
            </span>
          </div>
        </div>
      </div>

      <div class="layers-footer">
        <div class="footer-actions">
          <button @click="!disabled && onMoveUp(activeLayerId)" title="Move Up">
            <i class="fas fa-chevron-up"></i>
          </button>
          <button @click="!disabled && onMoveDown(activeLayerId)" title="Move Down">
            <i class="fas fa-chevron-down"></i>
          </button>
          <button @click="!disabled && onClearLayer" title="Clear Layer">
            <i class="fas fa-broom"></i>
          </button>
          <button @click="!disabled && onToggleLock(activeLayerId)" :title="layers.find(l => l.id === activeLayerId)?.locked ? 'Unlock' : 'Lock'">
            <i :class="layers.find(l => l.id === activeLayerId)?.locked ? 'fas fa-lock' : 'fas fa-unlock'"></i>
          </button>
          <button @click="!disabled && onAddLayer" title="New Layer">
            <i class="fas fa-plus"></i>
          </button>
          <button 
            v-if="layers.length > 1"
            @click="!disabled && onRemoveLayer(activeLayerId)" 
            title="Delete Active Layer"
          >
            <i class="fas fa-trash-can"></i>
          </button>
        </div>
      </div>
    </div>

    <div class="info">
      <span>{{ disabled ? '0 x 0' : width + ' x ' + height }}</span>
      <span>{{ disabled ? '0.0' : zoom.toFixed(1) }}x</span>
    </div>
  </aside>
</template>

<style scoped>
.sidebar {
  width: 200px;
  background-color: #383838;
  display: flex;
  flex-direction: column;
  border-right: 1px solid #1a1a1a;
  color: #ccc;
  font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
}

.sidebar.is-disabled {
  filter: grayscale(1);
  opacity: 0.5;
  pointer-events: none;
}

.section {
  padding: 12px;
  border-bottom: 1px solid #282828;
}

.section-label {
  display: block;
  font-size: 10px;
  font-weight: bold;
  margin-bottom: 8px;
  color: #888;
  text-transform: uppercase;
}

.tool-grid {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 4px;
}

.sidebar button {
  background-color: #454545;
  border: 1px solid #222;
  border-radius: 2px;
  cursor: pointer;
  display: flex;
  align-items: center;
  justify-content: center;
  color: #eee;
  transition: all 0.1s;
}

.tool-grid button {
  width: 100%;
  height: 32px;
  font-size: 14px;
}

.action-grid {
  display: grid;
  grid-template-columns: repeat(4, 1fr);
  gap: 4px;
}

.action-grid button {
  height: 28px;
  font-size: 12px;
}

.sidebar button:hover {
  background-color: #505050;
  color: #fff;
}

.sidebar button.active {
  background-color: #007aff;
  border-color: #005bb7;
  color: white;
}

.color-picker-row {
  display: flex;
  align-items: center;
  gap: 10px;
}

input[type="color"] {
  width: 32px;
  height: 32px;
  padding: 0;
  border: 1px solid #1a1a1a;
  background: none;
  cursor: pointer;
}

.color-hex {
  font-size: 11px;
  font-family: monospace;
  color: #888;
}

.layers-panel {
  flex: 1;
  display: flex;
  flex-direction: column;
  background-color: #2b2b2b;
  min-height: 0;
}

.layers-header {
  background-color: #383838;
  padding: 6px 10px;
  border-top: 1px solid #4a4a4a;
  border-bottom: 1px solid #1a1a1a;
}

.panel-title {
  font-size: 10px;
  font-weight: bold;
  letter-spacing: 0.05em;
  color: #999;
}

.layers-list {
  flex: 1;
  overflow-y: auto;
}

.layer-item {
  height: 36px;
  border-bottom: 1px solid #1a1a1a;
  cursor: default;
  display: flex;
  align-items: center;
  padding: 0 4px;
}

.layer-item:hover {
  background-color: #353535;
}

.layer-item.active {
  background-color: #4a4a4a;
  color: white;
  border-left: 3px solid #007aff;
}

.layer-main {
  display: flex;
  align-items: center;
  width: 100%;
  height: 100%;
  gap: 8px;
  padding-left: 4px;
}

.layer-vis-toggle {
  width: 20px;
  text-align: center;
  font-size: 12px;
  cursor: pointer;
  color: #666;
}

.layer-item.active .layer-vis-toggle {
  color: #ccc;
}

.layer-vis-toggle:hover {
  color: #fff;
}

.layer-thumb {
  width: 28px;
  height: 22px;
  background-color: #eee;
  background-image: linear-gradient(45deg, #ccc 25%, transparent 25%), 
                    linear-gradient(-45deg, #ccc 25%, transparent 25%), 
                    linear-gradient(45deg, transparent 75%, #ccc 75%), 
                    linear-gradient(-45deg, transparent 75%, #ccc 75%);
  background-size: 4px 4px;
  background-position: 0 0, 0 2px, 2px -2px, -2px 0px;
  border: 1px solid #111;
  border-radius: 2px;
}

.layer-name {
  flex: 1;
  font-size: 12px;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
  color: #aaa;
}

.layer-item.active .layer-name {
  color: #fff;
}

.layer-lock-status {
  font-size: 11px;
  margin-right: 8px;
  color: #888;
}

.layer-item.hidden .layer-name {
  opacity: 0.3;
}

.layers-footer {
  background-color: #383838;
  padding: 4px 8px;
  border-top: 1px solid #1a1a1a;
}

.footer-actions {
  display: flex;
  justify-content: flex-end;
  gap: 4px;
}

.footer-actions button {
  width: 28px;
  height: 28px;
  background: transparent;
  border: none;
  font-size: 12px;
  color: #aaa;
  border-radius: 3px;
}

.footer-actions button:hover {
  background: #4a4a4a;
  color: #fff;
}

.info {
  background-color: #282828;
  padding: 6px 12px;
  font-size: 10px;
  display: flex;
  justify-content: space-between;
  color: #666;
  border-top: 1px solid #1a1a1a;
}
</style>
