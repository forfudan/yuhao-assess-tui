//! 候選個數。

use super::*;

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
