# yuhao-assess-tui

宇浩測評（[assess.shurufa.app](https://assess.shurufa.app)）的終端版：在終端裏並排比較各家輸入方案的
靜態重碼、動態選重、候選個數、速度當量、簡碼效率、鍵位熱力與連續文本當量。

裝好之後有兩個名字：`yuhao-assess-tui`，與好打的 `yat`。

```
yat                       # 比較自帶的 28 個方案
yat 我的方案.json          # 再加上網站「匯出方案」得到的檔，標成「本地」
yat --shot=120x40         # 不開終端，畫一幀印出來
```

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
所以數字與網站逐字相同；它也從不寫回存檔。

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
yat --shot=120x40         # draw one frame to stdout, no terminal needed
```

Press `1`–`4` to switch panels, `hjkl` to move, `s` to sort the column under the cursor, `f` to
change the frequency source, `t` for full/short codes and `?` for every key.

**Data.** The binary carries the website's result archives (`data/`, the assessment JSON files
only, no code tables), compressed. It reads them and never recomputes or writes them, so every
number matches the website. Refresh them with `scripts/sync-data.sh`.

**Width.** Private-use characters (字根) are always drawn two cells wide. For East Asian Ambiguous
characters (`— † ‡ ↑` and box drawing) it asks the terminal once at start-up; `--ambiguous=wide`
or `narrow` overrides it.

**Development.** `cargo test --workspace`; `UPDATE_GOLDEN=1 cargo test -p yat-tui` rewrites the
golden frames in `crates/yat-tui/tests/golden/`.
