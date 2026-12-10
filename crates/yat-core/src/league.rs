//! 聯賽表：網站 `/comparison` 那一頁，全部方案並排比一項指標。
//!
//! 網站那一頁不算任何東西，只讀存檔，這裏也一樣。七種分析、字頻來源、全碼／簡碼
//! 三層選擇，列名、門檻、格式都照 `ComparisonPage.tsx`。

use crate::archive::{get, num, Scheme};
use crate::format::{grouped, per_myriad, to_fixed};
use serde_json::Value;

/// 靜態重碼與候選數：字集覆蓋率低於這個就顯示「缺字」。
pub const STATIC_COVERAGE: f64 = 0.99;
/// 動態選重：對應字集覆蓋率低於這個就顯示「缺字」。
pub const DYNAMIC_COVERAGE: f64 = 0.975;

/// 七種分析，照網站按鈕的順序。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    StaticCount,
    StaticSelections,
    DynamicSorted,
    DynamicListed,
    Candidates,
    Speed,
    ShortCode,
}

impl Kind {
    pub const ALL: [Kind; 7] = [
        Kind::StaticCount,
        Kind::StaticSelections,
        Kind::DynamicSorted,
        Kind::DynamicListed,
        Kind::Candidates,
        Kind::Speed,
        Kind::ShortCode,
    ];

    /// 網站按鈕上的字。
    pub fn label(self) -> &'static str {
        match self {
            Kind::StaticCount => "靜態重碼字數",
            Kind::StaticSelections => "靜態選重個數",
            Kind::DynamicSorted => "頻率降序動重",
            Kind::DynamicListed => "原始碼表動重",
            Kind::Candidates => "候選數",
            Kind::Speed => "速度當量",
            Kind::ShortCode => "簡碼效率",
        }
    }

    /// 這一種要不要選字頻來源。
    pub fn uses_frequency(self) -> bool {
        matches!(self, Kind::Speed | Kind::ShortCode)
    }

    /// 這一種要不要分全碼／簡碼。
    pub fn uses_full_short(self) -> bool {
        matches!(
            self,
            Kind::StaticCount | Kind::StaticSelections | Kind::DynamicSorted | Kind::DynamicListed
        )
    }
}

/// 五份字頻，照網站的順序。
pub const FREQUENCIES: [&str; 5] = ["知乎簡體", "北語簡體", "臺標繁體", "古籍繁體", "繁簡聯合"];

/// 動態選重的字頻來源對應哪個字集（判缺字用）。
pub fn dynamic_charset(freq: &str) -> &'static str {
    match freq {
        "臺標繁體" | "古籍繁體" => "常用國字",
        "繁簡聯合" => "CJK基本",
        _ => "通用規範",
    }
}

/// 聯賽表的七個字集列：（列名，存檔裏的鍵）。
pub const CHARSET_COLUMNS: [(&str, &str); 7] = [
    ("GB2312", "GB2312"),
    ("通用規範", "通用規範"),
    ("常用國字", "常用國字"),
    ("CJK基本", "CJK基本"),
    ("CJK擴B", "到CJK擴B"),
    ("CJK擴H", "到CJK擴H"),
    ("CJK擴J", "到CJK擴J"),
];

/// 簡碼效率那一表的 N 值列。
pub const SHORT_CODE_NS: [u32; 6] = [0, 25, 50, 100, 200, 500];

/// 一格。
#[derive(Debug, Clone, PartialEq)]
pub struct Cell {
    pub text: String,
    /// 這一格的數；`None` 是「-」或「缺字」（畫成暗色）。
    pub value: Option<f64>,
    /// 網站排序時拿來比的數。通常就是 `value`；網站把「有那個字集、缺那一欄」當 0 來比。
    pub key: Option<f64>,
}

impl Cell {
    fn missing() -> Cell {
        Cell {
            text: "-".into(),
            value: None,
            key: None,
        }
    }
    /// 畫成「-」，排序時當 0（網站的 `?? 0`）。
    fn missing_as_zero() -> Cell {
        Cell {
            key: Some(0.0),
            ..Cell::missing()
        }
    }
    fn lacking() -> Cell {
        Cell {
            text: "缺字".into(),
            value: None,
            key: None,
        }
    }
    fn of(text: String, value: f64) -> Cell {
        Cell {
            text,
            value: Some(value),
            key: Some(value),
        }
    }
}

/// 一行：一個方案。
#[derive(Debug, Clone)]
pub struct Row {
    /// 在 `App::schemes` 裏的下標。
    pub scheme: usize,
    /// 方案名，帶 † ‡ 標記。
    pub name: String,
    /// 出簡不出全或選重編碼化：重碼算法不可直接比較，排序時一律放最後。
    pub special: bool,
    pub cells: Vec<Cell>,
}

#[derive(Debug, Clone)]
pub struct Table {
    pub columns: Vec<String>,
    pub rows: Vec<Row>,
}

/// 全碼還是簡碼。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Code {
    Full,
    Short,
}

impl Code {
    pub fn label(self) -> &'static str {
        match self {
            Code::Full => "全碼",
            Code::Short => "簡碼",
        }
    }
}

/// 方案名後面的 † ‡。
pub fn marked_name(s: &Scheme) -> String {
    let mut marks = String::new();
    if s.archive.short_without_full() {
        marks.push('†');
    }
    if s.archive.selection_encoded() {
        marks.push('‡');
    }
    let name = match &s.origin {
        crate::archive::Origin::Local(_) => format!("{}（本地）", s.name),
        crate::archive::Origin::Computed(_) => format!("{}（重算）", s.name),
        crate::archive::Origin::Builtin => s.name.clone(),
    };
    match marks.is_empty() {
        true => name,
        false => format!("{name} {marks}"),
    }
}

/// 字集覆蓋率；沒有這一格就是 `None`（網站那邊當作夠）。
fn coverage(s: &Scheme, charset: &str) -> Option<f64> {
    num(get(
        s.archive.result("靜態重碼分析")?,
        &[charset, "字集覆蓋率"],
    ))
}

fn below(s: &Scheme, charset: &str, threshold: f64) -> bool {
    coverage(s, charset).is_some_and(|c| c < threshold)
}

fn static_cell(s: &Scheme, key: &str, code: Code, selections: bool) -> Cell {
    let Some(data) = s.archive.result("靜態重碼分析").and_then(|v| v.get(key)) else {
        return Cell::missing();
    };
    if below(s, key, STATIC_COVERAGE) {
        return Cell::lacking();
    }
    let (chars, groups) = match code {
        Code::Full => ("全碼重碼字數", "全碼重碼組數"),
        Code::Short => ("簡碼重碼字數", "簡碼重碼組數"),
    };
    let n = num(data.get(chars));
    if selections {
        let v = n.unwrap_or(0.0) - num(data.get(groups)).unwrap_or(0.0);
        Cell::of(grouped(v as i64), v)
    } else {
        match n {
            Some(v) => Cell::of(js_number(v), v),
            None => Cell::missing_as_zero(),
        }
    }
}

fn dynamic_cell(s: &Scheme, freq: &str, code: Code, listed: bool) -> Cell {
    if below(s, dynamic_charset(freq), DYNAMIC_COVERAGE) {
        return Cell::lacking();
    }
    let key = match listed {
        false => format!("{freq}動態選重率"),
        true => format!("{freq}動態選重率原序"),
    };
    match s
        .archive
        .result("動態選重分析")
        .and_then(|v| num(get(v, &[&key, code.label()])))
    {
        Some(v) => Cell::of(per_myriad(v), v),
        None => Cell::missing(),
    }
}

fn candidates_cell(s: &Scheme, key: &str) -> Cell {
    let Some(data) = s.archive.result("候選個數分析").and_then(|v| v.get(key)) else {
        return Cell::missing();
    };
    if below(s, key, STATIC_COVERAGE) {
        return Cell::lacking();
    }
    match num(data.get("最大候選個數")) {
        Some(v) => Cell::of(js_number(v), v),
        None => Cell::missing_as_zero(),
    }
}

/// 速度當量的四列：（列名，鍵的後綴）。
pub const SPEED_COLUMNS: [(&str, &str); 4] = [
    ("全碼當量", "全碼速度當量"),
    ("一級簡碼當量", "一級簡碼速度當量"),
    ("二級簡碼當量", "二級簡碼速度當量"),
    ("全部簡碼當量", "全部簡碼速度當量"),
];

fn speed_cell(s: &Scheme, freq: &str, suffix: &str) -> Cell {
    let key = format!("{freq}字頻{suffix}");
    match s
        .archive
        .result("速度當量分析")
        .and_then(|v| num(v.get(&key)))
    {
        Some(v) => Cell::of(to_fixed(v, 3), v),
        None => Cell::missing(),
    }
}

/// `簡碼效率分析.<freq>字頻下之簡碼效率.N值結果` 裏 N 那一條的字頻加權碼長。
pub fn short_code_length(s: &Scheme, freq: &str, n: u32) -> Option<f64> {
    let key = format!("{freq}字頻下之簡碼效率");
    let list = s
        .archive
        .result("簡碼效率分析")?
        .get(&key)?
        .get("N值結果")?
        .as_array()?;
    list.iter()
        .find(|r| num(r.get("最有效率的簡碼個數")) == Some(n as f64))
        .and_then(|r| num(r.get("字頻加權碼長")))
}

fn short_code_cell(s: &Scheme, freq: &str, n: u32) -> Cell {
    match short_code_length(s, freq, n) {
        Some(v) => Cell::of(to_fixed(v, 3), v),
        None => Cell::missing(),
    }
}

/// 一個整數照 JavaScript 默認的樣子寫（`String(184)`）；非整數照原樣。
pub fn js_number(v: f64) -> String {
    if v.fract() == 0.0 && v.abs() < 1e15 {
        format!("{}", v as i64)
    } else {
        format!("{v}")
    }
}

/// 排出一張聯賽表，行照 `schemes` 原序。
pub fn table(schemes: &[Scheme], kind: Kind, freq: &str, code: Code) -> Table {
    let columns: Vec<String> = match kind {
        Kind::StaticCount | Kind::StaticSelections | Kind::Candidates => {
            CHARSET_COLUMNS.iter().map(|(t, _)| t.to_string()).collect()
        }
        Kind::DynamicSorted | Kind::DynamicListed => {
            FREQUENCIES.iter().map(|f| f.to_string()).collect()
        }
        Kind::Speed => SPEED_COLUMNS.iter().map(|(t, _)| t.to_string()).collect(),
        Kind::ShortCode => SHORT_CODE_NS.iter().map(|n| format!("{n}簡碼")).collect(),
    };
    let rows = schemes
        .iter()
        .enumerate()
        .map(|(i, s)| {
            let cells = match kind {
                Kind::StaticCount | Kind::StaticSelections => CHARSET_COLUMNS
                    .iter()
                    .map(|(_, k)| static_cell(s, k, code, kind == Kind::StaticSelections))
                    .collect(),
                Kind::Candidates => CHARSET_COLUMNS
                    .iter()
                    .map(|(_, k)| candidates_cell(s, k))
                    .collect(),
                Kind::DynamicSorted | Kind::DynamicListed => FREQUENCIES
                    .iter()
                    .map(|f| dynamic_cell(s, f, code, kind == Kind::DynamicListed))
                    .collect(),
                Kind::Speed => SPEED_COLUMNS
                    .iter()
                    .map(|(_, suffix)| speed_cell(s, freq, suffix))
                    .collect(),
                Kind::ShortCode => SHORT_CODE_NS
                    .iter()
                    .map(|&n| short_code_cell(s, freq, n))
                    .collect(),
            };
            Row {
                scheme: i,
                name: marked_name(s),
                special: s.archive.selection_encoded() || s.archive.short_without_full(),
                cells,
            }
        })
        .collect();
    Table { columns, rows }
}

/// 按第 `column` 列排序（數據列從 0 數，不含方案名），與網站逐行相同。
///
/// 升序：出簡不出全／選重編碼化的方案在最後，每一段裏「-」與「缺字」在有數的後面，
/// 同值與缺數的都保持原序。降序是網站（antd）把整個比較反過來：特殊方案與缺數的跑到
/// 最上面，同值仍保持原序，而缺數的幾行彼此倒過來——網站的比較函數對兩個都缺數的行
/// 恆說「前一個大」，V8 的插入排序於是把它們倒序排。
pub fn sort(table: &mut Table, column: usize, descending: bool) {
    use std::cmp::Ordering;
    let key = |r: &Row| r.cells.get(column).and_then(|c| c.key);
    let mut rows: Vec<(usize, Row)> = std::mem::take(&mut table.rows)
        .into_iter()
        .enumerate()
        .collect();
    rows.sort_by(|(i, a), (j, b)| {
        let ascending = a
            .special
            .cmp(&b.special)
            .then_with(|| match (key(a), key(b)) {
                (Some(x), Some(y)) => x.partial_cmp(&y).unwrap_or(Ordering::Equal),
                (Some(_), None) => Ordering::Less,
                (None, Some(_)) => Ordering::Greater,
                (None, None) => Ordering::Equal,
            });
        match (descending, ascending) {
            (false, o) => o.then(i.cmp(j)),
            (true, Ordering::Equal) if key(a).is_none() && key(b).is_none() => j.cmp(i),
            (true, Ordering::Equal) => i.cmp(j),
            (true, o) => o.reverse(),
        }
    });
    table.rows = rows.into_iter().map(|(_, r)| r).collect();
}

/// 給 `Value` 用的小工具，免得每個呼叫點都寫一遍。
pub fn as_str_list(v: Option<&Value>) -> Vec<String> {
    v.and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .filter_map(|x| x.as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default()
}

/// 聯賽表游標所在那一格背後的數：詳情欄的頭幾行。
pub fn cell_detail(s: &Scheme, kind: Kind, freq: &str, code: Code, column: usize) -> Vec<String> {
    let mut out = Vec::new();
    match kind {
        Kind::StaticCount | Kind::StaticSelections | Kind::Candidates => {
            let Some(&(title, key)) = CHARSET_COLUMNS.get(column) else {
                return out;
            };
            if let Some(d) = s.archive.result("靜態重碼分析").and_then(|v| v.get(key)) {
                let n = |f: &str| {
                    num(d.get(f))
                        .map(|x| grouped(x as i64))
                        .unwrap_or("-".into())
                };
                let sel = |a: &str, b: &str| match (num(d.get(a)), num(d.get(b))) {
                    (Some(x), Some(y)) => grouped((x - y) as i64),
                    _ => "-".into(),
                };
                out.push(format!(
                    "{title}：全碼重碼 {} 字 {} 組（選重 {}）· 簡碼重碼 {} 字 {} 組（選重 {}）",
                    n("全碼重碼字數"),
                    n("全碼重碼組數"),
                    sel("全碼重碼字數", "全碼重碼組數"),
                    n("簡碼重碼字數"),
                    n("簡碼重碼組數"),
                    sel("簡碼重碼字數", "簡碼重碼組數"),
                ));
                let cover = num(d.get("字集覆蓋率"))
                    .map(|c| crate::format::percent(c, 2))
                    .unwrap_or("-".into());
                let warn = match num(d.get("字集覆蓋率")) {
                    Some(c) if c < STATIC_COVERAGE => "（低於 99%，表裏記「缺字」）",
                    _ => "",
                };
                out.push(format!(
                    "收字 {} / 理論 {} · 覆蓋率 {cover}{warn}",
                    n("實際字符數"),
                    n("理論字符數")
                ));
            }
            if kind == Kind::Candidates {
                if let Some(d) = s.archive.result("候選個數分析").and_then(|v| v.get(key)) {
                    let codes = as_str_list(d.get("編碼列表"));
                    out.push(format!(
                        "最大候選 {} 個，共 {} 個編碼：{}",
                        num(d.get("最大候選個數"))
                            .map(js_number)
                            .unwrap_or("-".into()),
                        codes.len(),
                        crate::views::capped(&codes, crate::views::CODES_SHOWN)
                    ));
                }
            }
        }
        Kind::DynamicSorted | Kind::DynamicListed => {
            let Some(f) = FREQUENCIES.get(column) else {
                return out;
            };
            let sec = s.archive.result("動態選重分析");
            let rate = |k: &str, c: &str| {
                sec.and_then(|v| num(get(v, &[k, c])))
                    .map(per_myriad)
                    .unwrap_or("-".into())
            };
            let (sorted, listed) = (format!("{f}動態選重率"), format!("{f}動態選重率原序"));
            out.push(format!(
                "{f}：頻率降序 全碼 {} · 出簡 {}；原始碼表 全碼 {} · 出簡 {}",
                rate(&sorted, "全碼"),
                rate(&sorted, "簡碼"),
                rate(&listed, "全碼"),
                rate(&listed, "簡碼"),
            ));
            let cs = dynamic_charset(f);
            let cover = s
                .archive
                .result("靜態重碼分析")
                .and_then(|v| num(get(v, &[cs, "字集覆蓋率"])));
            if let Some(c) = cover {
                out.push(format!(
                    "判缺字看 {cs} 的覆蓋率 {}（門檻 97.5%）· 現在看的是{}",
                    crate::format::percent(c, 2),
                    code.label()
                ));
            }
        }
        Kind::Speed => {
            if let Some(sec) = s.archive.result("速度當量分析") {
                let row = SPEED_COLUMNS
                    .iter()
                    .map(|(t, suffix)| {
                        let v = num(sec.get(format!("{freq}字頻{suffix}").as_str()));
                        format!("{t} {}", v.map(|x| to_fixed(x, 4)).unwrap_or("-".into()))
                    })
                    .collect::<Vec<_>>()
                    .join(" · ");
                out.push(format!("{freq}字頻：{row}"));
            }
        }
        Kind::ShortCode => {
            let key = format!("{freq}字頻下之簡碼效率");
            if let Some(d) = s.archive.result("簡碼效率分析").and_then(|v| v.get(&key)) {
                let chars: Vec<char> = d
                    .get("完整字符字符串")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .chars()
                    .collect();
                let n = SHORT_CODE_NS.get(column).copied().unwrap_or(0) as usize;
                let head: String = chars.iter().take(n).collect();
                out.push(format!(
                    "{freq}字頻，效率最高的前 {} 個簡碼字（共 {} 個有效簡碼）：{}",
                    n.min(chars.len()),
                    chars.len(),
                    if head.is_empty() {
                        "無".to_string()
                    } else {
                        head
                    }
                ));
            }
        }
    }
    out
}
