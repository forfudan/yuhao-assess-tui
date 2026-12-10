//! 碼表解析：碼表裏每個字的五樣編碼（網站 `ProcessTablePage.tsx` 的預覽表）。

use super::*;

/// 一頁最多列這麼多條；再多就要搜索。
pub const TABLE_SHOWN: usize = 1000;

pub fn code_table(s: &Scheme, query: &str) -> Doc {
    let mut d = Doc::default();
    d.dim("碼表解析成每個字的全碼、簡碼與帶選重的編碼。各項測評都從這幾張表算。");
    d.blank();
    let meta = |k: &str| {
        s.archive
            .table_meta(k)
            .and_then(Value::as_str)
            .unwrap_or("")
    };
    let mut line = Vec::new();
    for k in ["分隔符", "第一列類型"] {
        if !meta(k).is_empty() {
            line.push(format!("{k}：{}", meta(k)));
        }
    }
    if let Some(h) = s.archive.hash() {
        line.push(format!("哈希：{h}"));
    }
    if !line.is_empty() {
        d.text(line.join(" · "));
    }
    if let Some(u) = s.archive.meta("碼表下載鏈接").filter(|u| !u.is_empty()) {
        d.dim(format!("碼表下載鏈接：{u}"));
    }
    let Some(det) = &s.details else {
        needs_table(&mut d, s);
        return d;
    };
    let dist = |v: &[(usize, usize)]| {
        v.iter()
            .map(|(len, n)| format!("{len}碼 {}", grouped(*n as i64)))
            .collect::<Vec<_>>()
            .join("、")
    };
    d.text(format!(
        "解析出 {} 個字符 · {} · 全碼 {} · 簡碼 {}",
        grouped(det.parsed_chars as i64),
        if det.has_words {
            "包含詞語數據"
        } else {
            "僅單字"
        },
        dist(&det.code_lengths[0]),
        dist(&det.code_lengths[1]),
    ));
    if !det.selection_key_conflicts.is_empty() {
        d.warn(format!(
            "選重鍵 {} 同時也是編碼用鍵，實際輸入時會衝突。",
            det.selection_key_conflicts.join(" ")
        ));
    }
    d.blank();
    let q = query.to_lowercase();
    let hit = |e: &crate::compute::Entry| {
        q.is_empty()
            || [
                &e.character,
                &e.full,
                &e.short,
                &e.full_with_selection,
                &e.short_with_selection,
            ]
            .iter()
            .any(|t| t.to_lowercase().contains(&q))
    };
    let matched: Vec<&crate::compute::Entry> = det.entries.iter().filter(|e| hit(e)).collect();
    let rows = matched
        .iter()
        .take(TABLE_SHOWN)
        .map(|e| {
            vec![
                Cell::new(e.character.clone()),
                Cell::new(e.full.clone()),
                Cell::new(e.short.clone()),
                Cell::new(e.full_with_selection.clone()),
                Cell::new(e.short_with_selection.clone()),
            ]
        })
        .collect();
    let head = match (q.is_empty(), matched.len() > TABLE_SHOWN) {
        (true, true) => format!(
            "共 {} 條，列前 {TABLE_SHOWN} 條。/ 搜索字或編碼。",
            grouped(det.entries.len() as i64)
        ),
        (true, false) => format!(
            "共 {} 條。/ 搜索字或編碼。",
            grouped(det.entries.len() as i64)
        ),
        (false, true) => format!(
            "「{query}」符合 {} 條，列前 {TABLE_SHOWN} 條。Esc 清除搜索。",
            grouped(matched.len() as i64)
        ),
        (false, false) => format!(
            "「{query}」符合 {} 條。Esc 清除搜索。",
            grouped(matched.len() as i64)
        ),
    };
    d.dim(head);
    d.push(Block::Table(Table {
        columns: vec![
            left("漢字"),
            left("全碼"),
            left("簡碼"),
            left("全碼帶選重"),
            left("簡碼帶選重"),
        ],
        rows,
    }));
    d
}
