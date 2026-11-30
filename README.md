# Pixel Drawer

A desktop **AI Game Sprite Production & Pixel Art Studio** built with **Tauri v2**, **Rust**, **Vue 3**, **Pinia**, and **Tailwind CSS v4**.

Pixel Drawer combines Hugging Face **Qwen-Image** generation with a local Rust pixelization post-processing studio and a fast pixel art editor designed for fine-tuning sprites and 4-way game characters.

---

## Features

### AI Sprite Workflow (Hugging Face Qwen)
* **Text-to-Sprite**: Powered by `fal-ai/qwen-image-2512` (configurable in Settings) with built-in game art style presets (`16-Bit RPG`, `Platformer`, `Chibi`, `Item/Icon`, `Custom`).
* **Consistent 4-Way Turnaround**: Step-by-step generation using `fal-ai/qwen-image-edit-2511` — generates Front first, then creates consistent Left & Back views from the Front reference, and mirrors Right automatically.
* **Image-to-4-Way**: Upload an existing character sprite and generate the remaining orthogonal views.
* **Post-Process Studio (Local Rust Engine)**:
  * Side-by-side comparison of raw AI output and pixelated result with 4-way animation playback.
  * Real-time controls (recomputed locally in Rust without spending extra AI credits):
    * Target grid size (`24×24`, `32×32`, `48×48`, `64×64`, `96×96`, or custom)
    * Smart corner-sampled background removal + tolerance slider (preserves interior whites)
    * **Median Cut** color quantization (`8`, `16`, `24`, `32`, `64`, or full color)
    * Shape-preserving **Crisp Area** vs **Nearest** downsampling
    * Optional **1px dark sprite outline** & bottom-center baseline alignment

### Pixel Art Editor
* **High-Performance Canvas Engine**: Non-reactive `Uint8ClampedArray` layer buffers, per-layer offscreen canvas caching, event-driven rendering (0% idle CPU), and delta-based Undo/Redo (up to 100 steps).
* **Drawing Tools**: Brush (Bresenham continuous strokes, 1–4px), Eraser, Eyedropper, Bucket Fill, Line, Rectangle, Ellipse, Hand Pan, and Pixel Grid toggle.
* **Selection & Floating Transform**: Marquee Select, Polygon-Fill Lasso Select, Floating Layer move & free-angle rotation, 90° CW rotation, horizontal/vertical flip, copy/paste, and non-destructive cancel.
* **Layers**: Live layer thumbnails, double-click rename, opacity slider, visibility, lock, duplicate, reorder, clear, add/delete.
* **Project & Export**: Compact `.pdr` v2 project format (gzip + lossless PNG layers), Save / Save As, and Nearest-Neighbor PNG export with custom scale factor.

---

## Prerequisites

* **Node.js** 18+ & `npm`
* **Rust** toolchain (`rustup`, `cargo`)
* **Tauri v2** system prerequisites ([Tauri Prerequisites Guide](https://v2.tauri.app/start/prerequisites/))
* **Hugging Face Access Token** with **Inference Providers** permission (and active credits / PRO plan) for AI generation features.

---

## Getting Started

```bash
# 1. Install frontend dependencies
npm install

# 2. Run in development mode (launches Vite + Tauri window)
cargo tauri dev
```

### Build & Type Check

```bash
# TypeScript check + Vite production bundle
npm run build

# Rust workspace check
cargo check

# Build desktop installer bundle
cargo tauri build
```

---

## Keyboard Shortcuts

| Shortcut | Action |
| :--- | :--- |
| `Cmd/Ctrl + N` | New Canvas |
| `Cmd/Ctrl + O` | Open `.pdr` Project |
| `Cmd/Ctrl + S` / `Shift + S` | Save / Save As |
| `Cmd/Ctrl + E` | Export PNG |
| `Cmd/Ctrl + Shift + T` | AI Sprite Generator |
| `Cmd/Ctrl + Z` / `Shift + Z` | Undo / Redo |
| `Cmd/Ctrl + C` / `V` | Copy / Paste Selection |
| `B` / `E` / `I` / `G` | Brush / Eraser / Eyedropper / Fill Bucket |
| `M` / `L` / `H` | Rect Select / Lasso Select / Hand Pan |
| `R` | Rotate Selection 90° CW |
| `Enter` / `Esc` | Commit / Cancel Floating Selection |
| `Delete` / `Backspace` | Delete Selected Pixels |

---

## Project Structure

```text
pixel-drawer/
├── src/                        # Vue 3 + TypeScript + Tailwind CSS v4 frontend
│   ├── engine/
│   │   ├── CanvasEngine.ts     # Non-reactive Uint8ClampedArray pixel core & delta history
│   │   ├── CanvasRenderer.ts   # Event-driven Canvas 2D renderer
│   │   └── pixelUtils.ts       # Geometry, polygon fill, base64 helpers
│   ├── stores/
│   │   ├── projectStore.ts     # Project lifecycle, layers, file I/O, AI bridge
│   │   ├── toolStore.ts        # Active tool, brush size, palette, zoom/pan
│   │   └── uiStore.ts          # Modals & AI progress state
│   ├── components/             # Sidebar, CanvasArea, WelcomeScreen, Post-Process Studio & Modals
│   └── types/index.ts          # Shared TypeScript interfaces
└── src-tauri/                  # Tauri v2 + Rust backend
    └── src/
        ├── main.rs             # Tauri bootstrap & command registration
        ├── models.rs           # CamelCase IPC & PDR v2 schemas
        ├── io.rs               # PDR v2 (gzip + PNG) I/O & PNG export
        ├── imaging.rs          # Compositing, smart bg removal, Median Cut & pixelization
        ├── ai.rs               # Async Hugging Face Router (Qwen) client
        └── menu.rs             # macOS native application menu
```
