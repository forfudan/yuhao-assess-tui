//! 狀態 → 畫面。只寫回畫了纔知道的東西：各欄的高度、夾好的捲動位置。

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use yat_core::action::{Action, Panel};
use yat_core::app::{view_rows, App, PromptKind, View, ViewRow};
use yat_core::doc::Align;
use yat_core::league::{self, Kind};

use crate::chrome::{frame, THICK, THIN};
use crate::keys::keys_of;
use crate::layout::{seats, LeagueSeats, Seats};
use crate::put::{clear, paint, put, put_line, Line, Span};
use crate::render::{self, pad, wrap, GAP};
use crate::theme;
use crate::width::{elide, str_width};

/// 畫一幀，交回這一幀的佈局。
pub fn draw(buf: &mut Buffer, app: &mut App) -> Seats {
    let area = buf.area;
    clear(buf, area);
    // 背景的活換掉或加了方案之後，打開着的詳情可能沒有那一格了。
    app.sync_drill();
    let mut s = seats(area);
    schemes(buf, app, s.schemes);
    views(buf, app, s.views);
    let (league, cells) = main(buf, app, s.main);
    s.league = league;
    s.cells = cells;
    if s.detail.height > 0 {
        detail(buf, app, s.detail);
    }
    status(buf, app, s.status);
    if app.help {
        help(buf, app, area);
    }
    s
}

fn panel(
    buf: &mut Buffer,
    app: &App,
    rect: Rect,
    which: Panel,
    title: &str,
    foot: Option<String>,
) -> Rect {
    let focused = app.focus == which && !app.help;
    let strokes = if focused { &THICK } else { &THIN };
    let t: Line = vec![
        Span::new(format!("[{}]", which.number()), theme::key()),
        Span::new(title.to_string(), theme::title(focused)),
    ];
    let f = foot.map(|f| vec![Span::new(f, theme::dim())]);
    frame(buf, rect, strokes, theme::border(focused), &t, f.as_ref())
}

/// 讓第 `at` 行留在 `height` 行的窗口裏：回傳窗口頂行。
fn window(at: usize, len: usize, height: usize) -> usize {
    if height == 0 || len <= height {
        return 0;
    }
    at.saturating_sub(height / 2).min(len - height)
}

fn cursor_row(buf: &mut Buffer, inner: Rect, y: u16, text: &Line, focused: bool) {
    let style = theme::cursor(focused);
    paint(buf, Rect::new(inner.x, y, inner.width, 1), style);
    put(buf, inner.x, y, ">", style, 1);
    let restyled: Line = text
        .iter()
        .map(|s| Span::new(s.text.clone(), s.style.patch(style)))
        .collect();
    put_line(
        buf,
        inner.x + 1,
        y,
        &restyled,
        inner.width.saturating_sub(1),
    );
}

fn schemes(buf: &mut Buffer, app: &mut App, rect: Rect) {
    let shown = app.shown.iter().filter(|&&v| v).count();
    let foot = match shown == app.schemes.len() {
        true => format!("{}/{}", app.scheme + 1, app.schemes.len()),
        false => format!("{}/{} 對比{}", app.scheme + 1, app.schemes.len(), shown),
    };
    let inner = panel(buf, app, rect, Panel::Schemes, "方案", Some(foot));
    let h = inner.height as usize;
    app.panel_heights[0] = h;
    let top = window(app.scheme, app.schemes.len(), h);
    for (i, s) in app.schemes.iter().enumerate().skip(top).take(h) {
        let y = inner.y + (i - top) as u16;
        let name = league::marked_name(s);
        let room = inner.width.saturating_sub(2) as usize;
        // 移出聯賽表的方案：名字前一個 `-`，暗色。
        let line: Line = match app.shown.get(i).copied().unwrap_or(true) {
            true => vec![Span::raw(" "), Span::raw(elide(&name, room))],
            false => vec![
                Span::new("-", theme::dim()),
                Span::new(elide(&name, room), theme::dim()),
            ],
        };
        if i == app.scheme {
            cursor_row(buf, inner, y, &line, app.focus == Panel::Schemes);
        } else {
            put_line(buf, inner.x + 1, y, &line, inner.width.saturating_sub(1));
        }
    }
}

fn views(buf: &mut Buffer, app: &mut App, rect: Rect) {
    let inner = panel(buf, app, rect, Panel::Views, "指標", None);
    let rows = view_rows();
    let h = inner.height as usize;
    app.panel_heights[1] = h;
    let top = window(app.view_row, rows.len(), h);
    for (i, r) in rows.iter().enumerate().skip(top).take(h) {
        let y = inner.y + (i - top) as u16;
        match r {
            ViewRow::Heading(t) => {
                put(buf, inner.x, y, t, theme::heading(), inner.width);
            }
            ViewRow::Item(v) => {
                let label = match v {
                    View::League(k) => k.label(),
                    View::Single(a) => a.label(),
                };
                let line: Line = vec![Span::raw(format!(" {label}"))];
                if i == app.view_row {
                    cursor_row(buf, inner, y, &line, app.focus == Panel::Views);
                } else {
                    put_line(buf, inner.x + 1, y, &line, inner.width.saturating_sub(1));
                }
            }
        }
    }
}

type CellSeats = Vec<(u16, u16, u16, usize, usize)>;

fn main(buf: &mut Buffer, app: &mut App, rect: Rect) -> (Option<LeagueSeats>, CellSeats) {
    match app.view() {
        View::League(kind) => (league_panel(buf, app, rect, kind), Vec::new()),
        View::Single(a) => {
            let name = app.selected().map(|s| s.name.clone()).unwrap_or_default();
            let drill = app.drill_doc();
            let title = match (&drill, app.query.is_empty()) {
                (Some(_), true) => format!("{} — {name} › 詳情", a.label()),
                (Some(_), false) => format!("{} — {name} › 詳情 /{}", a.label(), app.query),
                (None, false) => format!("{} — {name} /{}", a.label(), app.query),
                (None, true) => format!("{} — {name}", a.label()),
            };
            let inner = panel(buf, app, rect, Panel::Main, &title, None);
            let width = inner.width as usize;
            let h = inner.height as usize;
            app.panel_heights[2] = h;
            let mut cells = Vec::new();
            let lines = match drill {
                Some(d) => {
                    let lines = render::render(&d, width);
                    app.drill_scroll = app.drill_scroll.min(lines.len().saturating_sub(h));
                    lines
                }
                None => {
                    let bins = render::bins_for(width);
                    app.bin = app.bin.map(|b| b.min(bins - 1));
                    let doc = app.doc(a, bins);
                    let cell = app.cursor_cell(&doc);
                    if let (Some((r, c)), Some(p)) = (cell, &doc.pick) {
                        app.cursor = (r, p.columns.iter().position(|&x| x == c).unwrap_or(0));
                    }
                    let (lines, spot, all) = render::render_with(&doc, width, cell);
                    cells = all;
                    let max_top = lines.len().saturating_sub(h);
                    if let Some(sp) = spot {
                        // 游標那一格留在窗口裏；在第一行時連表頭與上面的說明一起看得到，
                        // 在最後一行時連下面的註腳一起看得到。
                        let last = doc.pick_rows().saturating_sub(1);
                        if app.cursor.0 == 0 && sp.line < h {
                            app.main_scroll = 0;
                        } else if app.cursor.0 == last && sp.line >= max_top {
                            app.main_scroll = max_top;
                        } else if sp.line < app.main_scroll + 1 {
                            app.main_scroll = sp.line.saturating_sub(1);
                        } else if sp.line >= app.main_scroll + h {
                            app.main_scroll = sp.line + 1 - h;
                        }
                        // 橫向只在游標換格時跟：游標在邊上再按 h/l 是捲表，別拉回來。
                        if app.cursor_drawn != cell {
                            if sp.x1 > app.main_hscroll + width {
                                app.main_hscroll = sp.x1 - width;
                            }
                            if sp.x0 < app.main_hscroll {
                                app.main_hscroll = sp.x0;
                            }
                        }
                    }
                    app.cursor_drawn = cell;
                    app.main_scroll = app.main_scroll.min(max_top);
                    lines
                }
            };
            let top = match app.drill {
                Some(_) => app.drill_scroll,
                None => app.main_scroll,
            };
            // 表比主表寬：h/l 左右捲，夾在最寬那一行以內。
            let widest = lines.iter().map(crate::put::line_width).max().unwrap_or(0);
            let max_left = widest.saturating_sub(width);
            app.main_hscroll = app.main_hscroll.min(max_left);
            let mut foot = Vec::new();
            if max_left > 0 {
                let mut arrows = String::new();
                if app.main_hscroll > 0 {
                    arrows.push('<');
                }
                arrows.push_str(" h/l ");
                if app.main_hscroll < max_left {
                    arrows.push('>');
                }
                foot.push(arrows);
            }
            if lines.len() > h {
                foot.push(format!(
                    "{}-{}/{}",
                    top + 1,
                    (top + h).min(lines.len()),
                    lines.len()
                ));
            }
            if !foot.is_empty() {
                // 再畫一次框，帶上捲動位置。
                panel(buf, app, rect, Panel::Main, &title, Some(foot.join(" ")));
            }
            for (i, l) in lines.iter().skip(top).take(h).enumerate() {
                let l = crate::put::crop(l, app.main_hscroll);
                put_line(buf, inner.x, inner.y + i as u16, &l, inner.width);
            }
            // 看得見的格記下來，點擊按它查。
            let left = app.main_hscroll;
            let seats = cells
                .into_iter()
                .filter(|&(line, x0, x1, _, _)| {
                    line >= top && line < top + h && x1 > left && x0 < left + width
                })
                .map(|(line, x0, x1, r, c)| {
                    (
                        inner.y + (line - top) as u16,
                        inner.x + x0.saturating_sub(left) as u16,
                        inner.x + (x1 - left).min(width) as u16,
                        r,
                        c,
                    )
                })
                .collect();
            (None, seats)
        }
    }
}

fn league_panel(buf: &mut Buffer, app: &mut App, rect: Rect, kind: Kind) -> Option<LeagueSeats> {
    let title = format!("對比 — {}", kind.label());
    let t = app.league_table(kind);
    let found = t.rows.iter().position(|r| r.scheme == app.scheme);
    let at = found.unwrap_or(0);
    let foot = match found {
        Some(i) => format!("{}/{}", i + 1, t.rows.len()),
        None => format!("-/{}", t.rows.len()),
    };
    let inner = panel(buf, app, rect, Panel::Main, &title, Some(foot));
    if inner.width == 0 || inner.height == 0 {
        return None;
    }
    let focused = app.focus == Panel::Main && !app.help;
    let mut y = inner.y;
    // 選項行。
    let mut choice: Line = Vec::new();
    if kind.uses_frequency() {
        let opts: Vec<String> = league::FREQUENCIES.iter().map(|s| s.to_string()).collect();
        choice = render::choice("字頻", &opts, Some(app.frequency), "f/F");
    } else if kind.uses_full_short() {
        let opts = vec!["全碼".to_string(), "簡碼".to_string()];
        choice = render::choice("碼", &opts, Some(app.code as usize), "t");
    }
    if !choice.is_empty() {
        put_line(buf, inner.x, y, &choice, inner.width);
        y += 1;
    }
    let footnote =
        "† 出簡不出全 ‡ 選重編碼化：重碼算法不可直接比較，排序時置於末尾。缺字：缺字超過字集 1%。";
    let mut notes = wrap(footnote, theme::dim(), inner.width as usize);
    let room = inner.bottom().saturating_sub(y);
    // 註腳放得下、表身還留得住三行纔畫；矮屏先讓給表。
    if notes.len() as u16 + 1 + 3 > room {
        notes.clear();
    }
    let body_h = room.saturating_sub(if notes.is_empty() {
        0
    } else {
        notes.len() as u16 + 1
    });
    let notes_top = inner.bottom() - notes.len() as u16;
    for (i, n) in notes.iter().enumerate() {
        put_line(buf, inner.x, notes_top + i as u16, n, inner.width);
    }
    if body_h < 2 {
        return None;
    }

    // 列寬：方案名一列凍住，數據列按可見與否橫向捲。
    let name_w = t
        .rows
        .iter()
        .map(|r| str_width(&r.name))
        .chain(std::iter::once(str_width("方案名")))
        .max()
        .unwrap_or(6)
        .min(18);
    let arrow = |c: usize| match app.sort {
        Some((col, false)) if col == c => "↑",
        Some((col, true)) if col == c => "↓",
        _ => "",
    };
    let widths: Vec<usize> = (0..t.columns.len())
        .map(|c| {
            t.rows
                .iter()
                .map(|r| str_width(&r.cells[c].text))
                .chain(std::iter::once(
                    str_width(&t.columns[c]) + str_width(arrow(c)),
                ))
                .max()
                .unwrap_or(1)
        })
        .collect();
    let left = 1 + name_w + GAP; // 游標一格 + 名字 + 間隔
    let room = (inner.width as usize).saturating_sub(left);
    // 從哪一列開始畫，保證列游標看得見。
    let mut first = 0;
    loop {
        let used: usize = widths[first..=app.column.min(widths.len() - 1)]
            .iter()
            .map(|w| w + GAP)
            .sum();
        if used <= room || first >= app.column {
            break;
        }
        first += 1;
    }
    let mut cols: Vec<(usize, u16)> = Vec::new();
    let mut x = inner.x as usize + left;
    for (c, w) in widths.iter().enumerate().skip(first) {
        if x + w > inner.right() as usize {
            break;
        }
        cols.push((c, x as u16));
        x += w + GAP;
    }
    // 表頭。
    put(
        buf,
        inner.x + 1,
        y,
        &pad("方案名", name_w, Align::Left),
        theme::header(),
        name_w as u16,
    );
    for &(c, cx) in &cols {
        let text = format!("{}{}", t.columns[c], arrow(c));
        let style = if c == app.column && focused {
            theme::header().add_modifier(Modifier::UNDERLINED)
        } else {
            theme::header()
        };
        put(
            buf,
            cx,
            y,
            &pad(&text, widths[c], Align::Right),
            style,
            widths[c] as u16,
        );
    }
    if first > 0 {
        put(buf, inner.x + left as u16 - 2, y, "<", theme::dim(), 1);
    }
    if cols.last().is_some_and(|(c, _)| *c + 1 < widths.len()) {
        put(buf, inner.right() - 1, y, ">", theme::dim(), 1);
    }
    let mut seat = LeagueSeats {
        header_y: y,
        rows: Vec::new(),
        columns: cols
            .iter()
            .map(|&(c, cx)| (cx, cx + widths[c] as u16, c))
            .collect(),
    };
    y += 1;
    let h = (body_h - 1) as usize;
    app.panel_heights[2] = h;
    let top = window(at, t.rows.len(), h);
    for (i, r) in t.rows.iter().enumerate().skip(top).take(h) {
        let ry = y + (i - top) as u16;
        seat.rows.push((ry, r.scheme));
        let selected = found == Some(i);
        let base = if selected {
            theme::cursor(focused)
        } else {
            Style::default()
        };
        if selected {
            paint(buf, Rect::new(inner.x, ry, inner.width, 1), base);
            put(buf, inner.x, ry, ">", base, 1);
        }
        let name_style = if r.special {
            base.patch(theme::dim())
        } else {
            base
        };
        let name_style = if selected { base } else { name_style };
        put(
            buf,
            inner.x + 1,
            ry,
            &pad(&elide(&r.name, name_w), name_w, Align::Left),
            name_style,
            name_w as u16,
        );
        for &(c, cx) in &cols {
            let cell = &r.cells[c];
            let mut style = base;
            if cell.value.is_none() && !selected {
                style = theme::dim();
            }
            if selected && c == app.column && focused {
                style = theme::cursor_cell();
            }
            put(
                buf,
                cx,
                ry,
                &pad(&cell.text, widths[c], Align::Right),
                style,
                widths[c] as u16,
            );
        }
    }
    Some(seat)
}

fn detail(buf: &mut Buffer, app: &mut App, rect: Rect) {
    let inner = panel(buf, app, rect, Panel::Detail, "詳情", None);
    let Some(s) = app.selected() else { return };
    let a = &s.archive;
    let w = inner.width as usize;
    let mut lines: Vec<Line> = Vec::new();
    // 聯賽表：先寫游標那一格背後的數。
    if let View::League(kind) = app.view() {
        let cell = league::cell_detail(s, kind, app.frequency_name(), app.code, app.column);
        for c in &cell {
            lines.extend(wrap(c, theme::header(), w));
        }
        if !cell.is_empty() {
            lines.push(Vec::new());
        }
    }
    let mut head = vec![Span::new(s.name.clone(), theme::heading())];
    for v in [
        s.group.as_str(),
        a.meta("版本").unwrap_or(""),
        a.meta("作者").unwrap_or(""),
    ] {
        if !v.is_empty() {
            head.push(Span::new(format!(" · {v}"), Style::default()));
        }
    }
    if let Some(p) = s.origin.path() {
        head.push(Span::new(format!(" · {p}"), theme::dim()));
    }
    lines.push(head);
    let tags = yat_core::league::as_str_list(a.raw.get("元數據").and_then(|m| m.get("標籤")));
    let mut desc = a.meta("描述").unwrap_or("").to_string();
    if !tags.is_empty() {
        if !desc.is_empty() {
            desc.push_str(" · ");
        }
        desc.push_str(&format!("標籤：{}", tags.join("、")));
    }
    if !desc.is_empty() {
        lines.extend(wrap(&desc, Style::default(), w));
    }
    let mut params = Vec::new();
    if let Some(n) = a.param("最大碼長").and_then(|v| v.as_f64()) {
        params.push(format!("最大碼長 {}", yat_core::league::js_number(n)));
    }
    if let Some(m) = a.param("選重鍵表").and_then(|v| v.as_object()) {
        let keys: Vec<String> = m
            .iter()
            .map(|(k, v)| format!("{k}→{}", v.as_str().unwrap_or("?")))
            .collect();
        if !keys.is_empty() {
            params.push(format!("選重鍵 {}", keys.join(" ")));
        }
    }
    let stops = yat_core::league::as_str_list(a.param("編碼終止指示符列表"));
    if !stops.is_empty() {
        params.push(format!("終止符 {}", stops.join(" ")));
    }
    if a.short_without_full() {
        params.push("† 出簡不出全".into());
    }
    if a.selection_encoded() {
        params.push("‡ 選重編碼化".into());
    }
    if !params.is_empty() {
        lines.extend(wrap(&params.join(" · "), Style::default(), w));
    }
    let mut table = Vec::new();
    if let Some(n) = a.table_meta("總字符數").and_then(|v| v.as_f64()) {
        table.push(format!("碼表 {} 字", yat_core::format::grouped(n as i64)));
    }
    if let Some(k) = a.meta("標識符").filter(|k| !k.is_empty()) {
        table.push(format!("標識符 {k}"));
    }
    if let Some(u) = a.meta("創建時間") {
        table.push(format!("創建 {}", u.chars().take(10).collect::<String>()));
    }
    if let Some(u) = a.meta("更新時間") {
        table.push(format!("更新 {}", u.chars().take(10).collect::<String>()));
    }
    // 全長的哈希在「碼表解析」那一頁；這裏地方小，十二位就分得出。
    if let Some(h) = a.hash() {
        table.push(format!("哈希 {}", h.chars().take(12).collect::<String>()));
    }
    if !table.is_empty() {
        lines.extend(wrap(&table.join(" · "), theme::dim(), w));
    }
    // 現算的方案：碼表解析出了什麼，看分隔符與第一列類型設對了沒有。
    if let Some(det) = &s.details {
        let dist = |v: &[(usize, usize)]| {
            v.iter()
                .map(|(len, n)| format!("{len}碼 {}", yat_core::format::grouped(*n as i64)))
                .collect::<Vec<_>>()
                .join("、")
        };
        lines.extend(wrap(
            &format!(
                "解析出 {} 字{} · 全碼 {} · 簡碼 {}",
                yat_core::format::grouped(det.parsed_chars as i64),
                match det.skipped_lines {
                    0 => String::new(),
                    n => format!(
                        "（另有 {} 行詞語等不計）",
                        yat_core::format::grouped(n as i64)
                    ),
                },
                dist(&det.code_lengths[0]),
                dist(&det.code_lengths[1])
            ),
            Style::default(),
            w,
        ));
        if !det.selection_key_conflicts.is_empty() {
            lines.extend(wrap(
                &format!(
                    "選重鍵 {} 同時也是編碼用鍵，實際輸入時會衝突。",
                    det.selection_key_conflicts.join(" ")
                ),
                theme::warn(),
                w,
            ));
        }
    } else if yat_core::jobs::can_recompute(s) {
        lines.extend(wrap(
            "按 c 抓取碼表並重算：碼表解析、重碼詳情、當量分佈等要碼表的詳情就都有了。",
            theme::dim(),
            w,
        ));
    }
    for k in ["官網", "碼表下載鏈接"] {
        if let Some(u) = a.meta(k).filter(|u| !u.is_empty()) {
            lines.extend(wrap(&format!("{k}：{u}"), theme::dim(), w));
        }
    }
    let links =
        yat_core::league::as_str_list(a.raw.get("元數據").and_then(|m| m.get("相關資源鏈接")));
    for u in links.iter().filter(|u| !u.is_empty()) {
        lines.extend(wrap(&format!("相關資源：{u}"), theme::dim(), w));
    }
    let h = inner.height as usize;
    app.panel_heights[3] = h;
    // 夾好寫回去：不然 `G` 之後要按很多下 `k` 纔看得到動。
    app.detail_scroll = app.detail_scroll.min(lines.len().saturating_sub(h));
    let top = app.detail_scroll;
    if lines.len() > h {
        let foot = format!("{}-{}/{}", top + 1, (top + h).min(lines.len()), lines.len());
        panel(buf, app, rect, Panel::Detail, "詳情", Some(foot));
    }
    for (i, l) in lines.iter().skip(top).take(h).enumerate() {
        put_line(buf, inner.x, inner.y + i as u16, l, inner.width);
    }
}

fn status(buf: &mut Buffer, app: &App, rect: Rect) {
    if rect.height == 0 {
        return;
    }
    // 輸入框、在跑的活、剛發生的事，依次蓋過按鍵提示。
    if let Some(p) = &app.prompt {
        let label = match p.kind {
            PromptKind::Search => "搜索：".to_string(),
            PromptKind::Open => "打開（方案 .json 或碼表 .txt .tsv .csv .yaml）：".to_string(),
            PromptKind::Reference => "參考方案（名字或標識符，空的是不顯示）：".to_string(),
            PromptKind::Edit(i, _) => match yat_core::views::FIELDS.get(i) {
                Some((_, _, label, _)) => format!("{label}："),
                None => "：".to_string(),
            },
        };
        let line: Line = vec![
            Span::new(label, theme::key()),
            Span::raw(p.text.clone()),
            Span::new("▏", theme::key()),
            Span::new("  Enter 確定  Esc 取消", theme::dim()),
        ];
        put_line(buf, rect.x, rect.y, &line, rect.width);
        return;
    }
    if let Some(b) = &app.busy {
        let line: Line = vec![
            Span::new("… ", theme::key()),
            Span::new(b.clone(), theme::heading()),
        ];
        put_line(buf, rect.x, rect.y, &line, rect.width);
        return;
    }
    if let Some(m) = &app.message {
        let style = if m.error {
            theme::warn()
        } else {
            theme::heading()
        };
        put_line(
            buf,
            rect.x,
            rect.y,
            &vec![Span::new(m.text.clone(), style)],
            rect.width,
        );
        return;
    }
    let mut hints: Vec<Action> = vec![Action::Focus(Panel::Schemes)];
    if app.focus == Panel::Schemes {
        hints.extend([Action::ToggleShown, Action::ToggleAll]);
        if app
            .selected()
            .is_some_and(|s| s.origin != yat_core::archive::Origin::Builtin)
        {
            hints.push(Action::Remove);
        }
    }
    let table = app.selected().is_some_and(|s| s.details.is_some());
    let recompute = app
        .selected()
        .is_some_and(|s| yat_core::jobs::can_recompute(s) && s.details.is_none());
    match app.view() {
        View::League(kind) => {
            hints.extend([Action::Down, Action::Right, Action::Sort]);
            if kind.uses_frequency() {
                hints.push(Action::NextFrequency);
            }
            if kind.uses_full_short() {
                hints.push(Action::ToggleCode);
            }
        }
        View::Single(_) if app.drill.is_some() => {
            hints.extend([Action::Down, Action::Search]);
            if app.drill_doc().is_some_and(|d| d.copy.is_some()) {
                hints.push(Action::Copy);
            }
            hints.push(Action::Back);
        }
        View::Single(a) => {
            hints.push(Action::Down);
            let pick = app.doc(a, 40).pick;
            if pick.as_ref().is_some_and(|p| p.columns.len() > 1) {
                hints.push(Action::Right);
            }
            if pick.is_some() {
                hints.push(Action::Enter);
            }
            match a {
                yat_core::app::Analysis::Table if table => {
                    hints.extend([Action::Search, Action::ToggleCode])
                }
                yat_core::app::Analysis::Heatmap => {
                    hints.extend([Action::ToggleCode, Action::TogglePunctuation])
                }
                yat_core::app::Analysis::Continuous => {
                    hints.extend([
                        Action::Right,
                        Action::NextFrequency,
                        Action::NextTier,
                        Action::NextReference,
                    ]);
                    if app.selected().is_some_and(yat_core::jobs::can_recompute) {
                        hints.extend([Action::NextWindow, Action::NextSamples, Action::Recompute]);
                    }
                }
                _ => {}
            }
            let edited = app.selected().is_some_and(|s| s.source.edited);
            if (recompute || edited) && a != yat_core::app::Analysis::Continuous {
                hints.push(Action::Recompute);
            }
        }
    }
    hints.extend([Action::Help, Action::Quit]);
    let on_chart = app.view() == View::Single(yat_core::app::Analysis::Continuous);
    let on_settings = app.view() == View::Single(yat_core::app::Analysis::Settings);
    let on_table = app.view() == View::Single(yat_core::app::Analysis::Table);
    let mut line: Line = Vec::new();
    for a in hints {
        let keys = match a {
            Action::Focus(_) => "1-4".to_string(),
            _ => crate::keys::key_labels(a)
                .into_iter()
                .next()
                .unwrap_or_default(),
        };
        let what = match a {
            Action::Focus(_) => "換欄",
            Action::Down => "上下",
            Action::Right if on_chart => "直方圖",
            Action::Right => "換列",
            Action::Sort => "排序",
            Action::NextFrequency => "字頻",
            Action::ToggleCode if on_table => "原檔",
            Action::ToggleCode => "全碼/簡碼",
            Action::TogglePunctuation => "標點",
            Action::ToggleShown => "進出對比",
            Action::ToggleAll => "全選",
            Action::Remove => "拿掉",
            Action::NextTier => "檔位",
            Action::NextReference => "參考",
            Action::NextWindow => "窗口",
            Action::NextSamples => "樣本",
            Action::Recompute => "重算",
            Action::Enter if on_settings => "改",
            Action::Enter => "詳情",
            Action::Search => "搜索",
            Action::Copy => "複製",
            Action::Back => "返回",
            Action::Help => "幫助",
            Action::Quit => "退出",
            _ => "",
        };
        let keys = match a {
            Action::Down => "j/k".to_string(),
            Action::Right => "h/l".to_string(),
            Action::NextTier => "[/]".to_string(),
            Action::NextFrequency => "f/F".to_string(),
            Action::NextReference => "r/R".to_string(),
            Action::NextWindow => "w/W".to_string(),
            Action::NextSamples => "n/N".to_string(),
            _ => keys,
        };
        line.push(Span::new(keys, theme::key()));
        line.push(Span::new(format!(" {what}  "), theme::dim()));
    }
    put_line(buf, rect.x, rect.y, &line, rect.width);
}

fn help(buf: &mut Buffer, app: &mut App, area: Rect) {
    let mut rows: Vec<(String, &'static str)> = Vec::new();
    let mut seen: Vec<Action> = Vec::new();
    for (_, a) in crate::keys::bindings() {
        if !seen.contains(&a) {
            seen.push(a);
            rows.push((keys_of(a), a.describe()));
        }
    }
    let kw = rows.iter().map(|(k, _)| str_width(k)).max().unwrap_or(4);
    let dw = rows.iter().map(|(_, d)| str_width(d)).max().unwrap_or(10);
    let s = crate::chrome::stroke();
    let w = ((kw + dw + 3) as u16 + 2 * s).min(area.width);
    let h = (rows.len() as u16 + 2).min(area.height);
    let rect = Rect::new(
        area.x + (area.width - w) / 2,
        area.y + (area.height - h) / 2,
        w,
        h,
    );
    clear(buf, rect);
    let title: Line = vec![Span::new("幫助 — 按 ? 或 Esc 關閉", theme::title(true))];
    let room = h.saturating_sub(2) as usize;
    app.help_scroll = app.help_scroll.min(rows.len().saturating_sub(room));
    let top = app.help_scroll;
    let foot = (rows.len() > room).then(|| {
        vec![Span::new(
            format!(
                "j/k {}-{}/{}",
                top + 1,
                (top + room).min(rows.len()),
                rows.len()
            ),
            theme::dim(),
        )]
    });
    let inner = frame(
        buf,
        rect,
        &THICK,
        theme::border(true),
        &title,
        foot.as_ref(),
    );
    for (i, (k, d)) in rows
        .iter()
        .skip(top)
        .enumerate()
        .take(inner.height as usize)
    {
        let y = inner.y + i as u16;
        put(
            buf,
            inner.x + 1,
            y,
            &pad(k, kw, Align::Left),
            theme::key(),
            kw as u16,
        );
        put(
            buf,
            inner.x + 2 + kw as u16,
            y,
            d,
            Style::default(),
            inner.width.saturating_sub(kw as u16 + 2),
        );
    }
}
