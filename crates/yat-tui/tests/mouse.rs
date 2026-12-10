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

#[test]
fn clicking_a_single_view_cell_selects_it_and_a_second_click_opens_it() {
    let mut app = common::app();
    let row = yat_core::app::view_rows()
        .iter()
        .position(|r| {
            *r == yat_core::app::ViewRow::Item(yat_core::app::View::Single(
                yat_core::app::Analysis::ShortCode,
            ))
        })
        .unwrap();
    app.select_view_row(row);
    let mut buf = Buffer::empty(Rect::new(0, 0, 120, 40));
    let seats = yat_tui::draw::draw(&mut buf, &mut app);
    // 第三行（N=10）、北語那一列（表的第 2 列）。
    let &(y, x0, _, r, c) = seats
        .cells
        .iter()
        .find(|s| s.3 == 2 && s.4 == 2)
        .expect("這一格畫出來了");
    let click = |app: &mut yat_core::app::App, seats: &yat_tui::layout::Seats| {
        yat_tui::run::mouse(app, seats, MouseEventKind::Down(MouseButton::Left), x0, y)
    };
    click(&mut app, &seats);
    assert_eq!(app.cursor, (r, 1), "停在這一格（可點的第二列）");
    assert!(app.drill.is_none());
    let seats = yat_tui::draw::draw(&mut buf, &mut app);
    click(&mut app, &seats);
    assert_eq!(app.drill, Some((r, c)), "再點一下打開");
}

#[test]
fn wide_pick_tables_still_scroll_sideways_past_the_last_pick_column() {
    let mut app = common::app();
    let row = yat_core::app::view_rows()
        .iter()
        .position(|r| {
            *r == yat_core::app::ViewRow::Item(yat_core::app::View::Single(
                yat_core::app::Analysis::Dynamic,
            ))
        })
        .unwrap();
    app.select_view_row(row);
    app.focus = yat_core::action::Panel::Main;
    let mut buf = Buffer::empty(Rect::new(0, 0, 90, 30));
    yat_tui::draw::draw(&mut buf, &mut app);
    // 動態選重可點兩列（全碼、出簡）：l 到出簡，再 l 兩下是捲表，説明那一列捲進來。
    for _ in 0..3 {
        app.apply(yat_core::action::Action::Right);
        yat_tui::draw::draw(&mut buf, &mut app);
    }
    assert_eq!(app.cursor.1, 1);
    assert!(app.main_hscroll > 0, "畫完沒被拉回去");
    // 輸入框開着時點擊不動狀態。
    app.prompt = Some(yat_core::app::Prompt {
        kind: yat_core::app::PromptKind::Search,
        text: String::new(),
    });
    let seats = yat_tui::draw::draw(&mut buf, &mut app);
    let before = app.scheme;
    yat_tui::run::mouse(
        &mut app,
        &seats,
        MouseEventKind::Down(MouseButton::Left),
        seats.schemes.x + 2,
        seats.schemes.y + 3,
    );
    assert_eq!(app.scheme, before);
}
