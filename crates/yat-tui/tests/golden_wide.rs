//! 歧義寬的終端（CJK 字體）：畫框字、† ‡ ↑ 都佔兩格。單獨一個測試程序，
//! 因為寬度設置是整個進程一份。

mod common;

#[test]
fn ambiguous_wide_frames() {
    yat_tui::width::set_ambiguous_wide(true);
    assert_eq!(yat_tui::width::str_width("†‡"), 4);
    assert!(yat_tui::width::needs_a_second_cell("│"));
    common::check("wide-league", "2jjjjj3lllss", 120, 40);
    common::check("wide-continuous", "2Gkk", 120, 44);
}
