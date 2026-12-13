//! 單方案視圖，拿真存檔對網站算出來的數。

use yat_core::archive::Scheme;
use yat_core::doc::{Block, Doc};
use yat_core::views;

fn schemes() -> Vec<Scheme> {
    let data = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
    yat_core::load::builtin(|name| std::fs::read(data.join(name)).ok()).expect("自帶方案")
}

fn by_key<'a>(s: &'a [Scheme], key: &str) -> &'a Scheme {
    s.iter().find(|x| x.key == key).unwrap()
}

fn tables(d: &Doc) -> Vec<&yat_core::doc::Table> {
    d.blocks
        .iter()
        .filter_map(|b| match b {
            Block::Table(t) => Some(t),
            _ => None,
        })
        .collect()
}

#[test]
fn heatmap_statistics_match_the_site() {
    let s = schemes();
    let ling = by_key(&s, "yuhao-ling");
    let d = views::heatmap(ling, false, true);
    let t = tables(&d);
    assert_eq!(t[0].rows[0][1].text, "52.9%");
    assert_eq!(t[0].rows[1][1].text, "47.1%");
    let fingers: Vec<&str> = t[2].rows[0].iter().map(|c| c.text.as_str()).collect();
    assert_eq!(
        fingers,
        ["5.2%", "11.1%", "12.1%", "24.6%", "0.0%", "23.8%", "11.1%", "9.4%", "2.7%"]
    );
    let d = views::heatmap(ling, true, true);
    let fingers: Vec<String> = tables(&d)[2].rows[0]
        .iter()
        .map(|c| c.text.clone())
        .collect();
    assert_eq!(
        fingers,
        ["6.9%", "10.7%", "14.1%", "20.2%", "0.0%", "25.0%", "11.6%", "10.0%", "1.5%"]
    );
}

#[test]
fn heatmap_key_labels_with_punctuation_simulated() {
    let s = schemes();
    let ling = by_key(&s, "yuhao-ling");
    let d = views::heatmap(ling, false, true);
    let kb = d
        .blocks
        .iter()
        .find_map(|b| match b {
            Block::Keyboard(k) => Some(k),
            _ => None,
        })
        .unwrap();
    let find = |label: &str| {
        kb.rows
            .iter()
            .flatten()
            .find(|k| k.label == label)
            .unwrap()
            .value
            .clone()
    };
    assert_eq!(find("Q").as_deref(), Some("1.6%"));
    assert_eq!(find("D").as_deref(), Some("5.1%"));
    assert_eq!(find("I").as_deref(), Some("4.4%"));
    assert_eq!(find(";").as_deref(), Some("0.7%"));
    assert_eq!(find(",").as_deref(), Some("2.8%"));
    assert_eq!(find("'").as_deref(), Some("0.3%"));
    assert_eq!(find("4").as_deref(), Some("0.0%"));
    assert_eq!(find("1"), None);
    assert_eq!(find("Space"), None);
}

#[test]
fn rebinning_matches_the_site_for_ling_against_joy() {
    let s = schemes();
    let ling = by_key(&s, "yuhao-ling");
    let full = ling.archive.result("連續文本當量").unwrap()["統計"]["全碼加選重"].clone();
    let dist = views::unpack_distribution(&full["分佈"]);
    let total: f64 = dist.iter().map(|(_, c)| c).sum();
    assert_eq!(total, 20000.0);
    let (lo, hi) = (1.2508474576271214, 1.3939189189189203);
    let (smooth, raw, _) = views::rebin(&dist, 56, lo, hi);
    let want = [
        1., 1., 8., 4., 9., 24., 19., 57., 45., 120., 117., 238., 341., 251., 481., 471., 847.,
        559., 1098., 784., 1310., 1497., 1025., 1553., 977., 1369., 825., 1191., 674., 863., 741.,
        441., 542., 287., 291., 185., 225., 96., 145., 93., 56., 42., 32., 24., 10., 8., 4., 9.,
        4., 1., 0., 0., 3., 0., 0., 2.,
    ];
    assert_eq!(raw, want);
    assert_eq!(
        &smooth[..10],
        &[1.0, 2.75, 5.25, 6.25, 11.5, 19.0, 29.75, 44.5, 66.75, 100.5]
    );
}

#[test]
fn the_shared_range_comes_from_both_charts_and_the_reference() {
    let s = schemes();
    let ling = by_key(&s, "yuhao-ling");
    let joy = by_key(&s, "yuhao-joy");
    let d = views::continuous(
        ling,
        views::ContinuousChoice {
            frequency: "知乎簡體",
            tier: 7,
            reference: Some(joy),
            bins: 56,
            sampling: (100, 20_000),
            bin: None,
        },
    );
    let h = d
        .blocks
        .iter()
        .find_map(|b| match b {
            Block::Histogram(h) => Some(h),
            _ => None,
        })
        .unwrap();
    assert_eq!(h.min, 1.2508474576271214);
    assert_eq!(h.max, 1.3939189189189203);
}

#[test]
fn short_code_rows_stop_where_the_site_stops() {
    let s = schemes();
    let d = views::short_code_efficiency(by_key(&s, "yuhao-ling"));
    let t = tables(&d)[0];
    let ns: Vec<&str> = t.rows.iter().map(|r| r[0].text.as_str()).collect();
    assert_eq!(ns, ["0", "5", "10", "25", "50", "75", "100", "150", "200"]);
    assert_eq!(t.rows[0][1].text, "3.644");
    // N=200 那一行，臺標與上一行相同，留空；古籍這一版起不同了，寫出來。
    assert_eq!(t.rows[8][3].text, "");
    assert_eq!(t.rows[8][4].text, "3.407");
    assert_eq!(t.rows[8][5].text, "3.186");
}

#[test]
fn every_view_builds_for_every_scheme() {
    let s = schemes();
    for x in &s {
        views::static_duplicates(x);
        views::dynamic_selection(x);
        views::maximum_candidates(x);
        views::speed_equivalent(x);
        views::code_table(x, "a", false);
        views::code_table(x, "a", true);
        // 沒有碼表：要碼表的格打得開，說怎麼取碼表；不要碼表的照常列。
        for a in yat_core::app::Analysis::ALL {
            let doc = match a {
                yat_core::app::Analysis::Dynamic => views::dynamic_selection(x),
                yat_core::app::Analysis::Speed => views::speed_equivalent(x),
                yat_core::app::Analysis::Candidates => views::maximum_candidates(x),
                yat_core::app::Analysis::ShortCode => views::short_code_efficiency(x),
                _ => continue,
            };
            let p = doc.pick.clone().expect("可點");
            for row in 0..doc.pick_rows() {
                for &col in &p.columns {
                    assert!(
                        views::drill(x, a, row, col).is_some(),
                        "{} {a:?} {row} {col}",
                        x.key
                    );
                }
            }
        }
        views::short_code_efficiency(x);
        views::heatmap(x, false, true);
        views::heatmap(x, true, false);
        for tier in 0..8 {
            views::continuous(
                x,
                views::ContinuousChoice {
                    frequency: "古籍繁體",
                    tier,
                    reference: s.first(),
                    bins: 30,
                    sampling: (100, 20_000),
                    bin: Some(tier * 7),
                },
            );
        }
    }
}

#[test]
fn recompute_inputs_load() {
    let data = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
    let inputs = yat_core::inputs::load(|n| std::fs::read(data.join(n)).ok()).expect("輸入");
    let sum: f64 = inputs.frequency("北語簡體字頻").values().sum();
    assert!((sum - 1.0).abs() < 1e-9);
    // 繁簡聯合逐字取大：比北語多出只在臺標裏的字。
    assert!(inputs.frequency("繁簡聯合字頻").len() >= inputs.frequency("北語簡體字頻").len());
    assert_eq!(inputs.table_charset("GB2312").len(), 6763);
    assert_eq!(inputs.table_charset("通用規範").len(), 8105);
    assert_eq!(inputs.table_charset("常用國字").len(), 4808);
    assert!(inputs.equiv.len() > 2000);
}
