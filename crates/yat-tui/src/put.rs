//! 往緩衝裏擺字。**一律走這裏，不用 ratatui 的 Paragraph／Table／Block**：
//! 它們按純 Annex #11 擺格子，私用區與歧義寬的字會蓋住隔壁的字。

use ratatui::buffer::Buffer;
use ratatui::style::Style;
use unicode_segmentation::UnicodeSegmentation;

use crate::width::{ambiguous_is_wide, drawn_width, grapheme_width};

/// 從 `(x, y)` 起擺 `s`，最多 `limit` 格；回傳用掉幾格。放不下的字素簇整個不擺。
///
/// 終端畫兩格、ratatui 只給一格的字（私用區、歧義寬終端上的歧義字），後面補
/// 一格：歧義寬的終端自己也把它當兩格，游標已經跳過去了，所以那一格標 `skip`，
/// 不讓差量輸出往那裏寫字；私用區在一格的終端上，補一個空格。
pub fn put(buf: &mut Buffer, x: u16, y: u16, s: &str, style: Style, limit: u16) -> u16 {
    let s = &visible(s);
    let area = buf.area;
    if y < area.y || y >= area.bottom() {
        return 0;
    }
    let limit = limit.min(area.right().saturating_sub(x));
    let mut used: u16 = 0;
    for g in s.graphemes(true) {
        let w = grapheme_width(g) as u16;
        if w == 0 {
            continue;
        }
        if used + w > limit {
            break;
        }
        let at = x + used;
        let drawn = (drawn_width(g) as u16).max(1);
        // ⚠️ **寫字的格一律清掉 `skip`**：先畫的框在這裏留過補格，標着 `skip`，
        // 不清的話差量輸出不送這一格，字就到不了終端。
        let style = crate::theme::styled(style);
        let cell = &mut buf[(at, y)];
        cell.set_symbol(g).set_style(style);
        cell.skip = false;
        for i in 1..w {
            let cell = &mut buf[(at + i, y)];
            if i < drawn {
                // ratatui 自己知道這是寬字，後面那一格照它的規矩清空。
                cell.reset();
                cell.set_style(style);
            } else {
                cell.set_symbol(" ").set_style(style);
                cell.skip = ambiguous_is_wide();
            }
        }
        used += w;
    }
    used
}

/// 控制字元（C0、DEL、C1）換成空格。
///
/// ⚠️ 存檔是使用者給的檔，名字或描述裏帶 ESC 就是往終端裏送轉義序列：改顏色、
/// 清屏、改窗口標題、經 OSC 52 寫剪貼板。`\t` `\n` 也一樣換掉，它們會把版面推歪。
pub fn visible(s: &str) -> std::borrow::Cow<'_, str> {
    let bad = |c: char| c.is_control();
    if s.chars().any(bad) {
        std::borrow::Cow::Owned(s.chars().map(|c| if bad(c) { ' ' } else { c }).collect())
    } else {
        std::borrow::Cow::Borrowed(s)
    }
}

/// 一行去掉左邊 `offset` 格（橫向捲動）。寬字被切在中間就連它一起去掉，補一個空格。
pub fn crop(line: &Line, offset: usize) -> Line {
    if offset == 0 {
        return line.clone();
    }
    let mut skipped = 0;
    let mut out = Vec::new();
    for span in line {
        if skipped >= offset {
            out.push(span.clone());
            continue;
        }
        let mut kept = String::new();
        for g in span.text.graphemes(true) {
            let w = crate::width::grapheme_width(g);
            if skipped >= offset {
                kept.push_str(g);
            } else if skipped + w > offset {
                kept.push_str(&" ".repeat(skipped + w - offset));
                skipped += w;
            } else {
                skipped += w;
            }
        }
        if !kept.is_empty() {
            out.push(Span::new(kept, span.style));
        }
    }
    out
}

/// 一行裏的一段：字與樣式。
#[derive(Debug, Clone)]
pub struct Span {
    pub text: String,
    pub style: Style,
}

impl Span {
    pub fn new(text: impl Into<String>, style: Style) -> Span {
        Span {
            text: text.into(),
            style,
        }
    }
    pub fn raw(text: impl Into<String>) -> Span {
        Span::new(text, Style::default())
    }
}

pub type Line = Vec<Span>;

pub fn line_width(line: &Line) -> usize {
    line.iter().map(|s| crate::width::str_width(&s.text)).sum()
}

/// 擺一行，回傳用掉幾格。
pub fn put_line(buf: &mut Buffer, x: u16, y: u16, line: &Line, limit: u16) -> u16 {
    let mut used = 0;
    for span in line {
        if used >= limit {
            break;
        }
        used += put(buf, x + used, y, &span.text, span.style, limit - used);
    }
    used
}

/// 用 `style` 塗滿一個矩形（不動字）。
pub fn paint(buf: &mut Buffer, area: ratatui::layout::Rect, style: Style) {
    let style = crate::theme::styled(style);
    let area = area.intersection(buf.area);
    for y in area.top()..area.bottom() {
        for x in area.left()..area.right() {
            buf[(x, y)].set_style(style);
        }
    }
}

/// 清空一個矩形。
pub fn clear(buf: &mut Buffer, area: ratatui::layout::Rect) {
    let area = area.intersection(buf.area);
    for y in area.top()..area.bottom() {
        for x in area.left()..area.right() {
            buf[(x, y)].reset();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn control_characters_never_reach_the_terminal() {
        assert_eq!(visible("a\tb\u{1b}[31mc\n"), "a b [31mc ");
        assert_eq!(visible("靈明"), "靈明");
    }

    #[test]
    fn crop_drops_whole_clusters() {
        let line = vec![Span::raw("ab"), Span::raw("中文x")];
        let t = |l: Line| l.iter().map(|s| s.text.clone()).collect::<String>();
        assert_eq!(t(crop(&line, 1)), "b中文x");
        assert_eq!(t(crop(&line, 3)), " 文x");
        assert_eq!(t(crop(&line, 6)), "x");
    }
}
