//! 面板的框。
//!
//! 畫框字元整區是歧義寬度：歧義寬的終端把 `│ ─ ┌` 畫成兩格。這時每一筆站在
//! 一格上、後面空一格（[`crate::put::put`] 補），兩邊的牆各佔兩格，交回的內框
//! 也窄兩格。一格寬的終端（默認）就是普通的框，四邊各縮一格。

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Style;

use crate::put::{put, put_line, Line};
use crate::width::{needs_a_second_cell, str_width};

/// 一筆佔幾格：1，或歧義寬時 2。
pub fn stroke() -> u16 {
    match needs_a_second_cell("│") {
        true => 2,
        false => 1,
    }
}

pub struct Strokes {
    pub tl: &'static str,
    pub tr: &'static str,
    pub bl: &'static str,
    pub br: &'static str,
    pub h: &'static str,
    pub v: &'static str,
}

/// 普通面板。
pub const THIN: Strokes = Strokes {
    tl: "┌",
    tr: "┐",
    bl: "└",
    br: "┘",
    h: "─",
    v: "│",
};

/// 焦點所在的面板：粗線，沒有顏色的截圖裏也看得出焦點在哪。
pub const THICK: Strokes = Strokes {
    tl: "┏",
    tr: "┓",
    bl: "┗",
    br: "┛",
    h: "━",
    v: "┃",
};

/// 畫框，交回內框。`title` 擺在頂邊，`foot` 擺在底邊右側。
pub fn frame(
    buf: &mut Buffer,
    rect: Rect,
    strokes: &Strokes,
    style: Style,
    title: &Line,
    foot: Option<&Line>,
) -> Rect {
    let s = stroke();
    // 兩格一筆時，框寬要是偶數，單出來那一格留在框外。
    let w = rect.width - rect.width % s;
    if w < 2 * s || rect.height < 2 {
        return Rect::new(rect.x, rect.y, 0, 0);
    }
    let (x0, y0) = (rect.x, rect.y);
    let right = x0 + w - s;
    let bottom = y0 + rect.height - 1;
    rule(
        buf, x0, right, y0, strokes.tl, strokes.tr, strokes.h, style, s,
    );
    rule(
        buf, x0, right, bottom, strokes.bl, strokes.br, strokes.h, style, s,
    );
    for y in y0 + 1..bottom {
        put(buf, x0, y, strokes.v, style, s);
        put(buf, right, y, strokes.v, style, s);
    }
    // 標題從第二筆起擺；寫完補齊到筆的格點上，後面的筆纔接得上。
    let room = (right - x0).saturating_sub(s);
    let used = put_line(buf, x0 + s, y0, title, room.saturating_sub(s));
    if !used.is_multiple_of(s) {
        // 兩格一筆時，奇數寬的標題後面補一格空，後面的筆纔落在格點上。
        put(buf, x0 + s + used, y0, " ", style, 1);
    }
    if let Some(foot) = foot {
        let fw = foot.iter().map(|sp| str_width(&sp.text)).sum::<usize>() as u16;
        if fw + 2 * s < room {
            let at = right - fw - s;
            let at = at - (at - x0) % s;
            let used = put_line(buf, at, bottom, foot, fw);
            if !used.is_multiple_of(s) {
                put(buf, at + used, bottom, " ", style, 1);
            }
        }
    }
    Rect::new(x0 + s, y0 + 1, w - 2 * s, rect.height - 2)
}

#[allow(clippy::too_many_arguments)]
fn rule(
    buf: &mut Buffer,
    x0: u16,
    right: u16,
    y: u16,
    l: &str,
    r: &str,
    h: &str,
    style: Style,
    s: u16,
) {
    put(buf, x0, y, l, style, s);
    let mut x = x0 + s;
    while x < right {
        put(buf, x, y, h, style, s);
        x += s;
    }
    put(buf, right, y, r, style, s);
}
