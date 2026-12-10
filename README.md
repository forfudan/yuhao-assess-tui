# yuhao-assess-tui

宇浩測評（[assess.shurufa.app](https://assess.shurufa.app)）的終端版：在終端裏並排比較各家輸入方案的
靜態重碼、動態選重、候選個數、速度當量、連續文本當量、簡碼效率與鍵位熱力。

裝好之後有兩個名字：`yuhao-assess-tui`，與好打的 `yat`。

```
yat                                   # 比較自帶的 28 個方案
yat 我的方案.json                      # 再加上網站「匯出方案」得到的檔，標成「本地」
yat 碼表.txt --scheme=配置.jsonc       # 現算這張碼表的六項測評與連續當量，標成「重算」
yat --scheme-template > 配置.jsonc     # 一份方案配置模板
yat --shot=120x40                     # 不開終端，畫一幀印出來
```

碼表的方案配置與網站 CLI 同形（元數據、方案參數、碼表元數據），也可以放在碼表旁邊同名的
`.jsonc`。`--window`、`--samples` 改連續當量的窗口長度與抽樣次數（默認 100 字、20 000 次，
與存檔可比）。算法是 [yuhao-metrics](https://github.com/forfudan/yuhao-metrics) 那一份，與網站逐位相同；
算一個方案約一秒。重算的結果只在這一次打開裏，不寫回任何檔。現算的方案在動態選重、候選個數、
速度當量三頁多一節網站要碼表纔看得到的詳情（要選重的字、最擠的編碼、當量分佈與例字）。

方案欄裏按 `空格` 把一個方案移出或放回聯賽表，`a` 全選或只留這一個（網站的「選擇對比方案」）。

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
│  五筆98              │┃ 蒼頡檢字法 ‡     1.348         1.348         1.349         1.349         ┃
│  五筆06              │┃ 五筆86           1.363         1.359         1.358         1.350         ┃
└─────────────────1/28─┘┃ 五筆98           1.367         1.364         1.357         1.355         ┃
┌[2]指標───────────────┐┃ 五筆06           1.373         1.378         1.377         1.365         ┃
│對比全部方案          │┃ 鄭碼             1.364         1.357         1.344         1.333         ┃
│  靜態重碼字數        │┃ 徐碼             1.390         1.371         1.362         1.352         ┃
│  靜態選重個數        │┃ 張碼             1.393         1.376         1.350         1.350         ┃
│  頻率降序動重        │┃ 真碼             1.347         1.345         1.345         1.345         ┃
│  原始碼表動重        │┃ 五筆986          1.335         1.335         1.335         1.335         ┃
│  候選數              │┃ 虎碼             1.303         1.299         1.296         1.300         ┃
│> 速度當量            │┃                                                                          ┃
│  簡碼效率            │┃† 出簡不出全 ‡ 選重編碼化：重碼算法不可直接比較，排序時置於末尾。缺字：缺 ┃
│單個方案              │┃字超過字集 1%。                                                           ┃
│  靜態重碼            │┗━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━1/28━┛
│  動態選重            │┌[4]詳情───────────────────────────────────────────────────────────────────┐
│  候選個數            ││知乎簡體字頻：全碼當量 1.2764 · 一級簡碼當量 1.2764 · 二級簡碼當量 1.2764 │
│  速度當量            ││· 全部簡碼當量 1.2922                                                     │
│  連續當量            ││                                                                          │
│  簡碼效率            ││靈明 · 宇浩系列 · v3.11.0 · 朱宇浩                                        │
│  鍵位熱力            ││四碼限長前綴碼 · 標籤：形碼、前綴碼、四碼限長                             │
└──────────────────────┘└────────────────────────────────────────────────────────────────────1-5/9─┘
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
| `Enter` | 進主表 |
| `Esc` | 回側欄／關幫助 |
| `f` | 下一份字頻 |
| `F` | 上一份字頻 |
| `t` | 全碼／簡碼（出簡） |
| `s` | 按這一列排序（升→降→原序） |
| `空格` | 方案欄：這個方案進／出聯賽表 |
| `a` | 方案欄：全部進聯賽表／只留這一個 |
| `p` | 鍵位熱力：模擬標點開／關 |
| `r` | 連續當量：下一個參考方案 |
| `R` | 連續當量：上一個參考方案 |
| `]` | 連續當量：下一個簡碼檔位 |
| `[` | 連續當量：上一個簡碼檔位 |
| `?` | 幫助 |
| `q` `C-c` | 退出 |
<!-- keys:end -->

## 數據

二進制自帶網站的方案存檔（`data/`），壓縮後打進去，不聯網。終端版只讀存檔、不重算，
所以數字與網站逐字相同；它也從不寫回存檔。重算碼表要的字頻、字集、當量表與語料也一併帶着，
碼表本身不帶。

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
```

A code table's scheme config has the website CLI's shape (`--scheme-template` prints one) and may
also sit beside the table under the same name. The algorithms are
[yuhao-metrics](https://github.com/forfudan/yuhao-metrics), bit-identical to the website; a scheme
takes about a second. Results live only in that session and are never written back. Recomputed
schemes also get the details the website needs a code table for: characters that need selection,
the most crowded codes, the equivalence distribution and example characters.

In the scheme panel, `Space` takes a scheme out of the league table or puts it back, and `a`
selects all or only the current one. `NO_COLOR` turns colours off.

Press `1`–`4` to switch panels, `hjkl` to move, `s` to sort the column under the cursor, `f` to
change the frequency source, `t` for full/short codes and `?` for every key.

**Install.** After a release: Homebrew (`brew install forfudan/tap/yuhao-assess-tui`) or Scoop.
From source (needs `yuhao-metrics` beside this repo): `scripts/build.sh`, which builds a release
binary and links `~/.local/bin/yuhao-assess-tui` and `~/.local/bin/yat` to it.

**Data.** The binary carries the website's result archives (`data/`, the assessment JSON files
only, no code tables), compressed. It reads them and never recomputes or writes them, so every
number matches the website. Refresh them with `scripts/sync-data.sh`.

**Width.** Private-use characters (字根) are always drawn two cells wide. For East Asian Ambiguous
characters (`— † ‡ ↑` and box drawing) it asks the terminal once at start-up; `--ambiguous=wide`
or `narrow` overrides it.

**Development.** `cargo test --workspace`; `UPDATE_GOLDEN=1 cargo test -p yat-tui` rewrites the
golden frames in `crates/yat-tui/tests/golden/`.
