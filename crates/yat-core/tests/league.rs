//! 拿倉裏真的 28 份存檔驗聯賽表。

use yat_core::archive::Scheme;
use yat_core::league::{self, Code, Kind};

fn schemes() -> Vec<Scheme> {
    let data = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
    yat_core::load::builtin(|name| std::fs::read(data.join(name)).ok()).expect("自帶方案")
}

fn row<'a>(t: &'a league::Table, key: &str, schemes: &[Scheme]) -> &'a league::Row {
    t.rows
        .iter()
        .find(|r| schemes[r.scheme].key == key)
        .expect(key)
}

#[test]
fn all_twenty_eight_load_in_list_order() {
    let s = schemes();
    assert_eq!(s.len(), 28);
    assert_eq!(s[0].key, "yuhao-ling");
    assert_eq!(s[0].name, "靈明");
}

#[test]
fn static_counts_read_the_archive_verbatim() {
    let s = schemes();
    let t = league::table(&s, Kind::StaticCount, "知乎簡體", Code::Full);
    assert_eq!(t.columns[0], "GB2312");
    let ling = row(&t, "yuhao-ling", &s);
    // 存檔：GB2312 全碼重碼字數 382，到CJK擴J 67084。
    assert_eq!(ling.cells[0].text, "382");
    assert_eq!(ling.cells[6].text, "67084");
    let t = league::table(&s, Kind::StaticSelections, "知乎簡體", Code::Full);
    // 選重個數 = 字數 − 組數：382 − 184 = 198；67084 − 22562 = 44,522。
    let ling = row(&t, "yuhao-ling", &s);
    assert_eq!(ling.cells[0].text, "198");
    assert_eq!(ling.cells[6].text, "44,522");
}

#[test]
fn dynamic_and_speed_are_formatted_as_on_the_site() {
    let s = schemes();
    let t = league::table(&s, Kind::DynamicSorted, "知乎簡體", Code::Full);
    assert_eq!(row(&t, "yuhao-ling", &s).cells[0].text, "2.54‱");
    let t = league::table(&s, Kind::Speed, "知乎簡體", Code::Full);
    assert_eq!(row(&t, "yuhao-ling", &s).cells[0].text, "1.276");
    assert_eq!(row(&t, "yuhao-ling", &s).cells[3].text, "1.292");
}

#[test]
fn special_schemes_and_gaps_sink_both_ways() {
    let s = schemes();
    for desc in [false, true] {
        for kind in Kind::ALL {
            let mut t = league::table(&s, kind, "古籍繁體", Code::Short);
            for col in 0..t.columns.len() {
                league::sort(&mut t, col, desc);
                // 先普通後特殊；每一段裏先有數後無數。
                let mut seen_special = false;
                let mut seen_gap = false;
                for r in &t.rows {
                    if r.special && !seen_special {
                        seen_special = true;
                        seen_gap = false;
                    }
                    assert!(!(seen_special && !r.special), "{kind:?} 特殊方案不在最後");
                    let gap = r.cells[col].value.is_none();
                    assert!(!(seen_gap && !gap), "{kind:?} 列 {col} 缺數的沒墊底");
                    seen_gap |= gap;
                }
            }
        }
    }
}

#[test]
fn hidden_schemes_leave_the_league_but_not_the_list() {
    use yat_core::action::{Action, Panel};
    let mut app = yat_core::app::App::new(schemes());
    app.focus = Panel::Schemes;
    app.apply(Action::Down); // 靈明五碼
    app.apply(Action::ToggleShown);
    let t = app.league_table(Kind::StaticCount);
    assert_eq!(t.rows.len(), 27);
    assert!(t.rows.iter().all(|r| r.scheme != 1));
    // 全選：有移出的就全部放回；全在時只留游標那一個。
    app.apply(Action::ToggleAll);
    assert_eq!(app.league_table(Kind::StaticCount).rows.len(), 28);
    app.apply(Action::ToggleAll);
    let t = app.league_table(Kind::StaticCount);
    assert_eq!(t.rows.len(), 1);
    assert_eq!(t.rows[0].scheme, 1);
    // 在主表裏從移出的方案往下走，落到表裏的第一行。
    app.apply(Action::ToggleAll);
    app.apply(Action::ToggleShown);
    app.focus = Panel::Main;
    app.apply(Action::Down);
    assert_eq!(app.scheme, 0);
}
