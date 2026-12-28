# SFC《勇者鬥惡龍 VI》No-Intro ROM 與 BCAN 翻譯相容性研究

本專案提供《勇者鬥惡龍 VI 幻之大地》（Dragon Quest VI - Maboroshi no Daichi）的 ROM 檔案格式研究與 Python 轉換工具。

**本專案不提供任何 ROM、BIOS、遊戲資源或翻譯包。請自行準備合法取得、符合 No-Intro 標準的日版 ROM。** No-Intro 是 ROM 資料校驗標準，並不代表取得來源已獲授權。

## 特別感謝

由衷感謝 [BillyJr](https://github.com/BillyJr0127) 開發 BCAN 模擬器，以及在遊戲繁體中文翻譯上投入的時間與心力。感謝所有參與翻譯、測試與維護的貢獻者，讓玩家能以熟悉的語言體驗經典遊戲。

本專案僅是獨立的相容性研究，不是官方 BCAN 專案，也不重新散布其語言包。

- [BCAN 官方語言包專案](https://github.com/BillyJr0127/bcan-language-downloads)
- [官方語言包版本清單](https://github.com/BillyJr0127/bcan-language-downloads/blob/main/catalog.json)

## 研究結論

BCAN 語言包清單中的 DQ6 日版 ROM 識別碼為 `190293fe…`，而無 Copier Header 的 No-Intro 標準日版為 `90ba1868…`。

經過實際檢查 37 個 ROM 檔案（32 種不同雜湊），確認目標 ROM 可由 No-Intro 標準日版在前方加入 512 Bytes 的 Copier Header 精確產生，**不必變更任何原始遊戲資料**。

| 項目 | No-Intro 標準日版 | BCAN 相容格式 |
| --- | --- | --- |
| 檔案大小 | 4,194,304 Bytes | 4,194,816 Bytes |
| Copier Header | 無 | 512 Bytes |
| CRC32 | `33304519` | `7E03B0E3` |
| MD5 | `ac9955fa4c1aa8ebcc1d09511808c58b` | `4496cebc9551e7f8250b4387afbd56e6` |
| SHA-1 | `3e699dc7e064d6ac84b1981aa150fdf1672b5456` | `7a6e3535e69e8b176ba4c41689a57ae5a92206ad` |

原始檔案 SHA-256：

```text
90ba1868f0e75734a19f873401fab515cb945c62cd0ad173f89cf352ab86f29e
```

轉換後 SHA-256：

```text
190293fe85ad57a71e97f0de15e147609faa5c612449a3f4818a0cadd51ca67b
```

## 使用方法

1. 自行準備合法取得、符合上述雜湊的 No-Intro 日版 ROM。
2. 下載本專案的 [dq6_bcan.py](dq6_bcan.py)；需安裝 Python 3.8 以上版本，不需要額外套件。
3. 在命令列執行：

```bash
python dq6_bcan.py "Dragon Quest VI - Maboroshi no Daichi (Japan).sfc"
```

Linux / macOS 若使用 `python3`，請將指令中的 `python` 改為 `python3`。

程式將驗證來源容量及完整 SHA-256，加入 Header 並驗證輸出雜湊，產生名稱含 `[BCAN].smc` 的新檔案，不會覆蓋既有檔案。也可以使用 `--output` 指定輸出檔名。

接著以 BCAN 開啟轉換完成的 ROM，搭配與主程式版本相容的原版官方語言包。舊版 0.1.2h 使用[相容的歷史清單](https://github.com/BillyJr0127/bcan-language-downloads/tree/372ded79a09da9b60caf7552bfd62c8351e39256)。請依官方最新版本要求選擇語言包。

## 技術規格

在原始 ROM 前方插入 512 Bytes，不可覆寫原始 ROM 的前 512 Bytes：

| Offset（十六進位） | 數值 |
| --- | --- |
| 0x0000 | 00 |
| 0x0001 | 02 |
| 0x0002 | 30 |
| 0x0003–0x01FF | 全部為 00 |
| 0x0200 起 | 完整且未修改的來源 ROM |

公式：

```python
header = bytes.fromhex("00 02 30") + bytes(509)
result = header + rom
```

Copier Header 是備份裝置的檔案層 metadata，並非卡匣原有的 Internal ROM Header。

### 為什麼不是直接修改語言包的 SHA-256？

在本次分析的歷史 DQ6 語言包測試副本中，3,088 筆原始文字定位紀錄包含預期資料與檔案位置。實際比對結果：

| 測試方式 | 吻合筆數 |
| --- | ---: |
| No-Intro 原始 ROM，直接比對 | 0 / 3,088 |
| No-Intro 原始 ROM，定位位置減去 512 Bytes | 3,088 / 3,088 |
| 加入正確 Header，直接比對 | 3,088 / 3,088 |

這顯示上述翻譯定位資料使用含 512 Bytes Copier Header 的檔案座標。單純更換識別碼並不能修正這些座標。

## 驗證範圍

研究日期：2026-12-28。已使用本地 ROM 實際驗證完整 SHA-256、原始 ROM 內容未變更及上述 3,088 筆定位資料。尚未逐場驗證完整遊戲翻譯，也未確認不同 BCAN 版本的所有執行階段行為。請以官方語言包支援情況及實際測試為準。

本研究使用 AI 輔助分析及撰寫工具。沒有取得新版 BCAN 翻譯引擎的完整原始碼，不將實測結果描述為已審查其內部實作。

## 著作權與使用聲明

本專案僅公開檔案格式研究、雜湊校驗資訊與獨立撰寫的轉換工具。不提供遊戲 ROM、遊戲資源、BIOS、語言包或未經授權的 ROM 下載管道。請自行準備合法取得、符合 No-Intro 標準的 ROM，並遵守所在地法令。

《勇者鬥惡龍 VI》及 BCAN 相關著作與商標均歸各權利人所有。本專案與 SQUARE ENIX、任天堂及 BillyJr 無官方隸屬或背書關係。
