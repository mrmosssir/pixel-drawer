<script setup lang="ts">
import { ref, computed } from 'vue';
import {
  Brush,
  Eraser,
  Pipette,
  PaintBucket,
  Slash,
  Square,
  Circle,
  BoxSelect,
  Lasso,
  Hand,
  Grid3x3,
  FlipHorizontal2,
  FlipVertical2,
  RotateCw,
  Trash2,
  Check,
  X,
  Eye,
  EyeOff,
  Lock,
  Unlock,
  ChevronUp,
  ChevronDown,
  Copy,
  Plus,
  Sparkles,
} from 'lucide-vue-next';
import { useProjectStore } from '../stores/projectStore';
import { useToolStore } from '../stores/toolStore';
import type { Tool } from '../types';
import LayerThumbnail from './LayerThumbnail.vue';

const project = useProjectStore();
const tool = useToolStore();

const editingLayerId = ref<string | null>(null);
const editingLayerName = ref('');

const tools: { id: Tool; label: string; shortcut: string; icon: any }[] = [
  { id: 'brush', label: 'Brush', shortcut: 'B', icon: Brush },
  { id: 'eraser', label: 'Eraser', shortcut: 'E', icon: Eraser },
  { id: 'eyedropper', label: 'Eyedropper', shortcut: 'I', icon: Pipette },
  { id: 'bucket', label: 'Fill Bucket', shortcut: 'G', icon: PaintBucket },
  { id: 'line', label: 'Line', shortcut: '', icon: Slash },
  { id: 'rectangle', label: 'Rectangle', shortcut: '', icon: Square },
  { id: 'ellipse', label: 'Ellipse', shortcut: '', icon: Circle },
  { id: 'selection-marquee', label: 'Rect Select', shortcut: 'M', icon: BoxSelect },
  { id: 'selection-lasso', label: 'Lasso Select', shortcut: 'L', icon: Lasso },
  { id: 'hand', label: 'Pan Hand', shortcut: 'H', icon: Hand },
];

const reversedLayers = computed(() => [...project.layersMeta].reverse());
const activeLayerMeta = computed(() =>
  project.layersMeta.find((l) => l.id === project.activeLayerId),
);

const startRename = (id: string, currentName: string) => {
  editingLayerId.value = id;
  editingLayerName.value = currentName;
};

const finishRename = (id: string) => {
  if (editingLayerId.value === id) {
    project.renameLayer(id, editingLayerName.value);
    editingLayerId.value = null;
  }
};
</script>

<template>
  <aside
    class="flex w-60 shrink-0 flex-col border-r border-zinc-800 bg-surface-900 text-zinc-200 transition-opacity"
    :class="{ 'pointer-events-none opacity-40 grayscale': !project.hasCanvas }"
  >
    <!-- Tools Section -->
    <section class="border-b border-zinc-800 p-3">
      <div class="mb-2 flex items-center justify-between">
        <span class="text-[10px] font-semibold tracking-wider text-zinc-400 uppercase">Tools</span>
        <button
          type="button"
          class="flex items-center gap-1 rounded px-1.5 py-0.5 text-[10px] transition-colors"
          :class="
            tool.showGrid
              ? 'bg-blue-500/20 text-blue-400'
              : 'bg-surface-800 text-zinc-400 hover:text-zinc-200'
          "
          title="Toggle Pixel Grid"
          @click="tool.showGrid = !tool.showGrid"
        >
          <Grid3x3 class="h-3 w-3" />
          Grid
        </button>
      </div>

      <div class="grid grid-cols-5 gap-1">
        <button
          v-for="t in tools"
          :key="t.id"
          type="button"
          class="flex h-8 items-center justify-center rounded border transition-colors"
          :class="
            tool.currentTool === t.id
              ? 'border-blue-500 bg-blue-600 text-white shadow-sm'
              : 'border-zinc-700/70 bg-surface-800 text-zinc-300 hover:bg-surface-750 hover:text-white'
          "
          :title="t.shortcut ? `${t.label} (${t.shortcut})` : t.label"
          @click="tool.currentTool = t.id"
        >
          <component :is="t.icon" class="h-4 w-4" />
        </button>
      </div>

      <!-- Brush Size -->
      <div
        v-if="tool.currentTool === 'brush' || tool.currentTool === 'eraser'"
        class="mt-2.5 flex items-center justify-between gap-2"
      >
        <span class="text-[11px] text-zinc-400">Size</span>
        <div class="flex gap-1">
          <button
            v-for="s in [1, 2, 3, 4]"
            :key="s"
            type="button"
            class="h-6 w-6 rounded text-[11px] font-medium transition-colors"
            :class="
              tool.brushSize === s
                ? 'bg-blue-600 text-white'
                : 'bg-surface-800 text-zinc-400 hover:bg-surface-750 hover:text-white'
            "
            @click="tool.brushSize = s"
          >
            {{ s }}
          </button>
        </div>
      </div>
    </section>

    <!-- Selection / Floating Transform Actions -->
    <section
      v-if="project.hasSelection || project.hasFloatingSelection"
      class="border-b border-zinc-800 bg-blue-950/20 p-3"
    >
      <div class="mb-2 flex items-center justify-between">
        <span class="text-[10px] font-semibold tracking-wider text-blue-400 uppercase">
          {{ project.hasFloatingSelection ? 'Transform' : 'Selection' }}
        </span>
      </div>

      <div class="grid grid-cols-5 gap-1">
        <button
          type="button"
          class="flex h-7 items-center justify-center rounded border border-zinc-700 bg-surface-800 text-zinc-200 hover:bg-surface-700"
          title="Flip Horizontal"
          @click="project.flipSelection('horizontal')"
        >
          <FlipHorizontal2 class="h-3.5 w-3.5" />
        </button>
        <button
          type="button"
          class="flex h-7 items-center justify-center rounded border border-zinc-700 bg-surface-800 text-zinc-200 hover:bg-surface-700"
          title="Flip Vertical"
          @click="project.flipSelection('vertical')"
        >
          <FlipVertical2 class="h-3.5 w-3.5" />
        </button>
        <button
          type="button"
          class="flex h-7 items-center justify-center rounded border border-zinc-700 bg-surface-800 text-zinc-200 hover:bg-surface-700"
          title="Rotate 90° CW"
          @click="project.rotateSelection90()"
        >
          <RotateCw class="h-3.5 w-3.5" />
        </button>
        <button
          type="button"
          class="flex h-7 items-center justify-center rounded border border-zinc-700 bg-surface-800 text-zinc-200 hover:bg-red-600/80 hover:text-white"
          title="Delete Selected Pixels (Del)"
          @click="project.deleteSelectedPixels()"
        >
          <Trash2 class="h-3.5 w-3.5" />
        </button>
        <button
          v-if="!project.hasFloatingSelection"
          type="button"
          class="flex h-7 items-center justify-center rounded border border-zinc-700 bg-surface-800 text-zinc-200 hover:bg-surface-700"
          title="Deselect (Esc)"
          @click="project.clearSelection()"
        >
          <X class="h-3.5 w-3.5" />
        </button>
      </div>

      <div v-if="project.hasFloatingSelection" class="mt-2 grid grid-cols-2 gap-1.5">
        <button
          type="button"
          class="flex h-7 items-center justify-center gap-1 rounded bg-emerald-600 text-xs font-medium text-white hover:bg-emerald-500"
          title="Commit (Enter)"
          @click="project.stampFloatingSelection()"
        >
          <Check class="h-3.5 w-3.5" /> Commit
        </button>
        <button
          type="button"
          class="flex h-7 items-center justify-center gap-1 rounded bg-zinc-700 text-xs font-medium text-zinc-200 hover:bg-zinc-600"
          title="Cancel (Esc)"
          @click="project.cancelFloatingSelection()"
        >
          <X class="h-3.5 w-3.5" /> Cancel
        </button>
      </div>
    </section>

    <!-- Color & Palette Section -->
    <section class="border-b border-zinc-800 p-3">
      <div class="mb-2 flex items-center justify-between">
        <span class="text-[10px] font-semibold tracking-wider text-zinc-400 uppercase">Color</span>
        <span class="font-mono text-[11px] text-zinc-400">{{ tool.currentColor.toUpperCase() }}</span>
      </div>

      <div class="mb-2.5 flex items-center gap-2">
        <input
          type="color"
          :value="tool.currentColor"
          class="h-8 w-10 cursor-pointer rounded border border-zinc-700 bg-transparent p-0"
          @input="(e) => tool.setColor((e.target as HTMLInputElement).value)"
        />
        <div class="grid flex-1 grid-cols-8 gap-1">
          <button
            v-for="swatch in tool.palette"
            :key="swatch"
            type="button"
            class="h-4 w-full rounded-sm border transition-transform hover:scale-110"
            :class="
              tool.currentColor.toLowerCase() === swatch.toLowerCase()
                ? 'border-white ring-1 ring-blue-500'
                : 'border-zinc-700/80'
            "
            :style="{ backgroundColor: swatch }"
            :title="swatch"
            @click="tool.setColor(swatch)"
          />
        </div>
      </div>
    </section>

    <!-- Layers Panel -->
    <section class="flex min-h-0 flex-1 flex-col bg-surface-950/40">
      <div class="flex items-center justify-between border-b border-zinc-800 bg-surface-900 px-3 py-2">
        <span class="text-[10px] font-semibold tracking-wider text-zinc-400 uppercase">Layers</span>
        <span class="text-[10px] text-zinc-500">{{ project.layersMeta.length }}</span>
      </div>

      <!-- Active Layer Opacity -->
      <div
        v-if="activeLayerMeta"
        class="flex items-center gap-2 border-b border-zinc-800/80 bg-surface-900/60 px-3 py-1.5"
      >
        <span class="text-[10px] text-zinc-400">Opacity</span>
        <input
          type="range"
          min="0"
          max="100"
          :value="Math.round(activeLayerMeta.opacity * 100)"
          class="h-1 flex-1 accent-blue-500"
          @input="
            (e) =>
              project.setLayerOpacity(
                activeLayerMeta!.id,
                Number((e.target as HTMLInputElement).value) / 100,
              )
          "
        />
        <span class="w-7 text-right font-mono text-[10px] text-zinc-400">
          {{ Math.round(activeLayerMeta.opacity * 100) }}%
        </span>
      </div>

      <!-- Layer List -->
      <div class="flex-1 overflow-y-auto">
        <div
          v-for="layer in reversedLayers"
          :key="layer.id"
          class="flex items-center gap-2 border-b border-zinc-800/60 px-2 py-1.5 transition-colors"
          :class="[
            project.activeLayerId === layer.id
              ? 'border-l-2 border-l-blue-500 bg-surface-800 text-white'
              : 'hover:bg-surface-850 text-zinc-300',
            !layer.visible ? 'opacity-50' : '',
          ]"
          @click="project.setActiveLayer(layer.id)"
        >
          <button
            type="button"
            class="flex h-5 w-5 shrink-0 items-center justify-center rounded text-zinc-400 hover:bg-surface-700 hover:text-white"
            :title="layer.visible ? 'Hide Layer' : 'Show Layer'"
            @click.stop="project.toggleLayerVisibility(layer.id)"
          >
            <Eye v-if="layer.visible" class="h-3.5 w-3.5" />
            <EyeOff v-else class="h-3.5 w-3.5 text-zinc-600" />
          </button>

          <LayerThumbnail :layerId="layer.id" />

          <div class="min-w-0 flex-1" @dblclick.stop="startRename(layer.id, layer.name)">
            <input
              v-if="editingLayerId === layer.id"
              v-model="editingLayerName"
              type="text"
              class="w-full rounded border border-blue-500 bg-surface-950 px-1 py-0.5 text-xs text-white outline-none"
              autofocus
              @blur="finishRename(layer.id)"
              @keydown.enter="finishRename(layer.id)"
              @keydown.escape="editingLayerId = null"
              @click.stop
            />
            <span v-else class="block truncate text-xs" :title="`${layer.name} (Double-click to rename)`">
              {{ layer.name }}
            </span>
          </div>

          <button
            v-if="layer.locked"
            type="button"
            class="flex h-5 w-5 shrink-0 items-center justify-center text-amber-400 hover:text-amber-300"
            title="Unlock Layer"
            @click.stop="project.toggleLayerLock(layer.id)"
          >
            <Lock class="h-3 w-3" />
          </button>
        </div>
      </div>

      <!-- Layer Footer Actions -->
      <div class="flex items-center justify-between border-t border-zinc-800 bg-surface-900 px-2 py-1.5">
        <div class="flex items-center gap-0.5">
          <button
            type="button"
            class="flex h-7 w-7 items-center justify-center rounded text-zinc-400 hover:bg-surface-750 hover:text-white"
            title="Move Layer Up"
            @click="project.moveLayerUp(project.activeLayerId)"
          >
            <ChevronUp class="h-3.5 w-3.5" />
          </button>
          <button
            type="button"
            class="flex h-7 w-7 items-center justify-center rounded text-zinc-400 hover:bg-surface-750 hover:text-white"
            title="Move Layer Down"
            @click="project.moveLayerDown(project.activeLayerId)"
          >
            <ChevronDown class="h-3.5 w-3.5" />
          </button>
          <button
            type="button"
            class="flex h-7 w-7 items-center justify-center rounded text-zinc-400 hover:bg-surface-750 hover:text-white"
            title="Duplicate Layer"
            @click="project.duplicateLayer(project.activeLayerId)"
          >
            <Copy class="h-3.5 w-3.5" />
          </button>
          <button
            type="button"
            class="flex h-7 w-7 items-center justify-center rounded text-zinc-400 hover:bg-surface-750 hover:text-white"
            :title="activeLayerMeta?.locked ? 'Unlock Layer' : 'Lock Layer'"
            @click="project.toggleLayerLock(project.activeLayerId)"
          >
            <Lock v-if="activeLayerMeta?.locked" class="h-3.5 w-3.5 text-amber-400" />
            <Unlock v-else class="h-3.5 w-3.5" />
          </button>
          <button
            type="button"
            class="flex h-7 w-7 items-center justify-center rounded text-zinc-400 hover:bg-surface-750 hover:text-white"
            title="Clear Layer Pixels"
            @click="project.clearActiveLayer()"
          >
            <Sparkles class="h-3.5 w-3.5" />
          </button>
        </div>

        <div class="flex items-center gap-0.5">
          <button
            type="button"
            class="flex h-7 w-7 items-center justify-center rounded text-zinc-300 hover:bg-blue-600 hover:text-white"
            title="New Layer"
            @click="project.addLayer()"
          >
            <Plus class="h-4 w-4" />
          </button>
          <button
            v-if="project.layersMeta.length > 1"
            type="button"
            class="flex h-7 w-7 items-center justify-center rounded text-zinc-400 hover:bg-red-600/80 hover:text-white"
            title="Delete Active Layer"
            @click="project.removeLayer(project.activeLayerId)"
          >
            <Trash2 class="h-3.5 w-3.5" />
          </button>
        </div>
      </div>
    </section>

    <!-- Canvas Info Bar -->
    <footer class="flex items-center justify-between border-t border-zinc-800 bg-surface-950 px-3 py-1.5 font-mono text-[10px] text-zinc-500">
      <span>{{ project.hasCanvas ? `${project.width} × ${project.height} px` : 'No Canvas' }}</span>
      <button
        type="button"
        class="hover:text-zinc-300"
        title="Reset Zoom & Pan"
        @click="tool.resetView()"
      >
        {{ project.hasCanvas ? `${Math.round(tool.zoom * 100)}%` : '0%' }}
      </button>
    </footer>
  </aside>
</template>
