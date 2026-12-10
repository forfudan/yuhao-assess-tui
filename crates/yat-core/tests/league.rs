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

/// V8 的 `Array.prototype.sort` 在 64 個元素以下的做法，逐行照 `third_party/v8/builtins/array-sort.tq`：
/// 先 `CountAndMakeRun`，再對其餘的 `BinaryInsertionSort`。比較函數照抄，不假設它自洽。
fn v8_sort<T: Clone>(a: &mut [T], cmp: impl Fn(&T, &T) -> f64) {
    let n = a.len();
    assert!(n < 64, "只照抄了小陣列那一支");
    if n < 2 {
        return;
    }
    // CountAndMakeRun(0, n)
    let mut run = 2;
    let descending = cmp(&a[1], &a[0]) < 0.0;
    for idx in 2..n {
        let order = cmp(&a[idx], &a[idx - 1]);
        if (descending && order >= 0.0) || (!descending && order < 0.0) {
            break;
        }
        run += 1;
    }
    if descending {
        a[..run].reverse();
    }
    // BinaryInsertionSort(0, run, n)
    for start in run..n {
        let pivot = a[start].clone();
        let (mut left, mut right) = (0, start);
        while left < right {
            let mid = left + ((right - left) >> 1);
            if cmp(&pivot, &a[mid]) < 0.0 {
                right = mid;
            } else {
                left = mid + 1;
            }
        }
        a[left..=start].rotate_right(1);
    }
}

/// `ComparisonPage.tsx` 的 `包裝排序` 加上各列的比較：缺數的一方恆說自己大，不管另一方。
fn website(a: &league::Row, b: &league::Row, col: usize) -> f64 {
    if a.special && !b.special {
        return 1.0;
    }
    if !a.special && b.special {
        return -1.0;
    }
    match (a.cells[col].key, b.cells[col].key) {
        (None, _) => 1.0,
        (_, None) => -1.0,
        (Some(x), Some(y)) => x - y,
    }
}

#[test]
fn sorting_matches_the_website_row_for_row() {
    let s = schemes();
    let mut checked = 0;
    for freq in ["知乎簡體", "古籍繁體"] {
        for code in [Code::Full, Code::Short] {
            for kind in Kind::ALL {
                let base = league::table(&s, kind, freq, code);
                let n = base.rows.len();
                // 原序、倒序、錯開幾種：缺數的那幾行彼此的次序要隨輸入變。
                let orders: Vec<Vec<usize>> = vec![
                    (0..n).collect(),
                    (0..n).rev().collect(),
                    (0..n).map(|i| (i * 11) % n).collect(),
                    (0..n).map(|i| (i * 5 + 3) % n).collect(),
                ];
                for order in orders {
                    for col in 0..base.columns.len() {
                        for desc in [false, true] {
                            let mut t = base.clone();
                            t.rows = order.iter().map(|&i| base.rows[i].clone()).collect();
                            let mut expect = t.rows.clone();
                            // antd：降序是把比較結果取負。
                            v8_sort(&mut expect, |a, b| {
                                let r = website(a, b, col);
                                if desc {
                                    -r
                                } else {
                                    r
                                }
                            });
                            league::sort(&mut t, col, desc);
                            let got: Vec<usize> = t.rows.iter().map(|r| r.scheme).collect();
                            let want: Vec<usize> = expect.iter().map(|r| r.scheme).collect();
                            assert_eq!(got, want, "{kind:?} {freq} {code:?} 列 {col} 降序 {desc}");
                            checked += 1;
                        }
                    }
                }
            }
        }
    }
    assert!(checked > 1000);
}

#[test]
fn descending_puts_special_schemes_and_gaps_on_top_as_the_website_does() {
    let s = schemes();
    let mut t = league::table(&s, Kind::StaticCount, "知乎簡體", Code::Full);
    league::sort(&mut t, 0, true);
    let first_plain = t.rows.iter().position(|r| !r.special).unwrap();
    assert!(first_plain > 0, "存檔裏有特殊方案");
    assert!(t.rows[..first_plain].iter().all(|r| r.special));
    league::sort(&mut t, 0, false);
    assert!(!t.rows[0].special);
    assert!(t.rows.last().unwrap().special);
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
