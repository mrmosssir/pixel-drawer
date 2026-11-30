# Pixel Drawer Project Documentation (v0.2)

## 1. Project Overview (專案概述)

Pixel Drawer 是一款基於 **Tauri v2**、**Rust** 與 **Vue 3** 構建的桌面級 **AI 遊戲角色 Sprite 生產與像素畫編輯工具**。本專案以「AI 生成遊戲角色與 4 方向素材 → 本地即時像素化校正 → 專業像素畫微調」為核心工作流，結合 Rust 原生影像處理效能與現代化前端編輯體驗。

## 2. Tech Stack (技術棧)

* **Desktop & Backend**: Tauri v2, Rust (2021), `tokio`, `reqwest` (async + rustls), `image`, `flate2`, `tauri-plugin-dialog`
* **Frontend**: Vue 3.5, TypeScript 5.7, Vite 6, Pinia 3, Tailwind CSS v4, Lucide Icons (`lucide-vue-next`)
* **Type Checking**: `vue-tsc` v2 (`npm run typecheck` / `npm run build`)

## 3. Architecture (系統架構)

### 3.1 Hybrid Split Architecture (前後端職責分離)
* **前端高頻互動引擎**（[src/engine/CanvasEngine.ts](file:///Users/egbert_hou/Documents/Repository/pixel-drawer/src/engine/CanvasEngine.ts)、[src/engine/CanvasRenderer.ts](file:///Users/egbert_hou/Documents/Repository/pixel-drawer/src/engine/CanvasRenderer.ts)）：
  * 像素資料以非響應式的 **`Uint8ClampedArray`**（每像素 4 bytes RGBA）儲存於 Vue Reactive Proxy 之外，避免大量物件 Proxy 效能耗損。
  * 每圖層快取獨立 `<canvas>`，搭配 `CanvasPattern` 棋盤格與事件驅動按需重繪（閒置 0% CPU，僅在選區虛線流動時啟用 RAF）。
  * **區域差異式 Undo/Redo**：最高支援 100 步，僅記錄受影響圖層的最小變動矩形 `ImageData` 或結構快照。
* **Pinia 狀態分層**（`src/stores/`）：
  * `projectStore.ts`：包裝 `CanvasEngine`，僅對 Vue 暴露輕量 metadata（尺寸、圖層清單、髒標記、renderVersion）與檔案/AI IPC 呼叫。
  * `toolStore.ts`：工具、筆刷尺寸、色盤、格線開關、縮放與平移。
  * `uiStore.ts`：Modal 狀態、OS 偵測、AI 進度與待校正原圖佇列。
* **Rust 後端模組化**（`src-tauri/src/`）：
  * `models.rs`：統一 `#[serde(rename_all = "camelCase")]` 資料契約，圖層像素透過 Base64 原始 RGBA bytes 傳輸。
  * `io.rs`：`.pdr` v2 專案檔讀寫（gzip 壓縮 JSON + 每圖層無損 PNG）、PNG 縮放匯出、本地圖片讀取。
  * `imaging.rs`：Porter-Duff 圖層合成、智慧四角取樣去背、形狀保留下採樣（Crisp Area / Nearest）、Median Cut 調色盤量化、腳底基準線對齊與 1px 深色外框描邊。
  * `ai.rs`：純 Hugging Face Router 非同步呼叫層（支援 `fal-ai` queue polling + `response_url` 與 `hf-inference`）。
  * `menu.rs`：macOS 原生系統選單與事件派發。

### 3.2 AI Sprite Pipeline (兩階段 AI 生成與像素化管線)
1. **模型策略（Hugging Face Qwen 專屬）**：
   * **Text-to-Image**：預設 `fal-ai/qwen-image-2512`（可於設定中自訂 Model ID，亦相容 `Qwen/Qwen-Image-2.1` 等 HF 模型）。
   * **Image-to-Image / 4-Way Turnaround**：預設 `fal-ai/qwen-image-edit-2511`。
   * **分步角色一致性生成**：4 方向模式先產出單一置中正面（Front）角色，再以正面圖作為參考呼叫 `qwen-image-edit-2511` 分別生成側面（Left）與背面（Back），最後自動水平鏡像產出右側（Right），徹底避免三聯畫盲切錯位問題。
   * 內建 5 種遊戲素材風格 Prompt 模板（`16-Bit RPG`、`Platformer`、`Chibi`、`Item/Icon`、`Custom`）。
2. **Post-Process Studio（本地即時校正工作台）**（[src/components/AiPostProcessModal.vue](file:///Users/egbert_hou/Documents/Repository/pixel-drawer/src/components/AiPostProcessModal.vue)）：
   * AI 生成或匯入本地圖片後，會先進入校正工作台並排檢視原圖與像素結果。
   * 透過 Rust `process_raw_sprites` 本地即時調整：目標網格尺寸、智慧去背開關與容差、Median Cut 調色盤色數（8~64 色或全彩）、下採樣演算法、1px 外框描邊、縮放填滿比例與 4 方向循環預覽，不消耗額外 AI 額度。

### 3.3 Core Editor Features (核心繪圖工具)
* **繪圖工具**：筆刷（Bresenham 連續插值 + 1~4px 尺寸）、橡皮擦、吸色器（Eyedropper）、油漆桶（Flood Fill）、直線/矩形/橢圓即時預覽、手掌平移。
* **選區與變形**：矩形選區（Marquee）、真多邊形填充套索（Lasso）、浮動圖層（提取/移動/自由旋轉/90° 旋轉/水平與垂直翻轉/Enter 確認/Esc 還原取消）、複製貼上與刪除。
* **圖層系統**：即時圖層縮圖預覽、雙擊改名、透明度滑桿、顯示/隱藏、鎖定、複製、排序、清空與新增/刪除。
* **檔案系統**：`.pdr` v2 壓縮專案檔（支援 `Cmd/Ctrl+S` 原檔儲存與 `Cmd/Ctrl+Shift+S` 另存新檔）、自訂倍數 PNG 無損匯出（Nearest Neighbor）。

## 4. Development Standards (開發規範)

### 4.1 Commands
* **安裝前端依賴**：`npm install`
* **開發啟動**：`cargo tauri dev`
* **前端型別檢查與打包**：`npm run build`（執行 `vue-tsc --noEmit && vite build`）
* **後端編譯檢查**：`cargo check`（於專案根目錄執行）

## 5. Future Roadmap (未來規劃)
* [ ] **Sprite Sheet 匯出**：將 4 方向或多圖層匯出為橫條/網格 PNG + JSON metadata（適用 Unity / Godot / Phaser）。
* [ ] **動畫預覽與影格時間軸**：在編輯器內直接循環播放走路/待機動畫與洋蔥皮（Onion Skinning）。
* [ ] **對稱繪圖（Mirror Drawing）**與自訂調色盤匯入/匯出（`.pal` / `.hex`）。
* [ ] **圖層混合模式（Blending Modes）**。
