//! 靜態重碼。

use super::*;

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
