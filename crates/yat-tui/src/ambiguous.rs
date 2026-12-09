//! 問終端：歧義寬度的字畫幾格。**啓動時問一次**，必須在進備用屏幕之前。
//!
//! 在行首印一個 `—`（U+2014，中文散文裏到處是），問游標到了第幾列，再擦掉那一行。
//! 終端不答就當一格（`--ambiguous=wide|narrow` 可以強制）。

use std::io::{IsTerminal, Write};

pub fn probe() -> Option<bool> {
    let mut out = std::io::stdout();
    if !out.is_terminal() || !std::io::stdin().is_terminal() {
        return None;
    }
    write!(out, "\r\x1b[2K—").ok()?;
    out.flush().ok()?;
    // crossterm 的 `position()` 在 Unix 上發 `\x1b[6n` 讀回覆（自己進出 raw 模式），
    // 在 Windows 上問控制臺 API。
    let column = ratatui::crossterm::cursor::position().ok().map(|(c, _)| c);
    let _ = write!(out, "\r\x1b[2K");
    let _ = out.flush();
    match column? {
        1 => Some(false),
        2 => Some(true),
        _ => None,
    }
}
