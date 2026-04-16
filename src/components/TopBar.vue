<script setup lang="ts">
import { ref } from 'vue';

const props = defineProps<{
  onOpen: () => void;
  onSave: () => void;
  onExport: () => void;
  onUndo: () => void;
  onRedo: () => void;
  onShowResize: () => void;
  onShowImport: () => void;
  onShowNew: () => void;
  onShowTextToPixel: () => void;
  onShowSettings: () => void;
  canUndo: boolean;
  canRedo: boolean;
  hasCanvas: boolean;
}>();

const activeMenu = ref<string | null>(null);

const toggleMenu = (menu: string) => {
  if (activeMenu.value === menu) activeMenu.value = null;
  else activeMenu.value = menu;
};

const closeMenus = () => {
  activeMenu.value = null;
};
</script>

<template>
  <nav class="top-bar" @mouseleave="closeMenus">
    <div class="menu-container">
      <!-- File Menu -->
      <div class="menu-group" :class="{ active: activeMenu === 'file' }">
        <button class="menu-trigger" @click="toggleMenu('file')">File</button>
        <div class="dropdown" v-if="activeMenu === 'file'">
          <div class="menu-item" @click="onShowNew(); closeMenus()">
            <span class="label">New Canvas...</span>
            <span class="shortcut">Cmd+N</span>
          </div>
          <div class="menu-item" @click="onOpen(); closeMenus()">
            <span class="label">Open...</span>
            <span class="shortcut">Cmd+O</span>
          </div>
          <div class="menu-item" @click="onShowTextToPixel(); closeMenus()">
            <span class="label">Text to Pixel Art...</span>
            <span class="shortcut">Cmd+Shift+T</span>
          </div>
          <div class="separator"></div>
          <div class="menu-item" @click="onShowSettings(); closeMenus()">
            <span class="label">Settings...</span>
          </div>
          <div class="separator"></div>
          <div class="menu-item" :class="{ disabled: !hasCanvas }" @click="hasCanvas && onShowImport(); closeMenus()">
            <span class="label">Import Image as Pixel Art...</span>
          </div>
          <div class="separator"></div>
          <div class="menu-item" :class="{ disabled: !hasCanvas }" @click="hasCanvas && onSave(); closeMenus()">
            <span class="label">Save</span>
            <span class="shortcut">Cmd+S</span>
          </div>
          <div class="separator"></div>
          <div class="menu-item" :class="{ disabled: !hasCanvas }" @click="hasCanvas && onShowResize(); closeMenus()">
            <span class="label">Canvas Size...</span>
          </div>
          <div class="separator"></div>
          <div class="menu-item" :class="{ disabled: !hasCanvas }" @click="hasCanvas && onExport(); closeMenus()">
            <span class="label">Export PNG...</span>
            <span class="shortcut">Cmd+E</span>
          </div>
        </div>
      </div>

      <!-- Edit Menu -->
      <div class="menu-group" :class="{ active: activeMenu === 'edit' }">
        <button class="menu-trigger" @click="toggleMenu('edit')">Edit</button>
        <div class="dropdown" v-if="activeMenu === 'edit'">
          <div class="menu-item" :class="{ disabled: !canUndo }" @click="canUndo && onUndo(); closeMenus()">
            <span class="label">Undo</span>
            <span class="shortcut">Cmd+Z</span>
          </div>
          <div class="menu-item" :class="{ disabled: !canRedo }" @click="canRedo && onRedo(); closeMenus()">
            <span class="label">Redo</span>
            <span class="shortcut">Shift+Cmd+Z</span>
          </div>
        </div>
      </div>
    </div>

    <div class="title">Pixel Drawer</div>
    <div class="window-controls"></div>
  </nav>
</template>

<style scoped>
.top-bar {
  height: 32px;
  background-color: #2d2d2d;
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 0 12px;
  border-bottom: 1px solid #1a1a1a;
  z-index: 1000;
}
.menu-container { display: flex; height: 100%; }
.menu-group { position: relative; height: 100%; }
.menu-trigger {
  background: none;
  border: none;
  color: #ccc;
  padding: 0 12px;
  height: 100%;
  font-size: 13px;
  cursor: pointer;
}
.menu-trigger:hover, .menu-group.active .menu-trigger { background-color: #3d3d3d; color: white; }

.dropdown {
  position: absolute;
  top: 100%;
  left: 0;
  background-color: #2d2d2d;
  border: 1px solid #1a1a1a;
  border-top: none;
  min-width: 220px;
  box-shadow: 0 4px 12px rgba(0,0,0,0.5);
  padding: 4px 0;
}
.menu-item {
  display: flex;
  justify-content: space-between;
  padding: 6px 16px;
  font-size: 13px;
  color: #ccc;
  cursor: pointer;
}
.menu-item:hover { background-color: #007aff; color: white; }
.menu-item.disabled { color: #555; cursor: default; }
.menu-item.disabled:hover { background: none; }
.shortcut { color: #666; margin-left: 20px; }
.menu-item:hover .shortcut { color: #cce5ff; }
.separator { height: 1px; background-color: #1a1a1a; margin: 4px 0; }
.title { position: absolute; left: 50%; transform: translateX(-50%); font-size: 12px; color: #888; pointer-events: none; }
</style>
