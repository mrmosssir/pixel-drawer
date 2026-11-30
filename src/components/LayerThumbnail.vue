<script setup lang="ts">
import { ref, onMounted, watch } from 'vue';
import { useProjectStore } from '../stores/projectStore';

const props = defineProps<{
  layerId: string;
}>();

const project = useProjectStore();
const thumbRef = ref<HTMLCanvasElement | null>(null);

const renderThumb = () => {
  const canvas = thumbRef.value;
  if (!canvas) return;
  const ctx = canvas.getContext('2d');
  if (!ctx) return;

  const layer = project.getEngine().getLayer(props.layerId);
  ctx.clearRect(0, 0, canvas.width, canvas.height);
  if (!layer || project.width === 0 || project.height === 0) return;

  const src = layer.getCanvas();
  const scale = Math.min(canvas.width / project.width, canvas.height / project.height);
  const drawW = project.width * scale;
  const drawH = project.height * scale;
  const offX = (canvas.width - drawW) / 2;
  const offY = (canvas.height - drawH) / 2;

  ctx.imageSmoothingEnabled = false;
  ctx.drawImage(src, offX, offY, drawW, drawH);
};

onMounted(renderThumb);
watch(() => [project.renderVersion, project.width, project.height, props.layerId], renderThumb);
</script>

<template>
  <div
    class="h-7 w-7 shrink-0 overflow-hidden rounded border border-zinc-700 bg-[repeating-conic-gradient(#d4d4d8_0%_25%,#ffffff_0%_50%)] bg-[length:8px_8px]"
  >
    <canvas ref="thumbRef" width="28" height="28" class="block h-full w-full" />
  </div>
</template>
