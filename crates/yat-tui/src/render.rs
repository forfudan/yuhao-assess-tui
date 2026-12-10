//! 把核心的 [`Doc`] 排成一行行的 [`Line`]：表格、鍵盤、直方圖、選項行。

use ratatui::style::{Color, Modifier, Style};
use unicode_segmentation::UnicodeSegmentation;
use yat_core::doc::{Align, Block, Doc, Grade, Histogram, Keyboard, Palette, Table, Tone};
use yat_core::format::to_fixed;

use crate::put::{line_width, Line, Span};
use crate::theme;
use crate::width::{grapheme_width, str_width};

pub fn tone(t: Tone) -> Style {
    match t {
        Tone::Normal => Style::default(),
        Tone::Dim => theme::dim(),
        Tone::Heading => theme::heading(),
        Tone::Warn => theme::warn(),
        Tone::Grade(g) => Style::default().fg(match g {
            Grade::VeryLow => Color::Magenta,
            Grade::Low => Color::Blue,
            Grade::Medium => Color::Green,
            Grade::High => Color::Yellow,
            Grade::VeryHigh => Color::Red,
        }),
    }
}

/// 一段字折成不超過 `width` 格的幾行。
///
/// 有空格就在最後一個空格處折（數字與英文不被切開）；中文沒有空格，到邊就折。
pub fn wrap(text: &str, style: Style, width: usize) -> Vec<Line> {
    let width = width.max(2);
    let mut out = Vec::new();
    let mut cur: Vec<&str> = Vec::new();
    let mut used = 0;
    for g in text.graphemes(true) {
        let w = grapheme_width(g);
        // 溢出的正好是空格：就在這裏折，空格丟掉。
        if g == " " && used + w > width && !cur.is_empty() {
            out.push(vec![Span::new(cur.concat(), style)]);
            cur.clear();
            used = 0;
            continue;
        }
        if used + w > width && !cur.is_empty() {
            // 這一行裏最後一個空格之後的那一截搬到下一行，前提是它不到半行。
            let cut = cur.iter().rposition(|x| *x == " ");
            let tail_w: usize = cut
                .map(|i| cur[i + 1..].iter().map(|x| grapheme_width(x)).sum())
                .unwrap_or(0);
            match cut {
                Some(i) if i > 0 && tail_w < width / 2 => {
                    let tail: Vec<&str> = cur.split_off(i + 1);
                    cur.pop();
                    out.push(vec![Span::new(cur.concat(), style)]);
                    used = tail_w;
                    cur = tail;
                }
                _ => {
                    out.push(vec![Span::new(cur.concat(), style)]);
                    cur.clear();
                    used = 0;
                }
            }
        }
        cur.push(g);
        used += w;
    }
    out.push(vec![Span::new(cur.concat(), style)]);
    out
}

/// 把 `text` 補到 `width` 格。
pub fn pad(text: &str, width: usize, align: Align) -> String {
    let w = str_width(text);
    if w >= width {
        return text.to_string();
    }
    let gap = width - w;
    match align {
        Align::Left => format!("{text}{}", " ".repeat(gap)),
        Align::Right => format!("{}{text}", " ".repeat(gap)),
        Align::Center => format!("{}{text}{}", " ".repeat(gap / 2), " ".repeat(gap - gap / 2)),
    }
}

pub fn render(doc: &Doc, width: usize) -> Vec<Line> {
    render_with(doc, width, None).0
}

/// 游標那一格畫在第幾行、橫向從哪格到哪格。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CursorSpot {
    pub line: usize,
    pub x0: usize,
    pub x1: usize,
}

/// 可點那張表的一格畫在哪：（行號, 起格, 止格, 表的行, 表的列）。
pub type CellSpot = (usize, usize, usize, usize, usize);

/// 同 [`render`]，可點那張表的 `cursor`（行, 列）那一格反白，並交回它畫在哪。
pub fn render_with(
    doc: &Doc,
    width: usize,
    cursor: Option<(usize, usize)>,
) -> (Vec<Line>, Option<CursorSpot>, Vec<CellSpot>) {
    let mut out = Vec::new();
    let mut spot = None;
    let mut cells = Vec::new();
    let pick = doc.pick.as_ref().map(|p| p.block);
    for (i, b) in doc.blocks.iter().enumerate() {
        if Some(i) == pick {
            if let Block::Table(t) = b {
                let (lines, at, all) = table_spots(t, cursor);
                spot = at.map(|(line, x0, x1)| CursorSpot {
                    line: out.len() + line,
                    x0,
                    x1,
                });
                let base = out.len();
                let columns = doc.pick.as_ref().map(|p| &p.columns);
                cells = all
                    .into_iter()
                    .filter(|c| columns.is_some_and(|cs| cs.contains(&c.4)))
                    .map(|(l, x0, x1, r, c)| (base + l, x0, x1, r, c))
                    .collect();
                out.extend(lines);
                continue;
            }
        }
        match b {
            Block::Blank => out.push(Vec::new()),
            Block::Text(t, tn) => out.extend(wrap(t, tone(*tn), width)),
            Block::Choice {
                label,
                options,
                chosen,
                keys,
            } => out.push(choice(label, options, *chosen, keys)),
            Block::Table(t) => out.extend(table(t)),
            Block::Keyboard(k) => out.extend(keyboard(k, width)),
            Block::Histogram(h) => out.extend(histogram(h, width)),
        }
    }
    (out, spot, cells)
}

/// `標籤：[甲] 乙 丙  (t)`
pub fn choice(label: &str, options: &[String], chosen: Option<usize>, keys: &str) -> Line {
    let mut line = vec![Span::new(format!("{label}："), theme::header())];
    for (i, o) in options.iter().enumerate() {
        if i > 0 {
            line.push(Span::raw(" "));
        }
        match Some(i) == chosen {
            true => line.push(Span::new(format!("[{o}]"), theme::chosen())),
            false => line.push(Span::new(format!(" {o} "), Style::default())),
        }
    }
    if !keys.is_empty() {
        line.push(Span::new(format!("  {keys}"), theme::key()));
    }
    line
}

/// 各列寬：表頭與每一格裏最寬的那一個。
pub fn column_widths(t: &Table) -> Vec<usize> {
    t.columns
        .iter()
        .enumerate()
        .map(|(i, (h, _))| {
            t.rows
                .iter()
                .filter_map(|r| r.get(i))
                .map(|c| str_width(&c.text))
                .chain(std::iter::once(str_width(h)))
                .max()
                .unwrap_or(0)
        })
        .collect()
}

pub const GAP: usize = 2;

pub fn table(t: &Table) -> Vec<Line> {
    table_spots(t, None).0
}

/// 同 [`table`]，`cursor`（行, 列）那一格反白；交回（那一格在第幾行, 起格, 止格），
/// 與每一格畫在哪（點擊用）。
#[allow(clippy::type_complexity)]
pub fn table_spots(
    t: &Table,
    cursor: Option<(usize, usize)>,
) -> (Vec<Line>, Option<(usize, usize, usize)>, Vec<CellSpot>) {
    let widths = column_widths(t);
    let mut spot = None;
    let mut cells = Vec::new();
    let mut out = Vec::new();
    let mut head = Vec::new();
    for (i, (h, a)) in t.columns.iter().enumerate() {
        if i > 0 {
            head.push(Span::raw(" ".repeat(GAP)));
        }
        head.push(Span::new(pad(h, widths[i], *a), theme::header()));
    }
    out.push(head);
    for (ri, r) in t.rows.iter().enumerate() {
        let mut line = Vec::new();
        let mut x = 0;
        for (i, c) in r.iter().enumerate() {
            if i > 0 {
                line.push(Span::raw(" ".repeat(GAP)));
                x += GAP;
            }
            let a = t.columns.get(i).map(|c| c.1).unwrap_or(Align::Left);
            let w = widths.get(i).copied().unwrap_or(0);
            let text = pad(&c.text, w, a);
            let tw = str_width(&text);
            cells.push((out.len(), x, x + tw, ri, i));
            if cursor == Some((ri, i)) {
                spot = Some((out.len(), x, x + tw));
                line.push(Span::new(text, theme::cursor_cell()));
            } else {
                line.push(Span::new(text, tone(c.tone)));
            }
            x += tw;
        }
        out.push(line);
    }
    (out, spot, cells)
}

// ── 鍵盤 ────────────────────────────────────────────────────────────────

fn blend(alpha: f64, to: (u8, u8, u8)) -> Color {
    // 底色取深灰而不是網站的白：終端多半是深底，冷鍵暗、熱鍵亮，意思不變。
    let from = (38.0, 40.0, 52.0);
    let a = alpha.clamp(0.0, 1.0);
    let mix = |f: f64, t: u8| (f + (t as f64 - f) * a).round() as u8;
    Color::Rgb(mix(from.0, to.0), mix(from.1, to.1), mix(from.2, to.2))
}

pub fn key_width(width: usize) -> usize {
    // 十列鍵帽，列間一格。
    ((width.saturating_sub(9)) / 10).clamp(5, 9)
}

pub fn keyboard(k: &Keyboard, width: usize) -> Vec<Line> {
    let kw = key_width(width);
    let base = match k.palette {
        Palette::Blue => (99, 102, 241),
        Palette::Orange => (249, 115, 22),
    };
    let mut out = Vec::new();
    for row in &k.rows {
        let mut label = Vec::new();
        let mut value = Vec::new();
        for (i, key) in row.iter().enumerate() {
            if i > 0 {
                label.push(Span::raw(" "));
                value.push(Span::raw(" "));
            }
            let slots = key.span.max(1) as usize;
            let w = kw * slots + (slots - 1);
            if key.span == 0 {
                label.push(Span::raw(" ".repeat(w)));
                value.push(Span::raw(" ".repeat(w)));
                continue;
            }
            let bg = blend(key.intensity * 0.9 + 0.1, base);
            let ink = match key.frequency > 0.03 {
                true => Color::White,
                false => Color::Rgb(170, 170, 180),
            };
            label.push(Span::new(
                pad(&key.label, w, Align::Center),
                Style::default()
                    .bg(bg)
                    .fg(Color::White)
                    .add_modifier(Modifier::BOLD),
            ));
            value.push(Span::new(
                pad(key.value.as_deref().unwrap_or(""), w, Align::Center),
                Style::default().bg(bg).fg(ink),
            ));
        }
        out.push(label);
        out.push(value);
    }
    out
}

// ── 直方圖 ──────────────────────────────────────────────────────────────

const EIGHTHS: [&str; 9] = [" ", "▁", "▂", "▃", "▄", "▅", "▆", "▇", "█"];
pub const BAR_ROWS: usize = 10;
const Y_LABEL: usize = 7;

/// 一箱佔幾格：方塊與參考點裏最寬的那個（歧義寬的終端上是兩格）。
pub fn bin_cells() -> usize {
    EIGHTHS
        .iter()
        .chain(["•", "─", "┴"].iter())
        .map(|g| str_width(g))
        .max()
        .unwrap_or(1)
        .max(1)
}

/// 給定寬度放得下幾箱，最多 56（網站的箱數）。
pub fn bins_for(width: usize) -> usize {
    (width.saturating_sub(Y_LABEL) / bin_cells()).clamp(8, yat_core::views::DEFAULT_BINS)
}

fn nice_step(x: f64) -> f64 {
    if x <= 0.0 {
        return 1e-9;
    }
    let k = x.log10().floor();
    let base = 10f64.powf(k);
    for m in [1.0, 2.0, 5.0, 10.0] {
        if m * base >= x {
            return m * base;
        }
    }
    10.0 * base
}

pub fn histogram(h: &Histogram, width: usize) -> Vec<Line> {
    let cw = bin_cells();
    let n = h.bins.len();
    let max_share = h
        .bins
        .iter()
        .flat_map(|b| [b.share, b.reference.unwrap_or(0.0)])
        .fold(1e-9, f64::max);
    let step = nice_step(max_share / 4.0);
    let top = (max_share / step).ceil() * step;
    let digits = (-(step * 100.0).log10().floor()).max(0.0) as usize;
    let cell = |g: &str| pad(g, cw, Align::Left);
    let mut out = Vec::new();
    for row in (0..BAR_ROWS).rev() {
        let tick = top * (row + 1) as f64 / BAR_ROWS as f64;
        let label = match row {
            r if r == BAR_ROWS - 1 || r == BAR_ROWS / 2 - 1 => {
                format!("{}%", to_fixed(tick * 100.0, digits))
            }
            _ => String::new(),
        };
        let mut line = vec![Span::new(
            pad(&label, Y_LABEL - 1, Align::Right) + " ",
            theme::dim(),
        )];
        for (bi, b) in h.bins.iter().enumerate() {
            let eighths = (b.share / top * (BAR_ROWS * 8) as f64).round() as i64 - (row * 8) as i64;
            let fill = eighths.clamp(0, 8) as usize;
            let colour = match (h.cursor == Some(bi), b.tail) {
                (true, _) => Color::Yellow,
                (false, true) => Color::Red,
                (false, false) => Color::Blue,
            };
            if fill > 0 {
                line.push(Span::new(cell(EIGHTHS[fill]), Style::default().fg(colour)));
                continue;
            }
            // 曲線落在這一行纔畫點；尾巴上不到四分之一行高的不畫，免得沿底行拖一長串。
            let on_curve = b.reference.is_some_and(|r| {
                let level = r / top * BAR_ROWS as f64;
                level >= 0.25 && level.floor() as usize == row
            });
            match on_curve {
                true => line.push(Span::new(cell("•"), Style::default().fg(Color::Gray))),
                false => line.push(Span::raw(cell(" "))),
            }
        }
        out.push(line);
    }
    // 橫軸，四條標記線落在軸上。
    let span = (h.max - h.min).max(1e-12);
    let at = |v: f64| {
        (((v - h.min) / span) * n as f64)
            .floor()
            .clamp(0.0, n as f64 - 1.0) as usize
    };
    let marks = ["a", "m", "V", "C"];
    let mut axis: Vec<String> = vec![cell("─"); n];
    for (i, (_, v)) in h.markers.iter().enumerate() {
        if v.is_finite() {
            axis[at(*v)] = cell(marks[i.min(3)]);
        }
    }
    if let Some(c) = h.cursor.filter(|&c| c < n) {
        axis[c] = cell("▲");
    }
    let mut line = vec![Span::new(" ".repeat(Y_LABEL), theme::dim())];
    for g in axis {
        let style = match g.trim() {
            "V" | "C" => theme::warn().add_modifier(Modifier::BOLD),
            "a" | "m" => Style::default().add_modifier(Modifier::BOLD),
            "▲" => Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
            _ => theme::dim(),
        };
        line.push(Span::new(g, style));
    }
    out.push(line);
    // 刻度：五個值，照網站 `min + (max-min)*i/4`。
    let total = n * cw;
    let mut ticks = " ".repeat(total);
    let mut placed: Vec<(usize, String)> = Vec::new();
    for i in 0..5 {
        let v = h.min + (h.max - h.min) * i as f64 / 4.0;
        let text = to_fixed(v, 3);
        let tw = text.len();
        let x = ((total as f64) * i as f64 / 4.0) as usize;
        let x = x.saturating_sub(tw / 2).min(total.saturating_sub(tw));
        placed.push((x, text));
    }
    for (x, t) in placed {
        if x + t.len() <= ticks.len() {
            ticks.replace_range(x..x + t.len(), &t);
        }
    }
    out.push(vec![Span::new(
        format!("{}{ticks}", " ".repeat(Y_LABEL)),
        theme::dim(),
    )]);
    let mut legend = vec![Span::new(" ".repeat(Y_LABEL), Style::default())];
    for (i, (label, v)) in h.markers.iter().enumerate() {
        if i > 0 {
            legend.push(Span::new(" · ", theme::dim()));
        }
        let style = if i >= 2 {
            theme::warn()
        } else {
            Style::default()
        };
        legend.push(Span::new(
            format!("{} {label} {}", marks[i.min(3)], to_fixed(*v, 3)),
            style,
        ));
    }
    // 圖例太長就拆成兩行（窄屏）。
    if line_width(&legend) > width && legend.len() > 4 {
        let second: Line = std::iter::once(Span::new(" ".repeat(Y_LABEL), Style::default()))
            .chain(legend.drain(4..).skip(1))
            .collect();
        out.push(legend);
        out.push(second);
    } else {
        out.push(legend);
    }
    out
}

#[cfg(test)]
mod wrap_tests {
    use super::*;

    fn texts(lines: Vec<Line>) -> Vec<String> {
        lines
            .iter()
            .map(|l| l.iter().map(|s| s.text.clone()).collect())
            .collect()
    }

    #[test]
    fn numbers_are_not_cut() {
        let got = texts(wrap("當量 1.2766 · 全部 1.2923", Style::default(), 16));
        assert_eq!(got, vec!["當量 1.2766 ·", "全部 1.2923"]);
        for l in &got {
            assert!(crate::width::str_width(l) <= 16);
        }
    }

    #[test]
    fn a_space_at_the_edge_is_where_the_line_breaks() {
        let got = texts(wrap("aaaa bbbb", Style::default(), 4));
        assert_eq!(got, vec!["aaaa", "bbbb"]);
    }

    #[test]
    fn chinese_breaks_anywhere() {
        let got = texts(wrap("的是我不有这了就你为", Style::default(), 8));
        assert_eq!(got, vec!["的是我不", "有这了就", "你为"]);
    }
}
