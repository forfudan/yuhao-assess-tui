//! 速度當量。

use super::*;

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
