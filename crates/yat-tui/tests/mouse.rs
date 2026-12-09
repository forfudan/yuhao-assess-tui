//! 點擊按上一幀記下的佈局查：點列頭排序，點行選方案。

mod common;
use ratatui::buffer::Buffer;
use ratatui::crossterm::event::{MouseButton, MouseEventKind};
use ratatui::layout::Rect;

#[test]
fn clicking_the_league_table() {
    let mut app = common::app();
    let mut buf = Buffer::empty(Rect::new(0, 0, 120, 40));
    let seats = yat_tui::draw::draw(&mut buf, &mut app);
    let league = seats.league.clone().expect("聯賽表的佈局");
    // 點第三列（常用國字）的列頭：按它升序。
    let (x0, _, col) = league.columns[2];
    yat_tui::run::mouse(
        &mut app,
        &seats,
        MouseEventKind::Down(MouseButton::Left),
        x0,
        league.header_y,
    );
    assert_eq!(app.sort, Some((col, false)));
    // 再畫一幀（排序變了，行序跟着變），點第五行。
    let seats = yat_tui::draw::draw(&mut buf, &mut app);
    let league = seats.league.clone().unwrap();
    let (y, scheme) = league.rows[4];
    yat_tui::run::mouse(
        &mut app,
        &seats,
        MouseEventKind::Down(MouseButton::Left),
        30,
        y,
    );
    assert_eq!(app.scheme, scheme);
    assert_eq!(app.focus, yat_core::action::Panel::Main);
}
