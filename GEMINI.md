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
    *   **Shape Tools**: 支援直線、矩形、圓形 preview 渲染。
*   **Layer System (圖層系統)**:
    *   支援多圖層疊加、隱藏、鎖定。
    *   支援圖層排序調整（上移/下移）。
    *   專用的 Photoshop 風格圖層面板。
*   **History & Safety (撤銷與安全)**:
    *   **History**: 支援最高 **50 步** 的撤銷重做。
    *   **Dirty Tracking**: 自動追蹤未儲存變更，在關閉檔案或切換專案時透過 **Tauri 原生對話框** 強制提示。
*   **Canvas & Export Logic**:
    *   **Output-Oriented**: 建立檔案時以「最終輸出尺寸」與「單格像素大小」為準，自動換算邏輯格數。
    *   **Pixel Scale**: 畫布內建 `pixelScale` 屬性，確保匯出圖片 100% 銳利縮放。
    *   **動態縮放**：滑鼠滾輪支援 0.1x 至 50.0x 縮放。
*   **File Operations**:
    *   **New/Open/Save**: 支援專屬 `.pdr` JSON 專案檔。
    *   **Import**: 支援圖片轉像素圖，可自定義轉換後的目標解析度。
    *   **Export**: 支援多圖層合成的 PNG 匯出，自動套用內建縮放倍率。

## 3. Technical Architecture (技術架構)

### 3.1 Tech Stack (技術棧)
*   **Frontend**: Vue 3 (Composition API), TypeScript, Vite, HTML5 Canvas API.
*   **Backend**: Rust (Edition 2021), Tauri v2.
*   **Plugins**: `@tauri-apps/plugin-dialog` (原生對話框處理)。
*   **Shared**: `common` crate (定義了 Layer、Canvas 與 `pixel_scale` 結構)。

### 3.2 Modular Structure (模組結構)
*   **`src/composables/useEditor.ts`**: 核心邏輯層。管理 `canvasData` (Nullable)、`isDirty` 狀態、選區與歷史紀錄。
*   **`src/components/`**: 視圖組件層。
    *   `TopBar.vue`: 自定義工作列（macOS 下自動隱藏以使用系統選單）。
    *   `Sidebar.vue`: 整合工具箱與圖層區，無畫布時自動進入 `disabled` 狀態。
    *   `NewFileModal.vue` / `ImportModal.vue`: 處理輸出尺寸與格點換算。
*   **`common/src/lib.rs`**: 實作了帶有 `pixel_scale` 的合成演算法。

## 4. Development Standards (開發規範)

### 4.1 Commands
*   **初始化**: `npm install`
*   **開發啟動**: `cargo tauri dev`
*   **權限重置**: `sudo chown -R $(whoami) . && chmod -R 755 .`

### 4.2 Guidelines
*   **安全操作**: 所有開啟新檔 (New)、讀取 (Open) 或匯入 (Import) 動作前必須呼叫 `safeProceed()` 檢查。
*   **狀態連動**: 無畫布 (`canvasData === null`) 時，側邊欄必須維持 `disabled` 且主區域顯示空白占位。
*   **型別同步**: 必須同步更新 `common/src/lib.rs` 與 `src/types/index.ts`（特別是 `CanvasData` 結構）。

## 5. Future Roadmap (未來規劃)
*   [ ] **圖層混合模式 (Blending Modes)**：支援正片疊底、濾色等混合效果。
*   [ ] **自定義快捷鍵**：提供介面供使用者修改操作習慣。
*   [ ] **動畫支援**：基於圖層或框架的像素動畫編輯功能。
