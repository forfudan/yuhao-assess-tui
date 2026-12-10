//! 速度當量。

use super::*;

const SPEED_NOTES: [&str; 5] = [
    "基於知乎字頻表",
    "基於簡體字頻表",
    "基於臺標繁體字頻表",
    "基於古籍字頻",
    "基於繁簡聯合字頻表",
];

pub fn speed_equivalent(s: &Scheme) -> Doc {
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
    d.push_pick(
        Table {
            columns: vec![
                left("字頻來源"),
                right("全碼當量"),
                right("一級簡碼"),
                right("二級簡碼"),
                right("全部簡碼"),
                left("説明"),
            ],
            rows,
        },
        vec![0, 1, 2, 3, 4],
    );
    d.blank();
    d.dim("Enter：在當量上看當量分佈，在字頻來源上看當量例字（要碼表）。");
    d.dim("選重鍵按實際輸入習慣折算：二重記爲 ; 、三重記爲 ' ，四重及以後仍記爲數字鍵。");
    d
}

/// 當量檔的説明（`speedEquivalentService.ts` 的 `generateEquivDescription`）。
pub fn equivalent_note(v: f64) -> &'static str {
    match v {
        v if v >= 2.1 => "多爲含小指或無名指的異指大跨排",
        v if v >= 2.0 => "多爲單手相連二指大跨排",
        v if v >= 1.9 => "多爲單手大小跨排、或同手含小指組合",
        v if v >= 1.8 => "多爲食指跨排、或單手相鄰跨排",
        v if v >= 1.7 => "多爲含無名指小指單手小跨排",
        v if v >= 1.6 => "多爲含食指中指單手小跨排",
        v if v >= 1.5 => "多爲單手小跨排、或同指同排",
        v if v >= 1.4 => "多爲含食指同手同排或小跨排",
        v if v >= 1.3 => "多爲同指連擊、或非中排的雙手互擊",
        v if v >= 1.2 => "多爲小跨排、或同排的雙手互擊",
        v if v >= 1.1 => "多爲涉及食指和中指的雙手互擊",
        _ => "雙手互擊的特殊組合",
    }
}

/// 點速度當量表的一格：當量上是那一張碼表的當量分佈，字頻來源上是當量例字。
pub fn speed_drill(s: &Scheme, row: usize, col: usize) -> Option<Doc> {
    let f = FREQUENCIES.get(row)?;
    let mut d = Doc::default();
    const KINDS: [&str; 4] = ["全碼", "一簡", "二簡", "全簡"];
    if col == 0 {
        d.heading(format!("{f}字頻 · 當量例字"));
    } else {
        d.heading(format!("{f}字頻 - {}當量分佈", KINDS.get(col - 1)?));
    }
    let Some(det) = &s.details else {
        needs_table(&mut d, s);
        return Some(d);
    };
    if col == 0 {
        let list = det.examples.get(row).map(Vec::as_slice).unwrap_or(&[]);
        d.dim(format!(
            "共 {} 個字，按加權當量差（簡碼當量 − 全碼當量）× 字頻的絕對值降序。/ 搜索字或編碼，Esc 返回。",
            grouped(list.len() as i64)
        ));
        d.blank();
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
        return Some(d);
    }
    let buckets = det.equivalence.get(row).and_then(|p| p.get(col - 1))?;
    d.dim("碼對按當量值分檔，佔比是該檔碼對的字頻加權佔比。");
    d.blank();
    let rows = buckets
        .iter()
        .filter(|b| !b.key_pairs.is_empty())
        .map(|b| {
            vec![
                Cell::new(to_fixed(b.equiv_value, 1)),
                Cell::new(percent(b.frequency_ratio, 2)),
                Cell::new(equivalent_note(b.equiv_value)),
                Cell::toned(b.key_pairs.join(" "), Tone::Dim),
            ]
        })
        .collect();
    d.push(Block::Table(Table {
        columns: vec![
            right("當量值"),
            right("佔比"),
            left("説明"),
            left("按鍵組合"),
        ],
        rows,
    }));
    Some(d)
}
