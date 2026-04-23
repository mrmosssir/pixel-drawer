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
    *   **Selection Tools (選區系統)**:
        *   **Marquee Selection**: 矩形區域選取。
        *   **Lasso Selection**: 像畫筆一樣塗抹不規則選區。
        *   **Floating Layer**: 選中移動或貼上時進入浮動狀態，不即時覆蓋原始畫布。
        *   **Transformation**: 支援自由旋轉（任意角度）、水平/垂直翻轉。
        *   **Commit/Discard**: 具備確認（Stamp）與取消機制。
    *   **Shape Tools**: 支援直線、矩形、圓形 preview 渲染。
*   **AI Integration (AI 整合)**:
    *   **Text to Pixel Art**: 支援透過文字描述生成像素畫。
    *   **Multi-Angle 4-Way Generation**: 
        *   支援將文字描述擴展為完整的 4 方向圖層（Front, Back, Left, Right）。
        *   實作 **Spatial Slicing (空間等分切片)** 演算法，將 AI 產出的「三聯畫 (Triptych)」自動提取為獨立視角。
        *   **Smart Mirroring**: 自動透過水平翻轉側向視角，確保視角一致性。
    *   **Multi-Engine Support**: 
        *   **Google Gemini**: 3.1 Flash（需 API Key）。
        *   **Hugging Face**: 支援 Fal-ai Qwen-Image 與 SDXL（需 Token）。
        *   **Pollinations.ai**: 免金鑰預設引擎。
*   **Layer System (圖層系統)**:
    *   支援多圖層疊加、隱藏、鎖定與排序調整。
*   **History & Safety (撤銷與安全)**:
    *   **History**: 支援最高 **50 步** 的快照式撤銷重做。

## 3. Technical Architecture (技術架構)

### 3.1 AI 4-Way Generation Logic (4 方向生成邏輯)
*   **Spatial Slicing (空間等分切片)**：為應對 AI 生成佈局不穩定的問題，捨棄了傳統的 Blob Detection，改用空間切片邏輯。系統先計算內容總邊框，再強制水平三等分（Front, Side, Back），有效解決肢體殘缺或黏連問題。
*   **Triptych Prompts**: 採用三聯畫導向指令，強制要求 AI 在三個獨立垂直面板（Vertical Panels）中產出正交視角，並嚴格限制數量為 3。

### 3.2 Selection & Transformation Logic (選取與變形邏輯)
*   **Selection Mask**: 使用布林陣列記錄每個像素的選取狀態，支援不規則選區。
*   **Floating Selection**: 引入浮動層機制。當執行 Lift (提取) 或 Paste (貼上) 時，像素暫存在獨立狀態中。
*   **Nearest Neighbor Rotation**: 使用最近鄰插值演算法處理自由旋轉後的像素重新映射，確保像素邊緣銳利。
*   **Transformation Handles**: 在 Canvas 上渲染旋轉把手，實現直覺的互動操作。

### 3.3 UI Logic
*   **Settings & Validation**: 獨立的模型設定彈窗，針對 Gemini 與 Hugging Face 實作了 API Key 驗證攔截，確保使用者在未配置金鑰時無法啟動付費/限額引擎。

## 4. Known Issues & Remaining Challenges (已知問題與挑戰)
*   **AI 佈局偏移**：若 AI 未嚴格遵守三面板排版，切片後的角色可能會略微偏離中心。
*   **旋轉鋸齒**：雖然使用 Nearest Neighbor，但在非 90 度倍數旋轉時，像素藝術的形態會發生結構性改變（此為像素繪圖之必然特性）。

## 5. Development Standards (開發規範)

### 5.1 Commands
*   **初始化**: `npm install`
*   **開發啟動**: `cargo tauri dev`
*   **編譯檢查**: `cd src-tauri && cargo check`

## 6. Future Roadmap (未來規劃)
*   [ ] **圖層混合模式 (Blending Modes)**。
*   [ ] **動畫預覽面板**（循環播放 4 方向圖層）。
*   [ ] **手動切圖校正工具**。
