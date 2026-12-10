# 更新記錄

## 0.1.0（未發佈）

第一版。宇浩測評網站的終端版。

### 讀存檔

- 自帶網站的 28 個方案存檔，打進二進制、不聯網，數字與網站逐字相同。
- 對比全部方案：靜態重碼字數、靜態選重個數、頻率降序動重、原始碼表動重、候選數、速度當量、
  簡碼效率七種，分字頻來源與全碼／簡碼；按列排序；缺字與 † ‡ 照網站。
- 單個方案七項：靜態重碼、動態選重、候選個數、速度當量、簡碼效率、鍵位熱力（鍵格加左右手、
  按排、手指負擔）、連續當量（直方圖、VaR／CVaR、參考方案的正態曲線、簡碼檔位）。
- 詳情欄跟着游標：聯賽表那一格背後的數、方案的參數與碼表信息。
- 選擇哪些方案進聯賽表（`空格`、`a`）；鼠標點列頭排序、點行選方案。
- 也讀網站「匯出方案」得到的 JSON，標成「本地」。

### 現算

- `yat 碼表.txt --scheme=配置.jsonc` 從自己的碼表現算全部七項，一個方案約一秒，標成「重算」，
  不寫回任何檔。算法是 yuhao-metrics 那一份，與網站逐位相同（CJK 區塊用 Unicode 18）。
- `--window`、`--samples` 改連續當量的窗口長度與抽樣次數（網站那兩個選項；窗口不是 100 時
  不與存檔畫參考曲線）。
- 連續當量多一張與參考方案逐項相減的表（Δ平均數、Δ中位數、Δ90% VaR、Δ90% CVaR、Δσ）。
- 現算的方案多出網站要碼表纔開得了的詳情：要選重的字（字頻降序，帶同碼的字）、最大候選那個
  編碼上的字、當量分佈、當量例字。

### 終端

- 私用區（字根）一律兩格；歧義寬度的字啓動時問終端（`--ambiguous` 可強制）。
- 設了 `NO_COLOR` 就不上色。
- `--shot=寬x高` 不開終端畫一幀，`--keys` 先按鍵。
- macOS（Apple Silicon）、Linux（x86_64、aarch64）、Windows（x86_64）四個包；Homebrew 與 Scoop。

---

## English

### 0.1.0 (unreleased)

First release: a terminal edition of the Yuhao input-method assessor. It ships the website's 28
result archives, shows the league table and the seven per-scheme analyses, and computes all seven
from your own code table (`yat table.txt --scheme=config.jsonc`) with the same algorithms as the
website (yuhao-metrics), bit for bit. A recomputed scheme also shows the details the website can
only show with a code table: characters that need selection, the most crowded codes, the
equivalence distribution and example characters. Honours `NO_COLOR`. Packages for macOS (Apple Silicon), Linux (x86_64, aarch64)
and Windows (x86_64); Homebrew and Scoop.
