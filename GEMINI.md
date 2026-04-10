# Pixel Drawer Project Documentation

## 1. Project Overview (專案概述)

Pixel Drawer 是一款基於 **Tauri v2** 與 **Vue 3** 構建的專業級像素繪圖桌面應用程式。本專案結合了 Rust 後端的高效檔案處理與 Vue 3 前端的現代化 UI 架構，提供流暢、跨平台且符合專業創作習慣的像素藝術環境。

## 2. Requirements Specifications (需求規格)

### 2.1 Core Features (核心功能)
*   **Drawing Tools**:
    *   **Brush (筆刷)**：精準像素塗鴉。
    *   **Eraser (橡皮擦)**：透明化像素處理。
    *   **Bucket Fill (油漆桶)**：基於 Flood Fill 演算法的封閉區域快速填充。
    *   **Hand Tool (移動)**：自由平移畫布檢視。
    *   **Selection Tool (選區)**：支援矩形選取、像素塊移動、複製 (`Cmd+C`)、貼上 (`Cmd+V`)、翻轉（水平/垂直）及 90 度旋轉。
*   **Layer System (圖層系統)**:
    *   支援多圖層疊加、隱藏、鎖定。
    *   支援圖層排序調整（上移/下移）。
    *   專用的 Photoshop 風格圖層面板。
*   **History System (撤銷/重做)**:
    *   支援最高 **50 步** 的歷史紀錄堆疊。
    *   完整紀錄圖層像素、圖層狀態、活躍圖層及選區範圍。
    *   快捷鍵：`Cmd/Ctrl + Z` 與 `Shift + Cmd/Ctrl + Z`。
*   **Canvas Interaction**:
    *   **動態縮放**：滑鼠滾輪支援 0.1x 至 50.0x 縮放。
    *   **選區視覺化**：具備動畫感的「行軍蟻 (Marching Ants)」虛線選取框。
    *   **自動置中**：畫板隨視窗大小動態調整。
*   **File Operations**:
    *   **Open (開啟)**：讀取 `.pdr` JSON 專案檔（包含完整圖層結構）。
    *   **Save (儲存)**：即時儲存進度至專案檔。
    *   **Export (匯出)**：支援多圖層合成的 1:1 PNG 匯出。

## 3. Technical Architecture (技術架構)

### 3.1 Tech Stack (技術棧)
*   **Frontend**: Vue 3 (Composition API), TypeScript, Vite, HTML5 Canvas API.
*   **Icons**: FontAwesome 6 (Free Desktop Icons).
*   **Backend**: Rust (Edition 2021), Tauri v2.
*   **Shared**: `common` crate (Rust 資料結構共享，定義了 Layer 與 Canvas 結構)。

### 3.2 Modular Structure (模組結構)
*   **`src/composables/useEditor.ts`**: 核心邏輯層。管理圖層資料、選區狀態、剪貼簿、歷史紀錄與座標運算。
*   **`src/components/`**: 視圖組件層。
    *   `TopBar.vue`: 自訂工作列（Windows/Linux）。
    *   `Sidebar.vue`: 200px 寬的專業面板，整合工具箱與圖層管理區。
    *   `CanvasArea.vue`: 高效能 Canvas 渲染核心。負責疊加渲染所有可見圖層及選區視覺效果。
*   **`common/src/lib.rs`**: 共享核心。實作了圖層合成 (Compositing) 演算法。

## 4. Development Standards (開發規範)

### 4.1 Commands
*   **初始化**: `npm install`
*   **開發啟動**: `cargo tauri dev`
*   **權限重置**: `sudo chown -R $(whoami) . && chmod -R 755 .`

### 4.2 Guidelines
*   **圖層操作**: 所有對像素或圖層結構的修改（如移動、隱藏）必須觸發 `saveHistory()`。
*   **選區狀態**: `selectionRect` 應與歷史紀錄同步，以便在 Undo 時恢復選取範圍。
*   **渲染邏輯**: Canvas 渲染應遍歷 `canvasData.layers` 並根據 `visible` 狀態由底往上繪製。
*   **型別定義**: 必須同步更新 `common/src/lib.rs` 與 `src/types/index.ts` 以確保前後端資料交換一致。

## 5. Future Roadmap (未來規劃)
*   [ ] **圖層混合模式 (Blending Modes)**：支援正片疊底、濾色等混合效果。
*   [ ] **自定義快捷鍵**：提供介面供使用者修改操作習慣。
*   [ ] **形狀工具**：直線、矩形、圓形等幾何繪製支援。
*   [ ] **動畫支援**：基於圖層或框架的像素動畫編輯功能。
