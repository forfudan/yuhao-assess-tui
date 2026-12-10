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
    // 指標欄從第一項往下：靜態重碼是第八項。
    check("static", "2jjjjjjj", 130, 40);
    check("dynamic", "2jjjjjjjj", 130, 40);
    check("candidates", "2jjjjjjjjj", 120, 40);
    check("speed", "2jjjjjjjjjj", 120, 40);
    check("short-code", "2jjjjjjjjjjjj", 120, 40);
    check("heatmap-short", "2G3t", 120, 44);
    check("continuous", "2Gkk", 120, 44);
}

#[test]
fn help_page() {
    check("help", "?", 100, 44);
    // 矮屏放不下全部鍵：j 捲到底，底邊寫着位置。
    check(
        "help-scrolled",
        "?\\{end}jjjjjjjjjjjjjjjjjjjjjjjjjjjjjj",
        80,
        20,
    );
}
