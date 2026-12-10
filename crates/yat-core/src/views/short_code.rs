//! 簡碼效率。

use super::*;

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
