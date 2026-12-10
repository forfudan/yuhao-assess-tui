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

use crate::keys::Key;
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
        KeyCode::Backspace => Key::Backspace,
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
    // 輸入框開着：鼠標不動狀態（不然改的、搜的對象會在底下換掉）。
    if app.prompt.is_some() {
        return;
    }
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
                    // 單方案視圖的表：點一下停游標，再點同一格打開詳情（同網站點數值）。
                    if let Some(&(_, _, _, r, c)) = seats
                        .cells
                        .iter()
                        .find(|(cy, x0, x1, _, _)| *cy == y && x >= *x0 && x < *x1)
                    {
                        if let Some(doc) = app.current_doc() {
                            let at = doc
                                .pick
                                .as_ref()
                                .and_then(|p| p.columns.iter().position(|&k| k == c));
                            if let Some(ci) = at {
                                if app.cursor == (r, ci) {
                                    app.apply(Action::Enter);
                                } else {
                                    app.cursor = (r, ci);
                                }
                            }
                        }
                        return;
                    }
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

/// 事件迴圈收的東西：鍵盤鼠標，與在跑的活報回來的進度和結果。
enum Msg {
    Input(Event),
    Progress(String),
    Done(yat_core::jobs::Outcome),
}

/// OSC 52：讓終端把字寫進剪貼板（遠端 ssh 也行）。
pub fn osc52(text: &str) -> String {
    format!("\x1b]52;c;{}\x07", base64(text.as_bytes()))
}

fn base64(bytes: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let b = [
            chunk[0],
            *chunk.get(1).unwrap_or(&0),
            *chunk.get(2).unwrap_or(&0),
        ];
        let n = (b[0] as u32) << 16 | (b[1] as u32) << 8 | b[2] as u32;
        for i in 0..4 {
            if i <= chunk.len() {
                out.push(T[(n >> (18 - 6 * i) & 63) as usize] as char);
            } else {
                out.push('=');
            }
        }
    }
    out
}

pub fn run(app: &mut App, env: std::sync::Arc<yat_core::jobs::Env>) -> std::io::Result<()> {
    let mut screen = Screen::enter()?;
    let (tx, rx) = mpsc::channel::<Msg>();
    let input = tx.clone();
    std::thread::spawn(move || {
        while let Ok(ev) = event::read() {
            if input.send(Msg::Input(ev)).is_err() {
                break;
            }
        }
    });
    let mut seats = Seats::default();
    loop {
        screen.terminal.draw(|f| {
            seats = crate::draw::draw(f.buffer_mut(), app);
        })?;
        if let Some(text) = app.clipboard.take() {
            let mut out = stdout();
            let _ = out.write_all(osc52(&text).as_bytes());
            let _ = out.flush();
        }
        if let Some(request) = app.request.take() {
            let (tx, env) = (tx.clone(), env.clone());
            std::thread::spawn(move || {
                let progress_tx = tx.clone();
                let outcome = env.run(request, &mut |step| {
                    let _ = progress_tx.send(Msg::Progress(step.to_string()));
                });
                let _ = tx.send(Msg::Done(outcome));
            });
        }
        let Ok(msg) = rx.recv() else { break };
        match msg {
            Msg::Input(Event::Key(k)) if k.kind != KeyEventKind::Release => {
                if let Some(key) = key_of(k.code, k.modifiers) {
                    crate::keys::dispatch(app, key);
                }
            }
            Msg::Input(Event::Mouse(m)) => mouse(app, &seats, m.kind, m.column, m.row),
            Msg::Input(_) => {}
            Msg::Progress(step) => app.progress(&step),
            Msg::Done(outcome) => app.finish(outcome),
        }
        if app.quit {
            break;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn base64_matches_the_standard_alphabet() {
        assert_eq!(super::base64(b""), "");
        assert_eq!(super::base64(b"f"), "Zg==");
        assert_eq!(super::base64(b"fo"), "Zm8=");
        assert_eq!(super::base64(b"foo"), "Zm9v");
        assert_eq!(super::base64("的".as_bytes()), "55qE");
        assert_eq!(super::osc52("a"), "\x1b]52;c;YQ==\x07");
    }
}
