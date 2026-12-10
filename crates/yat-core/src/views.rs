//! 單個方案的七項分析，照網站各頁（`src/pages/*Page.tsx`）只讀存檔的那一半。
//!
//! 網站對內置方案從來不載碼表（`atomResetService.ts` 的 `應用方案數據`），所以那些
//! 要碼表纔算得出的彈窗在網站上也是死的；這裏不做。

use serde_json::Value;

use crate::archive::{get, num, Scheme};
use crate::doc::{
    Align, Bin, Block, Cell, Doc, Grade, Histogram, Key, Keyboard, Palette, Table, Tone,
};
use crate::format::{grouped, per_myriad, percent, to_fixed};
use crate::league::FREQUENCIES;

/// 存檔裏的十四個字集鍵，照網站的順序。
pub const CHARSETS: [&str; 14] = [
    "GB2312",
    "通用規範",
    "常用國字",
    "CJK基本",
    "到CJK擴A",
    "到CJK擴B",
    "到CJK擴C",
    "到CJK擴D",
    "到CJK擴E",
    "到CJK擴F",
    "到CJK擴G",
    "到CJK擴H",
    "到CJK擴I",
    "到CJK擴J",
];

fn int(v: Option<&Value>) -> String {
    match num(v) {
        Some(x) => grouped(x as i64),
        None => "-".into(),
    }
}

fn right(t: &str) -> (String, Align) {
    (t.to_string(), Align::Right)
}

fn left(t: &str) -> (String, Align) {
    (t.to_string(), Align::Left)
}

// ── 靜態重碼 ────────────────────────────────────────────────────────────

pub fn static_duplicates(s: &Scheme) -> Doc {
    let mut d = Doc::default();
    d.dim("分析各字符集的靜態重碼數據，包括重碼字數、實際字符數、理論字符數和字集覆蓋率。");
    d.blank();
    let Some(sec) = s.archive.result("靜態重碼分析") else {
        d.warn("存檔裏沒有靜態重碼分析。");
        return d;
    };
    if CHARSETS.iter().any(|k| sec.get(*k).is_none()) {
        d.warn("存檔裏的靜態重碼分析不全（十四個字集缺了幾個）。");
        return d;
    }
    let columns = vec![
        left("字集名稱"),
        right("全碼重碼組數"),
        right("簡碼重碼組數"),
        right("全碼重碼字數"),
        right("簡碼重碼字數"),
        right("全碼選重個數"),
        right("簡碼選重個數"),
        right("實際字符數"),
        right("理論字符數"),
        right("字集覆蓋率"),
    ];
    let rows = CHARSETS
        .iter()
        .map(|&k| {
            let r = &sec[k];
            let f = |field: &str| num(r.get(field)).unwrap_or(0.0);
            let cover = num(r.get("字集覆蓋率"));
            vec![
                Cell::new(k),
                Cell::new(int(r.get("全碼重碼組數"))),
                Cell::new(int(r.get("簡碼重碼組數"))),
                Cell::new(int(r.get("全碼重碼字數"))),
                Cell::new(int(r.get("簡碼重碼字數"))),
                Cell::new(grouped((f("全碼重碼字數") - f("全碼重碼組數")) as i64)),
                Cell::new(grouped((f("簡碼重碼字數") - f("簡碼重碼組數")) as i64)),
                Cell::new(int(r.get("實際字符數"))),
                Cell::new(int(r.get("理論字符數"))),
                match cover {
                    Some(c) if c < 1.0 => Cell::toned(percent(c, 2), Tone::Warn),
                    Some(c) => Cell::new(percent(c, 2)),
                    None => Cell::new("-"),
                },
            ]
        })
        .collect();
    d.push(Block::Table(Table { columns, rows }));
    d
}

// ── 動態選重 ────────────────────────────────────────────────────────────

/// 十行：（行名, 鍵, 說明）。
const DYNAMIC_ROWS: [(&str, &str, &str); 10] = [
    (
        "知乎簡體·頻率降序",
        "知乎簡體動態選重率",
        "基於知乎字頻表的加權選重率。",
    ),
    (
        "北語簡體·頻率降序",
        "北語簡體動態選重率",
        "基於北京語言大學邢紅兵簡體字頻表的加權選重率",
    ),
    (
        "臺標繁體·頻率降序",
        "臺標繁體動態選重率",
        "基於臺灣繁體字頻表的加權選重率",
    ),
    (
        "古籍繁體·頻率降序",
        "古籍繁體動態選重率",
        "基於史書（史記、漢書、後漢書、三國志等）字頻的加權選重率",
    ),
    (
        "繁簡聯合·頻率降序",
        "繁簡聯合動態選重率",
        "基於繁簡聯合字頻表（北語字頻+臺標字頻）的加權選重率",
    ),
    (
        "知乎簡體·原始碼表",
        "知乎簡體動態選重率原序",
        "基於知乎字頻，保持碼表原始排序的加權選重率",
    ),
    (
        "北語簡體·原始碼表",
        "北語簡體動態選重率原序",
        "基於北語字頻，保持碼表原始排序的加權選重率",
    ),
    (
        "臺標繁體·原始碼表",
        "臺標繁體動態選重率原序",
        "基於臺標字頻，保持碼表原始排序的加權選重率",
    ),
    (
        "古籍繁體·原始碼表",
        "古籍繁體動態選重率原序",
        "基於古籍字頻，保持碼表原始排序的加權選重率",
    ),
    (
        "繁簡聯合·原始碼表",
        "繁簡聯合動態選重率原序",
        "基於繁簡聯合字頻表（北語字頻+臺標字頻），保持碼表原始排序的加權選重率",
    ),
];

pub fn dynamic_selection(s: &Scheme, frequency: usize, short: bool) -> Doc {
    let mut d = Doc::default();
    d.dim("分析不同字頻數據下的選重率。閲讀瓊林擷英瞭解詳細定義。");
    d.blank();
    let Some(sec) = s.archive.result("動態選重分析") else {
        d.warn("存檔裏沒有動態選重分析。");
        return d;
    };
    let rate = |key: &str, code: &str| match num(get(sec, &[key, code])) {
        Some(v) => per_myriad(v),
        None => "-".into(),
    };
    let rows = DYNAMIC_ROWS
        .iter()
        .map(|(label, key, note)| {
            vec![
                Cell::new(*label),
                Cell::new(rate(key, "全碼")),
                Cell::new(rate(key, "簡碼")),
                Cell::toned(*note, Tone::Dim),
            ]
        })
        .collect();
    d.push(Block::Table(Table {
        columns: vec![left("單字指標"), right("全碼"), right("出簡"), left("説明")],
        rows,
    }));
    d.blank();
    d.dim("‱ 爲萬分符。");
    d.dim("「原始碼表」，指字符編碼排序不經過任何處理，顯示實際的選重體驗。如果方案存在「出簡讓全」情况，則原始碼表下的全碼選重率會很高。");
    d.dim("「頻率降序」，指的是字符按照某字頻來源從高到底進行重新排序後的選重率。它可以反映這個方案在某字頻環境下的理想選重率。");
    d.dim("出簡：計算簡碼時，會提取碼表相同漢字中編碼長度最小之編碼，並視之爲簡碼。故而出現多重簡碼、兼容編碼、無理碼等特殊情况時，該列數據會出現失真現象。");
    // 現算的方案有碼表：網站點數值看得到的「重碼詳情」。
    if let Some(det) = &s.details {
        d.blank();
        d.heading("重碼詳情（頻率降序）");
        d.push(Block::Choice {
            label: "字頻".into(),
            options: FREQUENCIES.iter().map(|f| f.to_string()).collect(),
            chosen: Some(frequency),
            keys: "f/F".into(),
        });
        d.push(Block::Choice {
            label: "碼".into(),
            options: vec!["全碼".into(), "出簡".into()],
            chosen: Some(short as usize),
            keys: "t".into(),
        });
        let list = det
            .selections
            .get(frequency)
            .map(|pair| &pair[short as usize][..])
            .unwrap_or(&[]);
        if list.is_empty() {
            d.text("沒有要選重的字。");
        } else {
            let rows = list
                .iter()
                .enumerate()
                .map(|(i, x)| {
                    vec![
                        Cell::new((i + 1).to_string()),
                        Cell::new(x.character.clone()),
                        Cell::new(x.code.clone()),
                        Cell::new(to_fixed(x.frequency * 10000.0, 2)),
                        Cell::toned(x.candidates.join(" "), Tone::Dim),
                    ]
                })
                .collect();
            d.push(Block::Table(Table {
                columns: vec![
                    right("#"),
                    left("重碼字"),
                    left("編碼"),
                    right("字頻（‱）"),
                    left("該編碼上的字符（字頻降序）"),
                ],
                rows,
            }));
            if list.len() == crate::compute::SELECTIONS_KEPT {
                d.dim(format!(
                    "只列字頻最高的 {} 個。",
                    crate::compute::SELECTIONS_KEPT
                ));
            }
        }
    }
    d
}

// ── 候選個數 ────────────────────────────────────────────────────────────

/// （存檔鍵, 顯示名），照網站候選個數頁的順序（`MaximumCandidatesPage.tsx`）。
const CANDIDATE_ROWS: [(&str, &str); 14] = [
    ("GB2312", "GB2312"),
    ("常用國字", "國字常用"),
    ("通用規範", "通用規範漢字表"),
    ("CJK基本", "CJK基本區"),
    ("到CJK擴A", "到CJK-A"),
    ("到CJK擴B", "到CJK-B"),
    ("到CJK擴C", "到CJK-C"),
    ("到CJK擴D", "到CJK-D"),
    ("到CJK擴E", "到CJK-E"),
    ("到CJK擴F", "到CJK-F"),
    ("到CJK擴G", "到CJK-G"),
    ("到CJK擴H", "到CJK-H"),
    ("到CJK擴I", "到CJK-I"),
    ("到CJK擴J", "到CJK-J"),
];

pub fn maximum_candidates(s: &Scheme) -> Doc {
    let mut d = Doc::default();
    d.dim(
        "分析不同字符集下方案的最大候選項個數，借以反映方案的檢字效率。閲讀瓊林擷英瞭解詳細定義。",
    );
    d.blank();
    let Some(sec) = s.archive.result("候選個數分析") else {
        d.warn("存檔裏沒有候選個數分析。");
        return d;
    };
    let rows: Vec<Vec<Cell>> = CANDIDATE_ROWS
        .iter()
        .filter_map(|(key, name)| {
            let r = sec.get(*key)?;
            let n = num(r.get("最大候選個數"))?;
            let codes: Vec<&str> = r
                .get("編碼列表")?
                .as_array()?
                .iter()
                .filter_map(Value::as_str)
                .collect();
            let shown = match codes.len() {
                0..=3 => codes.join(","),
                n => format!("{}…（共 {n} 個）", codes[..3].join(",")),
            };
            Some(vec![
                Cell::new(*name),
                Cell::new(crate::league::js_number(n)),
                Cell::new(shown),
            ])
        })
        .collect();
    d.push(Block::Table(Table {
        columns: vec![
            left("字符集"),
            (String::from("候選個數"), Align::Center),
            left("對應編碼"),
        ],
        rows,
    }));
    d.blank();
    if let Some(n) = num(sec.get("字符數")) {
        d.dim(format!(
            "本方案累計收録 {} 個漢字（CJK 基本區到擴展 J 區共 101,984 個漢字）",
            grouped(n as i64)
        ));
    }
    d.dim("最大候選項個數評估輸入法的選字體驗，數值越小表示翻頁次數越少，檢字效率越高。計算考慮了：一、單字全碼和指定字符集，統計每個編碼對應的漢字數量；二、取所有編碼中候選項個數的最大值作爲該字符集的評估指標。");
    // 現算的方案有碼表：網站點編碼看得到的那些字。
    if let Some(det) = &s.details {
        if !det.crowded.is_empty() {
            d.blank();
            d.heading("最大候選的編碼上的字（到CJK-J）");
            for (code, chars) in &det.crowded {
                d.text(format!("{code}（{} 個）：{}", chars.len(), chars.join(" ")));
            }
        }
    }
    // 網站點「展開全部」看得到的那一份。
    let long: Vec<(&str, Vec<String>)> = CANDIDATE_ROWS
        .iter()
        .map(|(key, name)| {
            (
                *name,
                crate::league::as_str_list(sec.get(*key).and_then(|r| r.get("編碼列表"))),
            )
        })
        .filter(|(_, codes)| codes.len() > 3)
        .collect();
    if !long.is_empty() {
        d.blank();
        d.heading("對應編碼（全部）");
        for (name, codes) in long {
            d.text(format!(
                "{name}（{} 個）：{}",
                codes.len(),
                capped(&codes, CODES_SHOWN)
            ));
        }
    }
    d
}

/// 一串編碼最多列這麼多個（最大候選是 1 的方案，每個編碼都並列，可以上萬個）。
pub const CODES_SHOWN: usize = 300;

/// 前 `n` 個，後面寫「…共 N 個」。
pub fn capped(items: &[String], n: usize) -> String {
    match items.len() > n {
        true => format!("{} …共 {} 個", items[..n].join(" "), items.len()),
        false => items.join(" "),
    }
}

#[cfg(test)]
mod capped_tests {
    #[test]
    fn long_lists_are_cut_with_a_count() {
        let codes: Vec<String> = (0..5).map(|i| format!("c{i}")).collect();
        assert_eq!(super::capped(&codes, 10), "c0 c1 c2 c3 c4");
        assert_eq!(super::capped(&codes, 2), "c0 c1 …共 5 個");
    }
}

// ── 速度當量 ────────────────────────────────────────────────────────────

const SPEED_NOTES: [&str; 5] = [
    "基於知乎字頻表",
    "基於簡體字頻表",
    "基於臺標繁體字頻表",
    "基於古籍字頻",
    "基於繁簡聯合字頻表",
];

pub fn speed_equivalent(s: &Scheme, frequency: usize, short: bool) -> Doc {
    let mut d = Doc::default();
    d.dim("分析輸入法的速度當量，計算基於字頻加權的全碼按鍵組合。閲讀瓊林擷英瞭解詳細定義。");
    d.blank();
    let Some(sec) = s.archive.result("速度當量分析") else {
        d.warn("存檔裏沒有速度當量分析。");
        return d;
    };
    let rows = FREQUENCIES
        .iter()
        .zip(SPEED_NOTES)
        .map(|(f, note)| {
            let v = |suffix: &str| match num(sec.get(format!("{f}字頻{suffix}").as_str())) {
                Some(x) => to_fixed(x, 4),
                None => "-".into(),
            };
            vec![
                Cell::new(format!("{f}字頻")),
                Cell::new(v("全碼速度當量")),
                Cell::new(v("一級簡碼速度當量")),
                Cell::new(v("二級簡碼速度當量")),
                Cell::new(v("全部簡碼速度當量")),
                Cell::toned(note, Tone::Dim),
            ]
        })
        .collect();
    d.push(Block::Table(Table {
        columns: vec![
            left("字頻來源"),
            right("全碼當量"),
            right("一級簡碼"),
            right("二級簡碼"),
            right("全部簡碼"),
            left("説明"),
        ],
        rows,
    }));
    d.blank();
    d.dim("選重鍵按實際輸入習慣折算：二重記爲 ; 、三重記爲 ' ，四重及以後仍記爲數字鍵。");
    // 現算的方案有碼表：網站點數值、點字頻來源看得到的那兩張。
    if let Some(det) = &s.details {
        let f = FREQUENCIES.get(frequency).copied().unwrap_or("知乎簡體");
        d.blank();
        d.push(Block::Choice {
            label: "字頻".into(),
            options: FREQUENCIES.iter().map(|f| f.to_string()).collect(),
            chosen: Some(frequency),
            keys: "f/F".into(),
        });
        d.push(Block::Choice {
            label: "碼".into(),
            options: vec!["全碼".into(), "全部簡碼".into()],
            chosen: Some(short as usize),
            keys: "t".into(),
        });
        d.heading(format!(
            "{f}字頻 · {}當量分佈",
            if short { "全部簡碼" } else { "全碼" }
        ));
        if let Some(buckets) = det.equivalence.get(frequency).map(|p| &p[short as usize]) {
            let rows = buckets
                .iter()
                .filter(|b| !b.key_pairs.is_empty())
                .map(|b| {
                    vec![
                        Cell::new(to_fixed(b.equiv_value, 1)),
                        Cell::new(percent(b.frequency_ratio, 2)),
                        Cell::toned(b.key_pairs.join(" "), Tone::Dim),
                    ]
                })
                .collect();
            d.push(Block::Table(Table {
                columns: vec![right("當量值"), right("佔比"), left("按鍵組合")],
                rows,
            }));
        }
        d.blank();
        d.heading(format!("{f}字頻 · 當量例字（加權當量差的絕對值降序）"));
        if let Some(list) = det.examples.get(frequency) {
            let rows = list
                .iter()
                .enumerate()
                .map(|(i, x)| {
                    vec![
                        Cell::new((i + 1).to_string()),
                        Cell::new(x.character.clone()),
                        Cell::new(x.full.clone()),
                        Cell::new(x.short.clone()),
                        Cell::new(to_fixed(x.full_equivalent, 4)),
                        Cell::new(to_fixed(x.short_equivalent, 4)),
                        Cell::new(to_fixed(x.frequency * 10000.0, 2)),
                        Cell::new(to_fixed(x.weighted_difference, 6)),
                    ]
                })
                .collect();
            d.push(Block::Table(Table {
                columns: vec![
                    right("#"),
                    left("字符"),
                    left("全碼"),
                    left("簡碼"),
                    right("全碼當量"),
                    right("簡碼當量"),
                    right("字頻（‱）"),
                    right("加權當量差"),
                ],
                rows,
            }));
        }
    }
    d
}

// ── 簡碼效率 ────────────────────────────────────────────────────────────

/// 簡碼效率的色檔：`ShortCodeEfficiencyPage.tsx` 的 `獲取顔色類别`。
pub fn grade(v: f64) -> Option<Grade> {
    match v {
        v if v <= 0.0 => None,
        v if v >= 3.7 => Some(Grade::VeryHigh),
        v if v >= 3.3 => Some(Grade::High),
        v if v >= 2.9 => Some(Grade::Medium),
        v if v >= 2.5 => Some(Grade::Low),
        _ => Some(Grade::VeryLow),
    }
}

struct EffRow {
    n: u32,
    lengths: [f64; 5],
    counts: [usize; 5],
}

/// 網站實際顯示的那幾行，與「有沒有省略行」。
fn short_code_rows(s: &Scheme) -> Option<(Vec<EffRow>, bool)> {
    let sec = s.archive.result("簡碼效率分析")?;
    let per: Vec<(&Vec<Value>, usize)> = FREQUENCIES
        .iter()
        .map(|f| {
            let src = sec.get(format!("{f}字頻下之簡碼效率").as_str())?;
            let list = src.get("N值結果")?.as_array()?;
            let chars = src
                .get("完整字符字符串")
                .and_then(Value::as_str)
                .map(|t| t.chars().count())
                .unwrap_or(0);
            (!list.is_empty()).then_some((list, chars))
        })
        .collect::<Option<_>>()?;
    let ns: Vec<u32> = per[0]
        .0
        .iter()
        .filter_map(|r| num(r.get("最有效率的簡碼個數")).map(|x| x as u32))
        .collect();
    let all: Vec<EffRow> = ns
        .iter()
        .map(|&n| {
            let mut lengths = [0.0; 5];
            let mut counts = [0; 5];
            for (i, (list, chars)) in per.iter().enumerate() {
                lengths[i] = list
                    .iter()
                    .find(|r| num(r.get("最有效率的簡碼個數")) == Some(n as f64))
                    .and_then(|r| num(r.get("字頻加權碼長")))
                    .unwrap_or(0.0);
                counts[i] = (n as usize).min(*chars);
            }
            EffRow { n, lengths, counts }
        })
        .collect();
    // 篩行：照網站，比的是**原始**上一行，`prev` 每一行都更新。
    let mut kept = Vec::new();
    let mut prev = [0usize; 5];
    for i in 0..all.len() {
        let r = &all[i];
        let mut show = r.n == 0 || (0..5).any(|s| r.counts[s] > prev[s]);
        if show && i > 0 {
            let same =
                (0..5).all(|s| to_fixed(r.lengths[s], 3) == to_fixed(all[i - 1].lengths[s], 3));
            if same {
                show = false;
            }
        }
        prev = r.counts;
        if show {
            kept.push(i);
        }
    }
    let omitted = all.len() > kept.len();
    let mut all: Vec<Option<EffRow>> = all.into_iter().map(Some).collect();
    Some((
        kept.into_iter().filter_map(|i| all[i].take()).collect(),
        omitted,
    ))
}

pub fn short_code_efficiency(s: &Scheme) -> Doc {
    let mut d = Doc::default();
    d.dim("計算使用效率最高的若干簡碼下的字頻加權平均碼長");
    d.blank();
    let Some((rows, omitted)) = short_code_rows(s) else {
        d.warn("存檔裏沒有簡碼效率分析。");
        return d;
    };
    let mut columns = vec![right("簡碼數量")];
    columns.extend(FREQUENCIES.iter().map(|f| right(&format!("{f}字頻"))));
    let mut out: Vec<Vec<Cell>> = Vec::new();
    for (j, r) in rows.iter().enumerate() {
        let mut row = vec![Cell::new(r.n.to_string())];
        for s in 0..5 {
            let text = to_fixed(r.lengths[s], 3);
            // 與上一個**顯示的**行相同就留空。
            if j > 0 && text == to_fixed(rows[j - 1].lengths[s], 3) {
                row.push(Cell::new(""));
            } else {
                let tone = grade(r.lengths[s]).map(Tone::Grade).unwrap_or(Tone::Normal);
                row.push(Cell::toned(text, tone));
            }
        }
        out.push(row);
    }
    d.push(Block::Table(Table { columns, rows: out }));
    d.blank();
    if omitted {
        d.warn("注意：繼續出簡不再降低碼長（部分行已省略顯示）");
    }
    d.dim("本模塊使用前 N 個（最大爲 2000 個）最有效率的簡碼時的平均碼長");
    d.dim("簡碼字的效率取決於漢字字頻 × 節約碼長");
    d.dim("僅考慮簡碼長度小於全碼長度且小於最大碼長的漢字，實際簡碼數量可能小於 N");
    // 網站點數字看得到的那一份：按效率排好的簡碼字。
    if let Some(sec) = s.archive.result("簡碼效率分析") {
        d.blank();
        d.heading("按效率排名的簡碼字");
        for f in FREQUENCIES {
            let chars = sec
                .get(format!("{f}字頻下之簡碼效率").as_str())
                .and_then(|v| v.get("完整字符字符串"))
                .and_then(Value::as_str)
                .unwrap_or("");
            let n = chars.chars().count();
            d.text(format!(
                "{f}字頻（{n} 個）：{}",
                if n == 0 { "無" } else { chars }
            ));
        }
    }
    d
}

// ── 鍵位熱力 ────────────────────────────────────────────────────────────

/// 標點在現代漢語文本裏約佔一成三。
pub const PUNCTUATION_CHAR_RATIO: f64 = 0.13;
/// 沒有碼表時的平均碼長（網站對內置方案也是這個值）。
pub const FALLBACK_CODE_LENGTH: f64 = 2.0;

pub fn punctuation_share(key: &str) -> Option<f64> {
    match key {
        ";" => Some(0.1),
        "," => Some(0.4),
        "." => Some(0.4),
        "/" => Some(0.05),
        "'" => Some(0.05),
        _ => None,
    }
}

/// 五行十列：數字、上、中、下，最後一行是空格（佔三到八列）與 `'`。
pub const KEY_ROWS: [[&str; 10]; 4] = [
    ["1", "2", "3", "4", "5", "6", "7", "8", "9", "0"],
    ["q", "w", "e", "r", "t", "y", "u", "i", "o", "p"],
    ["a", "s", "d", "f", "g", "h", "j", "k", "l", ";"],
    ["z", "x", "c", "v", "b", "n", "m", ",", ".", "/"],
];

pub fn finger(key: &str) -> Option<&'static str> {
    Some(match key {
        "1" | "q" | "a" | "z" => "左小指",
        "2" | "w" | "s" | "x" => "左無名指",
        "3" | "e" | "d" | "c" => "左中指",
        "4" | "5" | "r" | "t" | "f" | "g" | "v" | "b" => "左食指",
        "6" | "7" | "y" | "u" | "h" | "j" | "n" | "m" => "右食指",
        "8" | "i" | "k" | "," => "右中指",
        "9" | "o" | "l" | "." => "右無名指",
        "0" | "-" | "=" | "p" | "[" | "]" | ";" | "'" | "/" => "右小指",
        "space" => "雙拇指",
        _ => return None,
    })
}

pub fn key_row(key: &str) -> Option<&'static str> {
    Some(match key {
        "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" | "0" => "數字排",
        "q" | "w" | "e" | "r" | "t" | "y" | "u" | "i" | "o" | "p" => "上排",
        "a" | "s" | "d" | "f" | "g" | "h" | "j" | "k" | "l" | ";" | "'" => "中排",
        "z" | "x" | "c" | "v" | "b" | "n" | "m" | "," | "." | "/" => "下排",
        "space" => "空格排",
        _ => return None,
    })
}

pub const FINGERS: [&str; 9] = [
    "左小指",
    "左無名指",
    "左中指",
    "左食指",
    "雙拇指",
    "右食指",
    "右中指",
    "右無名指",
    "右小指",
];
pub const ROWS: [&str; 5] = ["數字排", "上排", "中排", "下排", "空格排"];

/// 一顆鍵的（顯示頻率, 顯示用的次數）：`KeyboardHeatmapPage.tsx` 的 `getKeyData`。
pub fn key_frequency(dist: &[(String, f64)], key: &str, simulate: bool) -> (f64, f64) {
    let mut count = dist
        .iter()
        .find(|(k, _)| k == key)
        .map(|(_, v)| *v)
        .unwrap_or(0.0);
    let total: f64 = dist.iter().map(|(_, v)| v).sum();
    if simulate && total > 0.0 {
        let ratio = PUNCTUATION_CHAR_RATIO
            / (PUNCTUATION_CHAR_RATIO + (1.0 - PUNCTUATION_CHAR_RATIO) * FALLBACK_CODE_LENGTH);
        let remaining = 1.0 - ratio;
        let compressed = count / total * remaining;
        match punctuation_share(key) {
            Some(share) => {
                let f = compressed + ratio * share;
                count = (total * f / remaining).max(0.0001);
                (f, count)
            }
            None => (compressed, count),
        }
    } else {
        (if total > 0.0 { count / total } else { 0.0 }, count)
    }
}

fn distribution(s: &Scheme, short: bool) -> Option<Vec<(String, f64)>> {
    let mode = s
        .archive
        .result("鍵位熱力")?
        .get(if short { "簡碼" } else { "全碼" })?;
    let map = mode.as_object()?;
    Some(
        map.iter()
            .filter_map(|(k, v)| Some((k.clone(), v.as_f64()?)))
            .collect(),
    )
}

fn cap(dist: &[(String, f64)], key: &str, label: &str, span: u8, simulate: bool) -> Key {
    let (f, count) = key_frequency(dist, key, simulate);
    Key {
        label: label.to_string(),
        value: (count > 0.0).then(|| percent(f, 1)),
        frequency: f,
        intensity: (f * 100.0 / 10.0).sqrt().min(1.5),
        span,
    }
}

pub struct HandStats {
    pub left: f64,
    pub right: f64,
    /// （排名, 百分比），只列存檔裏出現過的排，照 [`ROWS`] 的順序。
    pub rows: Vec<(&'static str, f64)>,
    pub fingers: [f64; 9],
}

/// 左右手、按排、手指負擔：用存檔的原始次數，與標點模擬無關。
pub fn hand_stats(dist: &[(String, f64)]) -> HandStats {
    let (mut l, mut r) = (0.0, 0.0);
    let mut fingers = [0.0; 9];
    let mut rows: Vec<(&'static str, f64)> = Vec::new();
    for (k, v) in dist {
        if let Some(f) = finger(k) {
            let i = FINGERS.iter().position(|x| *x == f).unwrap();
            fingers[i] += v;
            if f.starts_with('左') {
                l += v;
            } else if f.starts_with('右') {
                r += v;
            }
        }
        if let Some(row) = key_row(k) {
            match rows.iter_mut().find(|(n, _)| *n == row) {
                Some((_, c)) => *c += v,
                None => rows.push((row, *v)),
            }
        }
    }
    let hands = l + r;
    let fsum: f64 = fingers.iter().sum();
    let rsum: f64 = rows.iter().map(|(_, c)| c).sum();
    let pct = |x: f64, of: f64| if of > 0.0 { x / of * 100.0 } else { 0.0 };
    rows.sort_by_key(|(n, _)| ROWS.iter().position(|x| x == n));
    HandStats {
        left: pct(l, hands),
        right: pct(r, hands),
        rows: rows.into_iter().map(|(n, c)| (n, pct(c, rsum))).collect(),
        fingers: fingers.map(|x| pct(x, fsum)),
    }
}

pub fn heatmap(s: &Scheme, short: bool, simulate: bool) -> Doc {
    let mut d = Doc::default();
    d.push(Block::Choice {
        label: "碼".into(),
        options: vec!["全碼".into(), "出簡".into()],
        chosen: Some(short as usize),
        keys: "t".into(),
    });
    d.push(Block::Choice {
        label: "模擬標點使用頻率".into(),
        options: vec!["開".into(), "關".into()],
        chosen: Some(!simulate as usize),
        keys: "p".into(),
    });
    d.blank();
    let Some(dist) = distribution(s, short) else {
        d.warn("存檔裏沒有鍵位熱力。");
        return d;
    };
    let mut rows: Vec<Vec<Key>> = KEY_ROWS
        .iter()
        .map(|row| {
            row.iter()
                .map(|k| cap(&dist, k, &k.to_uppercase(), 1, simulate))
                .collect()
        })
        .collect();
    let hole = |span| Key {
        label: String::new(),
        value: None,
        frequency: 0.0,
        intensity: 0.0,
        span,
    };
    rows.push(vec![
        hole(0),
        hole(0),
        cap(&dist, "space", "Space", 6, simulate),
        hole(0),
        cap(&dist, "'", "'", 1, simulate),
    ]);
    d.push(Block::Keyboard(Keyboard {
        rows,
        palette: if short {
            Palette::Orange
        } else {
            Palette::Blue
        },
    }));
    d.blank();
    let st = hand_stats(&dist);
    let p = |x: f64| format!("{}%", to_fixed(x, 1));
    d.heading("統計分析");
    d.push(Block::Table(Table {
        columns: vec![left("左右手平衡"), right("")],
        rows: vec![
            vec![Cell::new("左手"), Cell::new(p(st.left))],
            vec![Cell::new("右手"), Cell::new(p(st.right))],
        ],
    }));
    d.blank();
    d.push(Block::Table(Table {
        columns: vec![left("按排分布"), right("")],
        rows: st
            .rows
            .iter()
            .map(|(n, x)| vec![Cell::new(*n), Cell::new(p(*x))])
            .collect(),
    }));
    d.blank();
    d.push(Block::Table(Table {
        columns: FINGERS.iter().map(|f| right(f)).collect(),
        rows: vec![st.fingers.iter().map(|x| Cell::new(p(*x))).collect()],
    }));
    d.blank();
    d.dim("模擬標點：現代漢語文本中標點約占 13%，按 ; 10%、, 40%、. 40%、/ 5%、' 5% 疊加到按鍵統計上（平均碼長按 2 算，與網站對內置方案相同）。統計分析用的是存檔原始次數，不受這一項影響。");
    d
}

// ── 連續文本當量 ────────────────────────────────────────────────────────

pub const TIERS: [&str; 8] = ["25", "50", "100", "200", "300", "400", "500", "全部"];
pub const DEFAULT_REFERENCE: &str = "yuhao-joy";

/// 存檔 `分佈`（`{起始, 步長, 個數[]}`）展開成（當量值, 個數），丟掉零格。
pub fn unpack_distribution(v: &Value) -> Vec<(f64, f64)> {
    let start = num(v.get("起始")).unwrap_or(0.0);
    let step = num(v.get("步長")).unwrap_or(0.001);
    let counts = v
        .get("個數")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    counts
        .iter()
        .enumerate()
        .filter_map(|(i, c)| {
            let c = c.as_f64()?;
            if c <= 0.0 {
                return None;
            }
            let x = ((start + i as f64 * step) / step).round() * step;
            Some(((x * 1e6).round() / 1e6, c))
        })
        .collect()
}

/// 重新分箱並做 1-2-1 三角平滑（`分佈重新分箱`）。回傳（箱, 原始計數, 總數）。
pub fn rebin(dist: &[(f64, f64)], bins: usize, min: f64, max: f64) -> (Vec<f64>, Vec<f64>, f64) {
    let span = max - min;
    let span = if span > 1e-9 { span } else { 0.001 };
    let width = span / bins as f64;
    let mut counts = vec![0.0; bins];
    let mut total = 0.0;
    for &(v, c) in dist {
        let i = ((v - min) / width).floor().max(0.0) as usize;
        counts[i.min(bins - 1)] += c;
        total += c;
    }
    let smooth = (0..bins)
        .map(|i| {
            let mid = counts[i];
            let l = if i == 0 { mid } else { counts[i - 1] };
            let r = counts.get(i + 1).copied().unwrap_or(mid);
            (l + 2.0 * mid + r) / 4.0
        })
        .collect();
    (smooth, counts, total)
}

fn normal_pdf(x: f64, mu: f64, sigma: f64) -> f64 {
    if sigma <= 0.0 {
        return 0.0;
    }
    let z = (x - mu) / sigma;
    (-0.5 * z * z).exp() / (sigma * (2.0 * std::f64::consts::PI).sqrt())
}

/// 連續當量那一頁的選擇。
#[derive(Debug, Clone, Copy)]
pub struct ContinuousChoice<'a> {
    pub frequency: &'a str,
    /// 想要的檔位（`TIERS` 的下標）。
    pub tier: usize,
    /// 參考方案；`None` 是「不顯示」。
    pub reference: Option<&'a Scheme>,
    /// 直方圖幾箱（網站是 56，窄屏少一點）。
    pub bins: usize,
}

struct Stat<'a>(&'a Value);

impl Stat<'_> {
    fn f(&self, k: &str) -> f64 {
        num(self.0.get(k)).unwrap_or(f64::NAN)
    }
}

/// 連續當量這一頁現在給得出的簡碼檔位（`TIERS` 的下標），沒有分檔時只有「全部」。
///
/// 一個數字檔只有在當前方案和參考方案都有時纔出現（網站 `可比較檔位`）。
pub fn comparable_tiers(s: &Scheme, frequency: &str, reference: Option<&Scheme>) -> Vec<usize> {
    let tiers_of = |x: &Scheme| {
        x.archive
            .result("連續文本當量")
            .and_then(|c| c.get("簡碼分檔"))
            .and_then(|v| v.get(frequency))
            .filter(|v| v.as_object().is_some_and(|m| !m.is_empty()))
            .cloned()
    };
    let Some(cur) = tiers_of(s) else {
        return vec![TIERS.len() - 1];
    };
    let theirs = reference.and_then(tiers_of);
    let out: Vec<usize> = TIERS
        .iter()
        .enumerate()
        .filter(|(_, k)| {
            cur.get(**k).is_some()
                && (reference.is_none() || theirs.as_ref().and_then(|r| r.get(**k)).is_some())
        })
        .map(|(i, _)| i)
        .collect();
    if out.is_empty() {
        vec![TIERS.len() - 1]
    } else {
        out
    }
}

pub fn has_continuous(s: &Scheme) -> bool {
    s.archive
        .result("連續文本當量")
        .and_then(|c| c.get("統計"))
        .is_some()
}

pub fn continuous(s: &Scheme, ch: ContinuousChoice) -> Doc {
    let mut d = Doc::default();
    let Some(cur) = s.archive.result("連續文本當量") else {
        d.warn("存檔裏沒有連續文本當量。");
        return d;
    };
    let window = num(cur.get("窗口長度"));
    let ref_name = ch.reference.map(|r| r.name.clone());
    let refc = ch
        .reference
        .and_then(|r| r.archive.result("連續文本當量"))
        .filter(|r| num(r.get("窗口長度")) == window);
    let cur_tiers = cur
        .get("簡碼分檔")
        .and_then(|v| v.get(ch.frequency))
        .filter(|v| v.as_object().is_some_and(|m| !m.is_empty()));
    let ref_tiers = ch
        .reference
        .and_then(|r| r.archive.result("連續文本當量"))
        .and_then(|r| r.get("簡碼分檔"))
        .and_then(|v| v.get(ch.frequency));
    let comparable: Vec<&str> = match cur_tiers {
        None => Vec::new(),
        Some(t) => TIERS
            .iter()
            .copied()
            .filter(|k| {
                t.get(*k).is_some()
                    && (ch.reference.is_none() || ref_tiers.and_then(|r| r.get(*k)).is_some())
            })
            .collect(),
    };
    let tiered = !comparable.is_empty();
    let wanted = TIERS[ch.tier.min(TIERS.len() - 1)];
    let tier = if !tiered {
        "全部"
    } else if comparable.contains(&wanted) {
        wanted
    } else if comparable.contains(&"全部") {
        "全部"
    } else {
        comparable[0]
    };

    // 選項行。
    d.push(Block::Choice {
        label: "字頻".into(),
        options: FREQUENCIES.iter().map(|s| s.to_string()).collect(),
        chosen: FREQUENCIES.iter().position(|f| *f == ch.frequency),
        keys: "f/F".into(),
    });
    let tier_options: Vec<&str> = if tiered {
        comparable.clone()
    } else {
        vec!["全部"]
    };
    d.push(Block::Choice {
        label: "簡碼檔位".into(),
        options: tier_options
            .iter()
            .map(|t| {
                if *t == "全部" {
                    "全部".to_string()
                } else {
                    format!("前 {t}")
                }
            })
            .collect(),
        chosen: tier_options.iter().position(|t| *t == tier),
        keys: "[/]".into(),
    });
    d.push(Block::Choice {
        label: "參考方案".into(),
        options: vec![ref_name.clone().unwrap_or_else(|| "不顯示".into())],
        chosen: Some(0),
        keys: "r/R".into(),
    });
    if ch.reference.is_some() && cur_tiers.is_some() && ref_tiers.is_none() {
        d.warn("參考方案還没有簡碼分檔，暫按全部簡碼比較");
    }
    if let (Some(r), Some(rc)) = (
        ch.reference,
        ch.reference.and_then(|r| r.archive.result("連續文本當量")),
    ) {
        if num(rc.get("窗口長度")) != window {
            d.warn(format!(
                "{}的存檔是按 {} 字窗口算的，和當前的 {} 字不可比，故不畫參考曲線。",
                r.name,
                num(rc.get("窗口長度"))
                    .map(|x| x.to_string())
                    .unwrap_or("?".into()),
                window.map(|x| x.to_string()).unwrap_or("?".into()),
            ));
        }
    }
    d.blank();

    let Some(full) = get(cur, &["統計", "全碼加選重"]) else {
        d.warn("存檔裏沒有全碼加選重的統計。");
        return d;
    };
    let tier_entry = tiered
        .then(|| cur_tiers.and_then(|t| t.get(tier)))
        .flatten();
    let short = match tier_entry {
        Some(e) => e.get("統計"),
        None => get(cur, &["統計", "全部簡碼加選重"]),
    };
    let ref_of = |stat: Option<&Value>| -> Option<(f64, f64)> {
        let st = stat?;
        Some((num(st.get("平均數"))?, num(st.get("標準差"))?))
    };
    // 參考方案同一口徑的整份統計（Δ 表要用），以及它的 μ、σ（畫曲線用）。
    let full_ref_stat = refc.and_then(|r| get(r, &["統計", "全碼加選重"]));
    let short_ref_stat = if tiered && ch.reference.is_some() {
        refc.and_then(|r| r.get("簡碼分檔"))
            .and_then(|t| get(t, &[ch.frequency, tier, "統計"]))
    } else {
        refc.and_then(|r| get(r, &["統計", "全部簡碼加選重"]))
    };
    let full_ref = ref_of(full_ref_stat);
    let short_ref = ref_of(short_ref_stat);

    // 兩張圖共用的橫軸範圍。
    let mut lo = Stat(full).f("最小值");
    let mut hi = Stat(full).f("最大值");
    if let Some(st) = short {
        lo = lo.min(Stat(st).f("最小值"));
        hi = hi.max(Stat(st).f("最大值"));
    }
    for (mu, sigma) in [full_ref, short_ref].into_iter().flatten() {
        lo = lo.min(mu - 3.0 * sigma);
        hi = hi.max(mu + 3.0 * sigma);
    }

    let short_title = if !tiered {
        "全部簡碼加選重".to_string()
    } else if tier == "全部" {
        "簡碼加選重 · 全部".to_string()
    } else {
        format!("簡碼加選重 · 前 {tier}")
    };
    let subtitle = tier_entry.and_then(|e| num(e.get("簡碼個數"))).map(|n| {
        let mine = format!("{} {} 個簡碼", s.name, grouped(n as i64));
        let theirs = ref_tiers
            .and_then(|t| t.get(tier))
            .and_then(|e| num(e.get("簡碼個數")));
        match (ch.reference, theirs) {
            (Some(r), Some(m)) => format!("{mine} · {} {} 個簡碼", r.name, grouped(m as i64)),
            _ => mine,
        }
    });

    chart(
        &mut d,
        "全碼加選重",
        None,
        full,
        full_ref,
        ref_name.as_deref(),
        lo,
        hi,
        ch.bins,
    );
    if let Some(st) = short {
        d.blank();
        chart(
            &mut d,
            &short_title,
            subtitle.as_deref(),
            st,
            short_ref,
            ref_name.as_deref(),
            lo,
            hi,
            ch.bins,
        );
    }

    d.blank();
    let rows = [
        ("全碼加選重", Some(full), full_ref),
        (short_title.as_str(), short, short_ref),
    ];
    let mut table = Vec::new();
    for (name, st, r) in rows {
        let Some(st) = st else { continue };
        let st = Stat(st);
        let mut row = vec![Cell::new(name)];
        for k in [
            "平均數",
            "中位數",
            "九零分位數",
            "九零條件分位數",
            "標準差",
            "最小值",
            "最大值",
        ] {
            row.push(Cell::new(to_fixed(st.f(k), 3)));
        }
        row.push(Cell::new(match r {
            Some((mu, _)) => to_fixed(mu, 3),
            None => "-".into(),
        }));
        row.push(Cell::new(match r {
            Some((_, sg)) => to_fixed(sg, 3),
            None => "-".into(),
        }));
        table.push(row);
    }
    d.push(Block::Table(Table {
        columns: vec![
            left("口徑"),
            right("平均數"),
            right("中位數"),
            right("90% VaR"),
            right("90% CVaR"),
            right("σ"),
            right("最小值"),
            right("最大值"),
            right("參考 μ"),
            right("參考 σ"),
        ],
        rows: table,
    }));
    // 與參考方案逐項相減：兩條分佈疊着看的那個比較，在文字裏就是這幾個差。負的是比參考快。
    if let Some(name) = &ref_name {
        let pairs = [
            ("全碼加選重", Some(full), full_ref_stat),
            (short_title.as_str(), short, short_ref_stat),
        ];
        let rows: Vec<Vec<Cell>> = pairs
            .iter()
            .filter_map(|(label, cur, theirs)| {
                let (cur, theirs) = (Stat((*cur)?), Stat((*theirs)?));
                let mut row = vec![Cell::new(*label)];
                for k in ["平均數", "中位數", "九零分位數", "九零條件分位數", "標準差"]
                {
                    let delta = cur.f(k) - theirs.f(k);
                    let text = format!(
                        "{}{}",
                        if delta > 0.0 { "+" } else { "" },
                        to_fixed(delta, 3)
                    );
                    let tone = match delta {
                        x if x < -0.0005 => Tone::Grade(Grade::Medium),
                        x if x > 0.0005 => Tone::Warn,
                        _ => Tone::Normal,
                    };
                    row.push(Cell::toned(text, tone));
                }
                Some(row)
            })
            .collect();
        if !rows.is_empty() {
            d.blank();
            d.heading(format!("與{name}相比（本方案 − {name}，負的是更快）"));
            d.push(Block::Table(Table {
                columns: vec![
                    left("口徑"),
                    right("Δ平均數"),
                    right("Δ中位數"),
                    right("Δ90% VaR"),
                    right("Δ90% CVaR"),
                    right("Δσ"),
                ],
                rows,
            }));
        }
    }
    d.blank();
    let words = num(full.get("語料字數")).unwrap_or(0.0);
    let mut foot = format!(
        "語料：經典文學作品節選，清洗後共 {} 字。",
        grouped(words as i64)
    );
    if let Some(u) = num(full.get("未編碼字數")).filter(|u| *u > 0.0) {
        foot.push_str(&format!(
            "其中 {} 字不在碼表内，已跳過。",
            grouped(u as i64)
        ));
    }
    d.dim(foot);
    d.dim("90% VaR 是右側 90% 分位數：只有一成的文本比它更慢。90% CVaR 是這一成最慢文本的平均當量，圖中紅色區域即這批樣本。");
    d
}

#[allow(clippy::too_many_arguments)]
fn chart(
    d: &mut Doc,
    title: &str,
    subtitle: Option<&str>,
    stat: &Value,
    reference: Option<(f64, f64)>,
    ref_name: Option<&str>,
    lo: f64,
    hi: f64,
    bins: usize,
) {
    let st = Stat(stat);
    d.heading(title);
    if let Some(s) = subtitle {
        d.dim(s);
    }
    d.dim(format!(
        "{} 個樣本 · 每樣本 {} 字 · 標準差 σ= {}",
        grouped(st.f("樣本數") as i64),
        crate::league::js_number(st.f("窗口長度")),
        to_fixed(st.f("標準差"), 3)
    ));
    if let Some((mu, sigma)) = reference {
        d.dim(format!(
            "灰點爲{}方案在同一設置下的正態化分佈（μ={} · σ={}）",
            ref_name.unwrap_or("參考方案"),
            to_fixed(mu, 3),
            to_fixed(sigma, 3)
        ));
    }
    let dist = stat
        .get("分佈")
        .map(unpack_distribution)
        .unwrap_or_default();
    let bins = bins.max(4);
    let (smooth, _, total) = rebin(&dist, bins, lo, hi);
    let width = (hi - lo) / bins as f64;
    let var = st.f("九零分位數");
    let out = smooth
        .iter()
        .enumerate()
        .map(|(i, &c)| {
            let center = lo + (i as f64 + 0.5) * width;
            Bin {
                lower: lo + i as f64 * width,
                upper: lo + (i as f64 + 1.0) * width,
                center,
                share: if total > 0.0 { c / total } else { 0.0 },
                reference: reference.map(|(mu, sigma)| normal_pdf(center, mu, sigma) * width),
                tail: center >= var,
            }
        })
        .collect();
    d.push(Block::Histogram(Histogram {
        bins: out,
        min: lo,
        max: hi,
        markers: vec![
            ("平均數".into(), st.f("平均數")),
            ("中位數".into(), st.f("中位數")),
            ("90% VaR".into(), var),
            ("90% CVaR".into(), st.f("九零條件分位數")),
        ],
    }));
}
