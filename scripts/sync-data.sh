#!/usr/bin/env bash
# 從旁邊的 yuhao-assess 倉把方案存檔抄進 data/。
#
#   scripts/sync-data.sh [yuhao-assess 的路徑]
#
# 只讀那一邊，只寫這一邊。存檔是網站 `pnpm recompute` 的產物，這裏原樣照抄，
# 不改一個字節（終端版從不回寫存檔）。抄完 `git diff --stat data/` 看動了什麼。
set -euo pipefail
here="$(cd "$(dirname "$0")/.." && pwd)"
src="${1:-$here/../yuhao-assess}"
if [[ ! -d "$src/public/schemes" ]]; then
  echo "!! 找不到 ${src}/public/schemes" >&2
  exit 1
fi
mkdir -p "$here/data/schemes"
rm -f "$here"/data/schemes/*.json
cp "$src"/public/schemes/*.json "$here/data/schemes/"
cp "$src/public/settings/builtin-schemes.json" "$here/data/schemes.json"
# 重算的輸入：字頻四份、字集、當量表、連續當量的語料。碼表不進這個倉。
mkdir -p "$here/data/assess"
for f in charAbsoluteFrequencySC charAbsoluteFrequencyTC charAbsoluteFrequencyZhihu charAbsoluteFrequencyGuji charsets; do
  cp "$src/public/data/$f.json" "$here/data/assess/"
done
cp "$src/public/settings/equivTable.json" "$here/data/assess/"
cp "$src/public/texts/literature.txt" "$here/data/assess/"
echo "抄了 $(ls "$here"/data/schemes/*.json | wc -l | tr -d ' ') 份存檔"
git -C "$here" diff --stat -- data/ || true
# 存檔一變，畫面上的數就變：金樣幀與 README 那一幀要跟着重生成，否則 CI 紅。
# 兩支 README 測試共用一個檔，所以單執行緒跑。
if ! git -C "$here" diff --quiet -- data/; then
  echo "==> 存檔變了。提交前重生成金樣幀：UPDATE_GOLDEN=1 cargo test -p yat-tui -- --test-threads=1"
fi
