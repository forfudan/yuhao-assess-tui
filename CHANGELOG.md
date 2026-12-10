# 更新記錄

## 0.1.0（未發佈）

第一版。宇浩測評網站的終端版。

### 讀存檔

- 自帶網站的 28 個方案存檔，打進二進制、不聯網，數字與網站逐字相同。
- 對比全部方案：靜態重碼字數、靜態選重個數、頻率降序動重、原始碼表動重、候選數、速度當量、
  簡碼效率七種，分字頻來源與全碼／簡碼；按列排序，次序與網站逐行相同（降序時 † ‡ 與缺數的行在最上面）；
  缺字與 † ‡ 照網站。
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
- 單方案各頁的表可點：`Enter` 打開那一格的詳情（網站點數值彈出的那一張：兩種次序下全部要選重的字、
  候選個數每行的全部編碼與字、速度當量四張分佈與例字、簡碼效率每格新增的簡碼字），`/` 搜索，
  `y` 複製；鼠標點一下停、再點打開。
- `c` 重算選中的方案：內置方案照「碼表下載鏈接」抓碼表（網站的「抓取」），只留在記憶體裏；與存檔
  同一張就只補上要碼表的詳情，不同就另加一行。本地碼表重讀碼表與配置。
- 「方案設置」頁（網站首頁的表單）：改元數據與參數，`c` 用新參數重算；內置方案先複製一份。
- 「碼表解析」頁：每字的全碼、簡碼、帶選重的編碼，原檔逐行預覽，可搜索；選重鍵衝突。
- 連續當量：`w`／`n` 換窗口與樣本、`/` 按名字找參考方案、`h`／`l` 直方圖游標讀那一箱的樣本數。
- 鍵位熱力有碼表時按碼表的平均碼長模擬標點，另列各鍵兩位小數的頻率。
- `o` 打開方案存檔或碼表；`x` 拿掉加進來的方案；`e` 匯出方案 JSON（與網站匯出的逐字節相同）。
- `--format=json|table [--output=檔]`：不開界面印結果，同網站 CLI。
- 記得移出聯賽表的方案與打開過的檔（`~/.config/yuhao-assess-tui/state.json`）。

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
website (yuhao-metrics), bit for bit. Every cell of the per-scheme tables opens the website's
pop-up details (searchable, copyable); `c` downloads a built-in scheme's code table and recomputes
it in memory; the scheme-settings page edits parameters and recomputes; the code-table page
previews parsed and raw tables; `e` exports a scheme byte-identical to the website's export;
`--format=json|table` prints results headless like the website CLI; the league selection and opened
files are remembered between runs. Honours `NO_COLOR`. Packages for macOS (Apple Silicon), Linux (x86_64, aarch64)
and Windows (x86_64); Homebrew and Scoop.
