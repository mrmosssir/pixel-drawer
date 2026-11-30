import { defineStore } from 'pinia';
import { ref } from 'vue';
import type { Tool } from '../types';

const DEFAULT_PALETTE = [
  '#000000', '#1d2b53', '#7e2553', '#008751',
  '#ab5236', '#5f574f', '#c2c3c7', '#fff1e8',
  '#ff004d', '#ffa300', '#ffec27', '#00e436',
  '#29adff', '#83769c', '#ff77a8', '#ffccaa',
];

export const useToolStore = defineStore('tool', () => {
  const currentTool = ref<Tool>('brush');
  const currentColor = ref('#000000');
  const brushSize = ref(1);
  const showGrid = ref(true);
  const zoom = ref(1.0);
  const pan = ref({ x: 0, y: 0 });
  const palette = ref<string[]>([...DEFAULT_PALETTE]);

  const setColor = (hex: string) => {
    currentColor.value = hex.toLowerCase();
  };

  const resetView = () => {
    zoom.value = 1.0;
    pan.value = { x: 0, y: 0 };
  };

  return {
    currentTool,
    currentColor,
    brushSize,
    showGrid,
    zoom,
    pan,
    palette,
    setColor,
    resetView,
  };
});
