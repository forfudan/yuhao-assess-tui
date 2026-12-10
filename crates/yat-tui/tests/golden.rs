//! 金樣幀（歧義寬度按一格，這是默認、也是終端不答時的答案）。

mod common;
use common::check;

#[test]
fn league_static_counts() {
    check("league-static", "", 120, 40);
}

#[test]
fn league_speed_sorted_descending_on_all_short_codes() {
    // 指標欄到「速度當量」，回主表，字頻換到北語，列游標到「全部簡碼當量」，排兩次（降序）。
    check("league-speed-sorted", "2jjjjj3flllss", 120, 40);
}

#[test]
fn league_narrow_scrolls_columns() {
    check("league-narrow", "llllll", 80, 24);
}

#[test]
fn single_views() {
    // 指標欄從第一項往下：方案設置是第八項，碼表解析第九項，靜態重碼第十項。
    check("settings", "2jjjjjjj3jjjjjjjjj", 120, 36);
    check("code-table", "2jjjjjjjj", 120, 30);
    check("static", "2jjjjjjjjj", 130, 40);
    check("dynamic", "2jjjjjjjjjj", 130, 40);
    check("candidates", "2jjjjjjjjjjj", 120, 40);
    check("speed", "2jjjjjjjjjjjj", 120, 40);
    check("short-code", "2jjjjjjjjjjjjjj", 120, 40);
    check("heatmap-short", "2G3t", 120, 44);
    check("continuous", "2Gkk", 120, 44);
}

#[test]
fn drills() {
    // 簡碼效率：游標到 N=10 一行、北語一列，Enter 看新增的簡碼字（存檔就有，不要碼表）。
    check("drill-short-code", "2jjjjjjjjjjjjjj3jjl\\{enter}", 120, 30);
    // 再搜「的」：只留這一行，標題上寫着搜索詞。
    check(
        "drill-short-code-search",
        "2jjjjjjjjjjjjjj3j\\{enter}/的\\{enter}",
        120,
        24,
    );
    // 候選個數：GB2312 那一行的全部編碼；沒有碼表，說怎麼取。
    check("drill-candidates", "2jjjjjjjjjjj3\\{enter}", 120, 30);
    // 連續當量：h/l 開直方圖的游標，下面寫那一箱的範圍與樣本數。
    check("continuous-bin", "2Gkk3lll", 120, 50);
    // 動態選重：要碼表的一格，提示按 c。
    check(
        "drill-dynamic-needs-table",
        "2jjjjjjjjjj3\\{enter}",
        100,
        24,
    );
    // 方案設置：改內置方案先複製一份，底下是輸入框。
    check("settings-edit", "2jjjjjjj3jjjjjjjjj\\{enter}", 120, 30);
}

#[test]
fn help_page() {
    check("help", "?", 100, 44);
    // 矮屏放不下全部鍵：j 捲到底，底邊寫着位置。
    check(
        "help-scrolled",
        "?\\{end}jjjjjjjjjjjjjjjjjjjjjjjjjjjjjjjjjjjjjjjj",
        80,
        20,
    );
}
