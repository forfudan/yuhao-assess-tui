//! 候選個數。

use super::*;
use yuhao_metrics_core::charset::CumulativeCharset;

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

/// 存檔裏有的那幾行：（顯示名, 最大候選個數, 編碼列表）。
fn candidate_rows(sec: &Value) -> Vec<(&'static str, f64, Vec<String>)> {
    CANDIDATE_ROWS
        .iter()
        .filter_map(|(key, name)| {
            let r = sec.get(*key)?;
            let n = num(r.get("最大候選個數"))?;
            r.get("編碼列表")?.as_array()?;
            Some((*name, n, crate::league::as_str_list(r.get("編碼列表"))))
        })
        .collect()
}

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
    let rows: Vec<Vec<Cell>> = candidate_rows(sec)
        .into_iter()
        .map(|(name, n, codes)| {
            let shown = match codes.len() {
                0..=3 => codes.join(","),
                n => format!("{}…（共 {n} 個）", codes[..3].join(",")),
            };
            vec![
                Cell::new(name),
                Cell::new(crate::league::js_number(n)),
                Cell::new(shown),
            ]
        })
        .collect();
    d.push_pick(
        Table {
            columns: vec![
                left("字符集"),
                (String::from("候選個數"), Align::Center),
                left("對應編碼"),
            ],
            rows,
        },
        vec![2],
    );
    d.blank();
    d.dim("Enter 看這一行的全部編碼與每個編碼上的字（字要碼表）。");
    if let Some(n) = num(sec.get("字符數")) {
        d.dim(format!(
            "本方案累計收録 {} 個漢字（CJK 基本區到擴展 J 區共 {} 個漢字）",
            grouped(n as i64),
            // 網站從 cjkBlocks.json 派生；這裏從庫的同一張區塊表派生。
            grouped(CumulativeCharset::ToJ.theoretical_size(None) as i64)
        ));
    }
    d.dim("最大候選項個數評估輸入法的選字體驗，數值越小表示翻頁次數越少，檢字效率越高。計算考慮了：一、單字全碼和指定字符集，統計每個編碼對應的漢字數量；二、取所有編碼中候選項個數的最大值作爲該字符集的評估指標。");
    d
}

/// 點候選個數表的一行：這一行的全部編碼，與每個編碼在全碼表上的字
/// （`MaximumCandidatesPage.tsx` 的「展開全部」與 `顯示編碼詳情`）。
pub fn candidates_drill(s: &Scheme, row: usize) -> Option<Doc> {
    let sec = s.archive.result("候選個數分析")?;
    let (name, n, codes) = candidate_rows(sec).into_iter().nth(row)?;
    let mut d = Doc::default();
    d.heading(format!(
        "{name} · 最大候選 {} 個的編碼（共 {} 個）",
        crate::league::js_number(n),
        grouped(codes.len() as i64)
    ));
    match &s.details {
        Some(det) => {
            d.dim("每個編碼在全碼表上的全部字，碼表次序。/ 搜索編碼或字，Esc 返回。");
            d.blank();
            let rows = codes
                .iter()
                .map(|c| {
                    let chars = det.chars_on(c);
                    vec![
                        Cell::new(c.clone()),
                        Cell::new(chars.len().to_string()),
                        Cell::new(chars.join(" ")),
                    ]
                })
                .collect();
            d.push(Block::Table(Table {
                columns: vec![left("編碼"), right("字數"), left("候選項")],
                rows,
            }));
        }
        None => {
            d.dim("/ 搜索編碼，Esc 返回。");
            d.blank();
            d.push(Block::Table(Table {
                columns: vec![left("編碼")],
                rows: codes.iter().map(|c| vec![Cell::new(c.clone())]).collect(),
            }));
            needs_table(&mut d, s);
        }
    }
    Some(d)
}
