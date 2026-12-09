//! 顏色。只用終端的具名色與 256 色，跟着使用者的終端主題走。

use ratatui::style::{Color, Modifier, Style};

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
