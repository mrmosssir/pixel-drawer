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
*   **AI Integration (AI 整合)**:
    *   **Text to Pixel Art**: 支援透過文字描述生成像素畫。
    *   **Multi-Angle 8-Way Generation**: 
        *   支援將單張角色圖或文字描述擴展為完整的 8 方向圖層。
        *   實作智慧切圖演算法，自動識別並提取角色。
    *   **Multi-Engine Support**: 預設使用 **Pollinations.ai**；支援綁定 **Google Gemini 3.1 Flash** API。
*   **Layer System (圖層系統)**:
    *   支援多圖層疊加、隱藏、鎖定。
    *   支援圖層排序調整。
*   **History & Safety (撤銷與安全)**:
    *   **History**: 支援最高 **50 步** 的撤銷重做。
*   **Canvas & Export Logic**:
    *   **Output-Oriented**: 自動換算邏輯格數。
    *   **Pixel Scale**: 確保匯出圖片 100% 銳利縮放。

## 3. Technical Architecture (技術架構)

### 3.1 AI 8-Way Generation Logic (8 方向生成邏輯)
為了確保 AI 生成的 Sprite Sheet 能被精準切分，本專案實作了以下技術：
*   **Blob Detection (連通分量偵測)**：捨棄固定網格裁切，改用 BFS 演算法尋找像素塊。
*   **Clean Extraction (純淨提取)**：僅提取屬於特定物件的像素，避免裁切到相鄰角色的殘影。
*   **Background Removal (智慧去背)**：
    *   多點種子 Flood Fill 清除背景。
    *   **Vertical Gutter Clearing**：自動偵測並打通角色間的垂直空白區。
*   **Smart Fallback (智慧回退)**：當 AI 僅產出 3 或 4 個視角時，自動使用側面視圖補全斜向視角圖層。
*   **Layer Appending**: 若生成尺寸與目前畫布一致，會將新圖層自動「附加」進現有專案。

## 4. Known Issues & Remaining Challenges (已知問題與挑戰)

### 4.1 AI 8-Way 相關
*   **視角重疊/重複**：AI 有時會產出兩個極為相似的側面視圖，導致 `Right` 與 `Front-Right` 等圖層看起來幾乎一樣。
*   **視角缺失**：即使 Prompt 要求 5 個視角，部分 AI 模型仍可能只產出 3 個，雖然有智慧回退機制，但精細度會下降。
*   **自動分割過於激進**：Auto-Split 邏輯在處理非常寬的角色（如披風或長武器）時，可能會誤將單一角色切成兩半。
*   **物件排序穩定性**：當 AI 生成的角色排列高度不一致時，由左至右的排序可能會導致視角對應錯誤（如將 Back 誤認為 Side）。

## 5. Development Standards (開發規範)

### 5.1 Commands
*   **初始化**: `npm install`
*   **開發啟動**: `cargo tauri dev`
*   **編譯檢查**: `cd src-tauri && cargo check`

## 6. Future Roadmap (未來規劃)
*   [ ] **圖層混合模式 (Blending Modes)**。
*   [ ] **動畫預覽面板**（循環播放 8 方向圖層）。
*   [ ] **手動切圖校正工具**。
