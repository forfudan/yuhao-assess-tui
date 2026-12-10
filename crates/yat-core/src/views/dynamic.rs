//! 動態選重。

use super::*;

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

pub fn dynamic_selection(s: &Scheme) -> Doc {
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
    d.push_pick(
        Table {
            columns: vec![left("單字指標"), right("全碼"), right("出簡"), left("説明")],
            rows,
        },
        vec![1, 2],
    );
    d.blank();
    d.dim("Enter 看游標那一格的重碼詳情（要碼表）。");
    d.dim("‱ 爲萬分符。");
    d.dim("「原始碼表」，指字符編碼排序不經過任何處理，顯示實際的選重體驗。如果方案存在「出簡讓全」情况，則原始碼表下的全碼選重率會很高。");
    d.dim("「頻率降序」，指的是字符按照某字頻來源從高到底進行重新排序後的選重率。它可以反映這個方案在某字頻環境下的理想選重率。");
    d.dim("出簡：計算簡碼時，會提取碼表相同漢字中編碼長度最小之編碼，並視之爲簡碼。故而出現多重簡碼、兼容編碼、無理碼等特殊情况時，該列數據會出現失真現象。");
    d
}

/// 點動態選重表的一格：那一份字頻、全碼或出簡、頻率降序或原序下要選重的全部字
/// （`DynamicDuplicateAnalysisPage.tsx` 的 `顯示重碼字符詳情`）。
pub fn dynamic_drill(s: &Scheme, row: usize, col: usize) -> Option<Doc> {
    let (label, _, _) = DYNAMIC_ROWS.get(row)?;
    let short = match col {
        1 => false,
        2 => true,
        _ => return None,
    };
    let (frequency, original) = (row % 5, row >= 5);
    let mut d = Doc::default();
    let prefix = label.split('·').next().unwrap_or("");
    d.heading(format!(
        "{prefix}{}動態選重詳情{}",
        if short { "簡碼" } else { "全碼" },
        if original { "（原序）" } else { "" }
    ));
    let Some(det) = &s.details else {
        needs_table(&mut d, s);
        return Some(d);
    };
    let list = det
        .selections
        .get(frequency)
        .map(|p| &p[short as usize][original as usize][..])
        .unwrap_or(&[]);
    d.dim(format!(
        "共 {} 個要選重的字，字頻降序。/ 搜索字、編碼或候選，Esc 返回。",
        grouped(list.len() as i64)
    ));
    d.blank();
    let rows = list
        .iter()
        .enumerate()
        .map(|(i, x)| {
            let candidates: Vec<String> = x
                .candidates
                .iter()
                .map(|(c, f)| format!("{c}({}‱)", to_fixed(f * 10000.0, 2)))
                .collect();
            vec![
                Cell::new((i + 1).to_string()),
                Cell::new(x.character.clone()),
                Cell::new(x.code.clone()),
                Cell::new(to_fixed(x.frequency * 10000.0, 2)),
                Cell::toned(candidates.join("、"), Tone::Dim),
            ]
        })
        .collect();
    d.push(Block::Table(Table {
        columns: vec![
            right("序號"),
            left("字符"),
            left("編碼"),
            right("字頻（‱）"),
            left("重碼字符"),
        ],
        rows,
    }));
    Some(d)
}
