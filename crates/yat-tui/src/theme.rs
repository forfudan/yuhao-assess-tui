//! 顏色。只用終端的具名色與 256 色，跟着使用者的終端主題走。
//!
//! 設了 `NO_COLOR`（<https://no-color.org>）就一概不上色，只留粗體、底線、反白：
//! 焦點靠粗框、游標靠 `>`，本來就不靠顏色。

use std::sync::atomic::{AtomicBool, Ordering};

use ratatui::style::{Color, Modifier, Style};

static PLAIN: AtomicBool = AtomicBool::new(false);

/// 不上色（`NO_COLOR`）。啓動時設一次。
pub fn set_plain(plain: bool) {
    PLAIN.store(plain, Ordering::Relaxed);
}

/// 不上色時把顏色拿掉，修飾留着；游標行改用反白，免得看不出在哪一行。
pub fn styled(style: Style) -> Style {
    if !PLAIN.load(Ordering::Relaxed) {
        return style;
    }
    let mut out = Style {
        add_modifier: style.add_modifier,
        ..Style::default()
    };
    if style.bg.is_some() {
        out = out.add_modifier(Modifier::REVERSED);
    }
    out
}

pub fn border(focused: bool) -> Style {
    match focused {
        true => Style::default()
            .fg(Color::Green)
            .add_modifier(Modifier::BOLD),
        false => Style::default().fg(Color::DarkGray),
    }
}

pub fn title(focused: bool) -> Style {
    match focused {
        true => Style::default()
            .fg(Color::Green)
            .add_modifier(Modifier::BOLD),
        false => Style::default(),
    }
}

/// 游標行：焦點在這一欄時藍底，不在時只加粗。
pub fn cursor(focused: bool) -> Style {
    match focused {
        true => Style::default()
            .bg(Color::Blue)
            .fg(Color::White)
            .add_modifier(Modifier::BOLD),
        false => Style::default().add_modifier(Modifier::BOLD),
    }
}

/// 游標所在的那一格（聯賽表的列游標 × 行游標）。
pub fn cursor_cell() -> Style {
    Style::default()
        .bg(Color::Cyan)
        .fg(Color::Black)
        .add_modifier(Modifier::BOLD)
}

pub fn header() -> Style {
    Style::default()
        .fg(Color::Yellow)
        .add_modifier(Modifier::BOLD)
}

pub fn heading() -> Style {
    Style::default()
        .fg(Color::Magenta)
        .add_modifier(Modifier::BOLD)
}

pub fn dim() -> Style {
    Style::default().fg(Color::DarkGray)
}

pub fn chosen() -> Style {
    Style::default()
        .fg(Color::Black)
        .bg(Color::Green)
        .add_modifier(Modifier::BOLD)
}

pub fn key() -> Style {
    Style::default()
        .fg(Color::Cyan)
        .add_modifier(Modifier::BOLD)
}

pub fn warn() -> Style {
    Style::default().fg(Color::Red)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_keeps_modifiers_and_reverses_backgrounds() {
        set_plain(true);
        let s = styled(cursor(true));
        assert_eq!(s.fg, None);
        assert_eq!(s.bg, None);
        assert!(s.add_modifier.contains(Modifier::REVERSED | Modifier::BOLD));
        set_plain(false);
        assert_eq!(styled(cursor(true)).bg, Some(Color::Blue));
    }
}
