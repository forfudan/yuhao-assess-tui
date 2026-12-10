//! 事件迴圈：一條線程讀輸入送進通道，主迴圈阻塞地等。沒有輪詢，閒着不耗電。

use std::io::{stdout, Write};
use std::sync::mpsc;

use ratatui::crossterm::event::{
    self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, KeyEventKind, KeyModifiers,
    MouseButton, MouseEventKind,
};
use ratatui::crossterm::execute;
use ratatui::crossterm::terminal::{enable_raw_mode, EnterAlternateScreen};
use ratatui::layout::{Position, Rect};
use yat_core::action::{Action, Panel};
use yat_core::app::{view_rows, App, ViewRow};

use crate::keys::{action_for, Key};
use crate::layout::Seats;

/// 拿下終端：先裝 panic hook，再 raw 模式、備用屏幕、鼠標。
///
/// **不用 `ratatui::init()`**：它的 hook 用 `restore()`，失敗時 `eprintln!`，
/// 窗口已關時那一句又 panic，於是在 hook 裏 abort。這裏用 `try_restore()`，
/// 並且在 hook 裏先把鼠標還回去。
struct Screen {
    terminal: std::mem::ManuallyDrop<ratatui::DefaultTerminal>,
}

impl Screen {
    fn enter() -> std::io::Result<Screen> {
        let previous = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            let _ = execute!(stdout(), DisableMouseCapture);
            let _ = ratatui::try_restore();
            previous(info);
        }));
        enable_raw_mode()?;
        let terminal =
            match execute!(stdout(), EnterAlternateScreen, EnableMouseCapture).and_then(|()| {
                ratatui::Terminal::new(ratatui::backend::CrosstermBackend::new(stdout()))
            }) {
                Ok(t) => t,
                Err(e) => {
                    let _ = execute!(stdout(), DisableMouseCapture);
                    let _ = ratatui::try_restore();
                    return Err(e);
                }
            };
        Ok(Screen {
            terminal: std::mem::ManuallyDrop::new(terminal),
        })
    }
}

impl Drop for Screen {
    fn drop(&mut self) {
        // panic 正在展開：終端交給 hook 還原，這裏只放掉值。
        if std::thread::panicking() {
            // SAFETY: 之後不再碰 `self.terminal`，這是它唯一被放掉的地方。
            unsafe { std::mem::ManuallyDrop::drop(&mut self.terminal) };
            return;
        }
        let _ = execute!(stdout(), DisableMouseCapture);
        let _ = self.terminal.show_cursor();
        let _ = ratatui::try_restore();
        let _ = stdout().flush();
    }
}

pub fn key_of(code: KeyCode, mods: KeyModifiers) -> Option<Key> {
    let ctrl = mods.contains(KeyModifiers::CONTROL);
    Some(match code {
        KeyCode::Char(c) if ctrl => Key::Ctrl(c.to_ascii_lowercase()),
        KeyCode::Char(c) => Key::Char(c),
        KeyCode::Tab => Key::Tab,
        KeyCode::BackTab => Key::BackTab,
        KeyCode::Enter => Key::Enter,
        KeyCode::Esc => Key::Esc,
        KeyCode::Up => Key::Up,
        KeyCode::Down => Key::Down,
        KeyCode::Left => Key::Left,
        KeyCode::Right => Key::Right,
        KeyCode::PageUp => Key::PageUp,
        KeyCode::PageDown => Key::PageDown,
        KeyCode::Home => Key::Home,
        KeyCode::End => Key::End,
        _ => return None,
    })
}

/// 點擊與滾輪：按上一幀記下的佈局查，不重算。
pub fn mouse(app: &mut App, seats: &Seats, kind: MouseEventKind, x: u16, y: u16) {
    let at = Position::new(x, y);
    let hit = |r: Rect| r.contains(at);
    let panel = [
        (seats.schemes, Panel::Schemes),
        (seats.views, Panel::Views),
        (seats.main, Panel::Main),
        (seats.detail, Panel::Detail),
    ]
    .into_iter()
    .find(|(r, _)| hit(*r));
    let Some((rect, p)) = panel else { return };
    // 幫助頁開着時鍵都不動狀態，點擊也一樣：點一下只是關掉它。
    if app.help {
        match kind {
            MouseEventKind::Down(_) => app.help = false,
            MouseEventKind::ScrollDown => app.apply(Action::Down),
            MouseEventKind::ScrollUp => app.apply(Action::Up),
            _ => {}
        }
        return;
    }
    // 只認框裏畫了行的那幾行；點在邊框上不算。
    let inside = y > rect.y && y + 1 < rect.bottom();
    match kind {
        MouseEventKind::ScrollDown | MouseEventKind::ScrollUp => {
            let back = app.focus;
            app.focus = p;
            app.apply(match kind {
                MouseEventKind::ScrollDown => Action::Down,
                _ => Action::Up,
            });
            app.focus = back;
        }
        MouseEventKind::Down(MouseButton::Left) => {
            app.focus = p;
            let row = y.saturating_sub(rect.y + 1) as usize;
            match p {
                Panel::Schemes => {
                    let h = rect.height.saturating_sub(2) as usize;
                    let top = window(app.scheme, app.schemes.len(), h);
                    if inside && top + row < app.schemes.len() {
                        app.select_scheme(top + row);
                    }
                }
                Panel::Views => {
                    let rows = view_rows();
                    let h = rect.height.saturating_sub(2) as usize;
                    let top = window(app.view_row, rows.len(), h);
                    if let Some(ViewRow::Item(_)) = rows.get(top + row) {
                        if inside && app.view_row != top + row {
                            app.select_view_row(top + row);
                        }
                    }
                }
                Panel::Main => {
                    if let Some(l) = &seats.league {
                        let col = l
                            .columns
                            .iter()
                            .find(|(a, b, _)| x >= *a && x < *b)
                            .map(|c| c.2);
                        if y == l.header_y {
                            if let Some(c) = col {
                                app.sort_by(c);
                            }
                        } else if let Some(&(_, scheme)) = l.rows.iter().find(|(ry, _)| *ry == y) {
                            app.select_scheme(scheme);
                            if let Some(c) = col {
                                app.column = c;
                            }
                        }
                    }
                }
                _ => {}
            }
        }
        _ => {}
    }
}

/// 與 `draw::window` 同一條規矩：游標行留在窗口中間。
fn window(at: usize, len: usize, height: usize) -> usize {
    if height == 0 || len <= height {
        return 0;
    }
    at.saturating_sub(height / 2).min(len - height)
}

pub fn run(app: &mut App) -> std::io::Result<()> {
    let mut screen = Screen::enter()?;
    let (tx, rx) = mpsc::channel::<Event>();
    std::thread::spawn(move || {
        while let Ok(ev) = event::read() {
            if tx.send(ev).is_err() {
                break;
            }
        }
    });
    let mut seats = Seats::default();
    loop {
        screen.terminal.draw(|f| {
            seats = crate::draw::draw(f.buffer_mut(), app);
        })?;
        let Ok(ev) = rx.recv() else { break };
        match ev {
            Event::Key(k) if k.kind != KeyEventKind::Release => {
                if let Some(a) = key_of(k.code, k.modifiers).and_then(action_for) {
                    app.apply(a);
                }
            }
            Event::Mouse(m) => mouse(app, &seats, m.kind, m.column, m.row),
            _ => {}
        }
        if app.quit {
            break;
        }
    }
    Ok(())
}
