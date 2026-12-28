# Rust GUI v1.0.0

- 繁體中文 Windows x64 圖形介面，支援選檔、拖放與另存位置。
- DQ6 驗證模式：來源容量與來源／輸出 SHA-256 嚴格檢查。
- 通用模式：附加固定 512 Bytes Header（`00 02 30` + 509 個 `00`）。其他 ROM 相容性未驗證，不會自動產生各平台或容量對應的標頭。
- 不覆蓋既有檔案，拒絕空檔、相同標頭與疑似已有標頭的檔案；來源上限 256 MiB。

下載 Windows x64 ZIP，解壓縮後執行 `dq6-bcan-gui.exe`，無需安裝 Rust 或 Python。執行檔未簽章，不包含 ROM、BIOS 或語言包。

驗證：3 項核心測試、Clippy、格式檢查、Windows Release 編譯，以及本機 GUI 啟動與繁體中文顯示確認。未使用實際遊戲 ROM 重跑端到端轉換，未驗證其他遊戲相容性。

GitHub Actions 通過檢查後，自動從原始碼建置發布檔案，另附 ZIP 的 SHA-256 校驗檔。
