# yuhao-assess-tui

宇浩測評（[assess.shurufa.app](https://assess.shurufa.app)）的終端版：在終端裏並排比較各家輸入方案的
靜態重碼、動態選重、候選個數、速度當量、連續文本當量、簡碼效率與鍵位熱力。

裝好之後有兩個名字：`yuhao-assess-tui`，與好打的 `yat`。

```
yat                                   # 比較自帶的 28 個方案
yat 我的方案.json                      # 再加上網站「匯出方案」得到的檔，標成「本地」
yat 碼表.txt --scheme=配置.jsonc       # 現算這張碼表的六項測評與連續當量，標成「重算」
yat --scheme-template > 配置.jsonc     # 一份方案配置模板
yat 碼表.txt --format=json             # 不開界面，印出結果（同網站 CLI；table 是「路徑<TAB>值」）
yat --shot=120x40                     # 不開終端，畫一幀印出來
```

碼表的方案配置與網站 CLI 同形（元數據、方案參數、碼表元數據），也可以放在碼表旁邊同名的
`.jsonc`。`--window`、`--samples` 改連續當量的窗口長度與抽樣次數（默認 100 字、20 000 次，
與存檔可比）。算法是 [yuhao-metrics](https://github.com/forfudan/yuhao-metrics) 那一份，與網站逐位相同；
算一個方案約一秒。重算的結果只在這一次打開裏，不寫回任何檔。

在界面裏：

- **單方案各頁的表可以點**：`hjkl` 移游標，`Enter` 打開那一格的詳情（網站點數值彈出的那一張：
  要選重的全部字、每個編碼上的字、當量分佈與例字、按效率排名的簡碼字），`/` 搜索，`y` 複製
  簡碼字，`Esc` 返回。
- **`c` 重算選中的方案**：內置方案按存檔裏的「碼表下載鏈接」抓碼表（網站的「抓取」鈕），只留在
  記憶體裏。與存檔是同一張就只補上要碼表的詳情，存檔的數一個不動；不是同一張（存檔舊了）就另算
  一行「（重算）」擺在旁邊。本地碼表按 `c` 重讀碼表與配置，改了配置按一下就重算。
- **「方案設置」**：網站首頁那張表單（方案名、最大碼長、終止符、選重鍵、出簡不出全、分隔符……）。
  `Enter` 改游標那一欄，改完 `c` 用新的參數重算。內置方案不改原來那一行，第一次改時先複製一份。
- **「碼表解析」**：碼表裏每個字的全碼、簡碼與帶選重的編碼，可搜索；還有分隔符、哈希、碼長分佈、
  選重鍵與編碼用鍵的衝突。
- **連續當量**：`w`／`n` 換窗口長度與抽樣次數，`c` 按新的參數重算。
- **`o` 打開**另一份方案存檔或碼表，不必重開。
- **`e` 匯出**選中的方案 JSON 到當前目錄：網站「匯出方案」的檔名（`標識符-方案名-作者-版本.json`）與內容，
  逐字節相同；同名的檔已在就加「 (1)」，不蓋掉。
- **記得上一次**：移出聯賽表的方案、按 `o` 打開過的檔（下次啓動重開），存在
  `~/.config/yuhao-assess-tui/state.json`；`x` 拿掉的就忘了。
- 方案欄裏按 `空格` 把一個方案移出或放回聯賽表，`a` 全選或只留這一個（網站的「選擇對比方案」）。

## 安裝

發版之後用 Homebrew（`brew install forfudan/tap/yuhao-assess-tui`）或 Scoop。

從源碼裝：要旁邊有 `yuhao-metrics`（在 `yuhao-ime` 底下 `just bootstrap`），然後

```
scripts/build.sh
```

它編 release，把 `~/.local/bin/yuhao-assess-tui` 與 `~/.local/bin/yat` 指向編出來的二進制。

## 長這樣

`yat --shot=100x32 --keys=2jjjjj3lll`（指標欄到「速度當量」、列游標右移三格；這一幀由測試生成，與程序同步）：

<!-- shot:begin -->
```text
┌[1]方案───────────────┐┏[3]對比 — 速度當量━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━┓
│> 靈明                │┃字頻：[知乎簡體]  北語簡體   臺標繁體   古籍繁體   繁簡聯合   f/F         ┃
│  靈明五碼            │┃ 方案名        全碼當量  一級簡碼當量  二級簡碼當量  全部簡碼當量         ┃
│  星陳                │┃>靈明             1.276         1.276         1.276         1.292         ┃
│  卿雲                │┃ 靈明五碼         1.274         1.274         1.274         1.289         ┃
│  日月                │┃ 星陳             1.297         1.299         1.301         1.299         ┃
│  光華                │┃ 卿雲             1.262         1.273         1.286         1.288         ┃
│  倉頡五代 ‡          │┃ 日月             1.236         1.241         1.244         1.283         ┃
│  蒼頡檢字法 ‡        │┃ 光華             1.319         1.326         1.326         1.323         ┃
│  五筆86              │┃ 倉頡五代 ‡       1.340         1.340         1.340         1.343         ┃
└─────────────────1/28─┘┃ 蒼頡檢字法 ‡     1.348         1.348         1.349         1.349         ┃
┌[2]指標───────────────┐┃ 五筆86           1.363         1.359         1.358         1.350         ┃
│對比全部方案          │┃ 五筆98           1.367         1.364         1.357         1.355         ┃
│  靜態重碼字數        │┃ 五筆06           1.373         1.378         1.377         1.365         ┃
│  靜態選重個數        │┃ 鄭碼             1.364         1.357         1.344         1.333         ┃
│  頻率降序動重        │┃ 徐碼             1.390         1.371         1.362         1.352         ┃
│  原始碼表動重        │┃ 張碼             1.393         1.376         1.350         1.350         ┃
│  候選數              │┃ 真碼             1.347         1.345         1.345         1.345         ┃
│> 速度當量            │┃ 五筆986          1.335         1.335         1.335         1.335         ┃
│  簡碼效率            │┃ 虎碼             1.303         1.299         1.296         1.300         ┃
│單個方案              │┃                                                                          ┃
│  方案設置            │┃† 出簡不出全 ‡ 選重編碼化：重碼算法不可直接比較，排序時置於末尾。缺字：缺 ┃
│  碼表解析            │┃字超過字集 1%。                                                           ┃
│  靜態重碼            │┗━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━1/28━┛
│  動態選重            │┌[4]詳情───────────────────────────────────────────────────────────────────┐
│  候選個數            ││知乎簡體字頻：全碼當量 1.2764 · 一級簡碼當量 1.2764 · 二級簡碼當量 1.2764 │
│  速度當量            ││· 全部簡碼當量 1.2922                                                     │
│  連續當量            ││                                                                          │
│  簡碼效率            ││靈明 · 宇浩系列 · v3.11.0 · 朱宇浩                                        │
│  鍵位熱力            ││四碼限長前綴碼 · 標籤：形碼、前綴碼、四碼限長                             │
└──────────────────────┘└───────────────────────────────────────────────────────────────────1-5/11─┘
1-4 換欄  j/k 上下  h/l 換列  s 排序  f/F 字頻  ? 幫助  q 退出
```
<!-- shot:end -->

## 按鍵

<!-- keys:begin -->
| 鍵 | 做什麼 |
| --- | --- |
| `1` | 到方案欄 |
| `2` | 到指標欄 |
| `3` | 到主表 |
| `4` | 到詳情 |
| `Tab` | 下一欄 |
| `S-Tab` | 上一欄 |
| `j` `↓` | 下移 |
| `k` `↑` | 上移 |
| `h` `←` | 左移一列 |
| `l` `→` | 右移一列 |
| `C-d` `PgDn` | 下翻半頁 |
| `C-u` `PgUp` | 上翻半頁 |
| `g` `Home` | 到頂 |
| `G` `End` | 到底 |
| `Enter` | 進主表／打開游標那一格的詳情 |
| `Esc` | 關詳情／清搜索／回側欄 |
| `f` | 下一份字頻 |
| `F` | 上一份字頻 |
| `t` | 全碼／簡碼（出簡）；碼表解析：解析結果／原檔 |
| `s` | 按這一列排序（升→降→原序） |
| `空格` | 方案欄：這個方案進／出聯賽表 |
| `a` | 方案欄：全部進聯賽表／只留這一個 |
| `x` | 方案欄：拿掉打開或重算出來的方案 |
| `p` | 鍵位熱力：模擬標點開／關 |
| `r` | 連續當量：下一個參考方案 |
| `R` | 連續當量：上一個參考方案 |
| `]` | 連續當量：下一個簡碼檔位 |
| `[` | 連續當量：上一個簡碼檔位 |
| `c` | 重算選中的方案（抓碼表，或重讀本地碼表與配置） |
| `/` | 搜索彈出的清單或碼表；連續當量：按名字找參考方案 |
| `o` | 打開方案存檔或碼表 |
| `w` | 連續當量：下一個窗口長度 |
| `W` | 連續當量：上一個窗口長度 |
| `n` | 連續當量：下一個抽樣次數 |
| `N` | 連續當量：上一個抽樣次數 |
| `y` | 複製彈出清單裏的字 |
| `e` | 匯出選中的方案 JSON（網站「匯出方案」，寫到當前目錄） |
| `?` | 幫助 |
| `q` `C-c` | 退出 |
<!-- keys:end -->

## 數據

二進制自帶網站的方案存檔（`data/`），壓縮後打進去；比較方案不聯網，數字與網站逐字相同，
也從不寫回存檔（只寫你按 `e` 匯出的檔、`--output` 給的檔與上面那份狀態檔）。重算碼表要的字頻、字集、當量表與語料也一併帶着，碼表本身不帶：要碼表時按 `c`
照存檔裏的「碼表下載鏈接」抓（與網站同一處），只留在記憶體裏，不寫任何檔。

更新存檔：`scripts/sync-data.sh`（從旁邊的 `yuhao-assess` 倉照抄）。

## 寬度

私用區（字根）一律按兩格畫。歧義寬度的字（`— † ‡ ↑` 與畫框線）啓動時問終端畫幾格，
問不到就按一格；`--ambiguous=wide` 或 `narrow` 可以強制。

## 開發

```
cargo test --workspace
UPDATE_GOLDEN=1 cargo test -p yat-tui   # 重寫金樣幀（crates/yat-tui/tests/golden/）
```

| crate | 做什麼 |
| --- | --- |
| `yat-data` | 把 `data/` 壓進二進制 |
| `yat-core` | 讀存檔、排聯賽表、排各視圖、持有全部界面狀態；不碰終端 |
| `yat-tui` | 寬度、面板、無頭渲染（`--shot`）、事件迴圈 |
| `yuhao-assess-tui` | 命令行入口 |

---

## 許可

代碼以 Apache-2.0 發佈（`LICENSE`）。`data/` 底下從網站抄來的存檔與輸入表仍按網站的
CC BY-NC-ND 4.0，二進制裏的那一部分亦然；詳見 `NOTICE`。

## English

A terminal edition of the Yuhao input-method assessor ([assess.shurufa.app](https://assess.shurufa.app)):
compare Chinese input schemes side by side on static duplicates, dynamic selection rate, maximum
candidates, speed equivalent, short-code efficiency, key heat map and continuous-text equivalent.

It installs under two names: `yuhao-assess-tui`, and `yat` for typing.

```
yat                       # compare the 28 built-in schemes
yat my-scheme.json        # add a scheme exported from the website, marked as local
yat table.txt --scheme=config.jsonc   # compute all seven analyses from a code table
yat --shot=120x40         # draw one frame to stdout, no terminal needed
yat table.txt --format=json   # print the results without a UI, like the website CLI
```

A code table's scheme config has the website CLI's shape (`--scheme-template` prints one) and may
also sit beside the table under the same name. The algorithms are
[yuhao-metrics](https://github.com/forfudan/yuhao-metrics), bit-identical to the website; a scheme
takes about a second. Results live only in that session and are never written back.

Inside the app:

- **Tables on the single-scheme pages are clickable**: move with `hjkl`, `Enter` opens the cell's
  details (the website's pop-ups: every character that needs selection, the characters on each
  code, equivalence distributions and examples, short-code characters ranked by efficiency), `/`
  searches, `y` copies the short-code characters, `Esc` goes back.
- **`c` recomputes the selected scheme.** For a built-in scheme it downloads the code table from
  the archive's download link (the website's fetch button) and keeps it in memory. If it is the
  same table as the archive, only the table-only details are added and no number changes; if the
  archive is out of date, a second row marked as recomputed appears beside it. A local code table
  is re-read together with its config.
- **Scheme settings (方案設置)**: the website's home-page form (name, max code length,
  terminators, selection keys, short-without-full, separator…). `Enter` edits a field, `c`
  recomputes with the new parameters. A built-in scheme is copied on the first edit; its own row
  never changes.
- **Code table (碼表解析)**: every character's full, short and selection-key codes, searchable,
  plus separator, hash, code-length distribution and selection-key conflicts.
- **Continuous equivalent**: `w` and `n` change the window and sample count; `c` recomputes.
- **`o` opens** another scheme archive or code table without restarting.
- **`e` exports** the selected scheme as JSON into the current directory, byte-identical to the
  website's export and under its file name; an existing file is never overwritten.
- **It remembers** which schemes are out of the league table and which files you opened with `o`
  (reopened at launch), in `~/.config/yuhao-assess-tui/state.json`.
- In the scheme panel, `Space` takes a scheme out of the league table or puts it back, and `a`
  selects all or only the current one. `NO_COLOR` turns colours off.

Press `1`–`4` to switch panels, `hjkl` to move, `s` to sort the column under the cursor, `f` to
change the frequency source, `t` for full/short codes and `?` for every key.

**Install.** After a release: Homebrew (`brew install forfudan/tap/yuhao-assess-tui`) or Scoop.
From source (needs `yuhao-metrics` beside this repo): `scripts/build.sh`, which builds a release
binary and links `~/.local/bin/yuhao-assess-tui` and `~/.local/bin/yat` to it.

**Data.** The binary carries the website's result archives (`data/`, the assessment JSON files
only, no code tables), compressed. Comparing schemes needs no network, every number matches the
website, and the archives are never written. Code tables are downloaded on demand (`c`) from the
same links the website uses and kept in memory only. Refresh the archives with
`scripts/sync-data.sh`.

**Width.** Private-use characters (字根) are always drawn two cells wide. For East Asian Ambiguous
characters (`— † ‡ ↑` and box drawing) it asks the terminal once at start-up; `--ambiguous=wide`
or `narrow` overrides it.

**Development.** `cargo test --workspace`; `UPDATE_GOLDEN=1 cargo test -p yat-tui` rewrites the
golden frames in `crates/yat-tui/tests/golden/`.

**Licence.** The code is Apache-2.0 (`LICENSE`). The archives and input tables under `data/`,
copied from the website, stay under the website's CC BY-NC-ND 4.0, and so does that part of the
binary; see `NOTICE`.
