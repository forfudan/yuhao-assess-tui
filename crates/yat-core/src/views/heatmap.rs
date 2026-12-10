//! 鍵位熱力。

use super::*;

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
/// `code_length`：平均碼長（有碼表時是碼表的，沒有就是 [`FALLBACK_CODE_LENGTH`]）。
pub fn key_frequency(
    dist: &[(String, f64)],
    key: &str,
    simulate: bool,
    code_length: f64,
) -> (f64, f64) {
    let mut count = dist
        .iter()
        .find(|(k, _)| k == key)
        .map(|(_, v)| *v)
        .unwrap_or(0.0);
    let total: f64 = dist.iter().map(|(_, v)| v).sum();
    if simulate && total > 0.0 {
        let ratio = PUNCTUATION_CHAR_RATIO
            / (PUNCTUATION_CHAR_RATIO + (1.0 - PUNCTUATION_CHAR_RATIO) * code_length);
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

fn cap(dist: &[(String, f64)], key: &str, label: &str, span: u8, sim: (bool, f64)) -> Key {
    let (f, count) = key_frequency(dist, key, sim.0, sim.1);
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
    // 有碼表就照網站用碼表的平均碼長，沒有就按 2 算（網站對內置方案也是）。
    let length = s
        .details
        .as_ref()
        .map(|det| det.average_code_length[short as usize])
        .unwrap_or(FALLBACK_CODE_LENGTH);
    let simulate = (simulate, length);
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
    // 網站滑鼠懸停每顆鍵看到的精確百分比：按頻率排好，兩位小數。
    let mut exact: Vec<(String, f64)> = KEY_ROWS
        .iter()
        .flatten()
        .map(|k| k.to_string())
        .chain(["space".to_string(), "'".to_string()])
        .map(|k| {
            let (f, count) = key_frequency(&dist, &k, simulate.0, simulate.1);
            (k, if count > 0.0 { f } else { 0.0 })
        })
        .filter(|(_, f)| to_fixed(*f * 100.0, 2) != "0.00")
        .collect();
    exact.sort_by(|a, b| b.1.total_cmp(&a.1));
    d.heading("各鍵頻率（兩位小數，高到低）");
    for chunk in exact.chunks(10) {
        d.text(
            chunk
                .iter()
                .map(|(k, f)| {
                    let label = if k == "space" {
                        "空格".to_string()
                    } else {
                        k.to_uppercase()
                    };
                    format!("{label} {}", percent(*f, 2))
                })
                .collect::<Vec<_>>()
                .join("  "),
        );
    }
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
    let basis = match s.details {
        Some(_) => format!("平均碼長取碼表的 {}", to_fixed(length, 2)),
        None => "沒有碼表，平均碼長按 2 算，與網站對內置方案相同".into(),
    };
    d.dim(format!("模擬標點：現代漢語文本中標點約占 13%，按 ; 10%、, 40%、. 40%、/ 5%、' 5% 疊加到按鍵統計上（{basis}）。統計分析用的是存檔原始次數，不受這一項影響。"));
    d
}
