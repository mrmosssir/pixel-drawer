<script setup lang="ts">
import { ref, onMounted } from 'vue';

const props = defineProps<{
  onOpen: () => void;
  onSave: () => void;
  onExport: () => void;
  onUndo: () => void;
  onRedo: () => void;
  onShowResize: () => void;
  onShowImport: () => void;
  canUndo: boolean;
  canRedo: boolean;
}>();

const activeDropdown = ref<string | null>(null);

const toggleDropdown = (name: string) => {
  activeDropdown.value = activeDropdown.value === name ? null : name;
};

onMounted(() => {
  window.addEventListener('click', (e) => {
    if (!(e.target as HTMLElement).closest('.menu-title')) {
      activeDropdown.value = null;
    }
  });
});
</script>

<template>
  <header class="top-bar">
    <div class="brand">PD</div>
    <div class="menu-bar">
      <!-- File Menu -->
      <div class="menu-group">
        <div 
          class="menu-title" 
          :class="{ active: activeDropdown === 'file' }"
          @click.stop="toggleDropdown('file')"
        >
          File
        </div>
        <div v-if="activeDropdown === 'file'" class="dropdown">
          <div class="menu-item" @click="onOpen">
            <span class="label">Open...</span>
            <span class="shortcut">⌘O</span>
          </div>
          <div class="menu-item" @click="onShowImport">
            <span class="label">Import Image as Pixel Art...</span>
          </div>
          <div class="menu-item" @click="onSave">
            <span class="label">Save</span>
            <span class="shortcut">⌘S</span>
          </div>
          <hr />
          <div class="menu-item" @click="onShowResize">
            <span class="label">Canvas Size...</span>
          </div>
          <hr />
          <div class="menu-item" @click="onExport">
            <span class="label">Export PNG...</span>
            <span class="shortcut">⌘E</span>
          </div>
        </div>
      </div>

      <!-- Edit Menu -->
      <div class="menu-group">
        <div 
          class="menu-title" 
          :class="{ active: activeDropdown === 'edit' }"
          @click.stop="toggleDropdown('edit')"
        >
          Edit
        </div>
        <div v-if="activeDropdown === 'edit'" class="dropdown">
          <div class="menu-item" :class="{ disabled: !canUndo }" @click="canUndo && onUndo()">
            <span class="label">Undo</span>
            <span class="shortcut">⌘Z</span>
          </div>
          <div class="menu-item" :class="{ disabled: !canRedo }" @click="canRedo && onRedo()">
            <span class="label">Redo</span>
            <span class="shortcut">⇧⌘Z</span>
          </div>
        </div>
      </div>

      <div class="menu-group">
        <div class="menu-title">View</div>
      </div>
    </div>
  </header>
</template>

<style scoped>
.top-bar {
  height: 32px;
  background-color: #2d2d2d;
  border-bottom: 1px solid #1a1a1a;
  display: flex;
  align-items: center;
  padding: 0 10px;
  z-index: 100;
}
.brand {
  font-weight: 900;
  color: #007aff;
  font-size: 14px;
  margin-right: 15px;
}
.menu-bar {
  display: flex;
  height: 100%;
}
.menu-group {
  position: relative;
  height: 100%;
}
.menu-title {
  color: #ccc;
  padding: 0 12px;
  height: 100%;
  display: flex;
  align-items: center;
  font-size: 12px;
  cursor: default;
}
.menu-title:hover, .menu-title.active {
  background-color: #3d3d3d;
  color: white;
}
.dropdown {
  position: absolute;
  top: 100%;
  left: 0;
  background-color: #2d2d2d;
  border: 1px solid #1a1a1a;
  box-shadow: 0 4px 12px rgba(0,0,0,0.5);
  min-width: 180px;
  padding: 4px 0;
  border-radius: 0 0 4px 4px;
}
.menu-item {
  display: flex;
  justify-content: space-between;
  align-items: center;
  padding: 6px 15px;
  color: #ddd;
  font-size: 12px;
  cursor: default;
}
.menu-item:not(.disabled):hover {
  background-color: #007aff;
  color: white;
}
.menu-item.disabled {
  opacity: 0.3;
  cursor: not-allowed;
}
.menu-item .shortcut {
  font-size: 10px;
  opacity: 0.5;
  margin-left: 20px;
}
hr {
  border: 0;
  border-top: 1px solid #444;
  margin: 4px 0;
}
</style>
