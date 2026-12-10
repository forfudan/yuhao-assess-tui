#!/usr/bin/env bash
#
# 編 release，把二進制放在倉根（./yuhao-assess-tui，gitignored），再讓
# ~/.local/bin/yuhao-assess-tui 與短名 ~/.local/bin/yat 指向它——任何目錄裏打 `yat`
# 都是這一次編出來的。照 yumete 的 scripts/build.sh。
#
#   scripts/build.sh [--no-link]
#
# YAT_BIN_DIR 換個目錄放連結；--no-link 不動全局命令。
# Windows（Git Bash）上符號連結要開發者模式，所以那邊是拷貝。
set -euo pipefail
cd "$(dirname "$0")/.."
ROOT="$(pwd)"
link_global=1
for arg in "$@"; do
  case "$arg" in
    --no-link) link_global=0 ;;
    *) echo "用法：scripts/build.sh [--no-link]" >&2; exit 2 ;;
  esac
done
case "$(uname -s)" in
  MINGW* | MSYS* | CYGWIN*) WINDOWS=1; EXE=".exe" ;;
  *) WINDOWS=0; EXE="" ;;
esac

# 只建本倉這幾個 crate；旁邊得有 yuhao-metrics（路徑依賴）。
if [[ ! -d "$ROOT/../yuhao-metrics/rust/core" ]]; then
  echo "!! 旁邊沒有 yuhao-metrics（../yuhao-metrics/rust/core）：在 yuhao-ime 底下跑 just bootstrap" >&2
  exit 1
fi
cargo build --release --locked -p yuhao-assess-tui
# ⚠️ 先拷到旁邊再 mv 換掉，別直接 cp 蓋上去：macOS 記着跑過的那個檔的代碼簽名，
# 原地蓋寫後簽名對不上，下一次執行當場被 SIGKILL（「Killed: 9」）。mv 換成新的 inode。
cp "target/release/yuhao-assess-tui${EXE}" "$ROOT/.yuhao-assess-tui${EXE}.new"
mv -f "$ROOT/.yuhao-assess-tui${EXE}.new" "$ROOT/yuhao-assess-tui${EXE}"
if ! version="$("$ROOT/yuhao-assess-tui${EXE}" --version)"; then
  echo "!! $ROOT/yuhao-assess-tui${EXE} 跑不起來" >&2
  exit 1
fi
echo "==> $ROOT/yuhao-assess-tui${EXE}（${version}）"

link_one() {
  local dir="$1" name="$2" link="$1/$2$EXE"
  # 別人的同名程序或腳本：不是我們的，不替換。`yat` 是短名，更要小心。
  if [[ -e "$link" && ! -L "$link" && "$WINDOWS" == 0 ]]; then
    echo "==> 全局 ${name}：略過（$link 是一個真檔，不是我們的連結；刪掉它或設 YAT_BIN_DIR）"
    return 0
  fi
  if [[ "$WINDOWS" == 1 ]]; then
    cp "$ROOT/yuhao-assess-tui${EXE}" "$link.new" && mv -f "$link.new" "$link"
  else
    ln -sfn "$ROOT/yuhao-assess-tui" "$link"
  fi
  echo "==> 全局 ${name}：$link -> $ROOT/yuhao-assess-tui$EXE"
}

if [[ "$link_global" == 1 ]]; then
  bin_dir="${YAT_BIN_DIR:-$HOME/.local/bin}"
  mkdir -p "$bin_dir"
  link_one "$bin_dir" yuhao-assess-tui
  link_one "$bin_dir" yat
  # 連結在、目錄不在 PATH 上，等於沒裝。問 PATH 本身。
  case ":$PATH:" in
    *":$bin_dir:"*) ;;
    *) echo "!! $bin_dir 不在 PATH 上：把它加進去，不然別的目錄裏打 yat 找不到" >&2 ;;
  esac
fi
du -sh target 2>/dev/null | awk '{print "==> target/ " $1}'
