//! 一個字佔幾格。**全樹只有這裏決定寬度**：量欄寬、擺字、讀回已畫的緩衝都問這裏。
//!
//! 照 yumete 的 `yumete-cjk/src/width.rs` 搬來的那一半。三個不同的問題，別混：
//!
//! | 問的是 | 叫 |
//! | --- | --- |
//! | 終端會畫多寬（量欄寬、擺字） | [`str_width`] |
//! | ratatui 按什麼擺格子（讀回已畫的緩衝） | [`drawn_width`] |
//! | 這一個字要不要補第二格 | [`needs_a_second_cell`] |
//!
//! ⚠️ **按字素簇算，不逐 char 相加**：`⚠️` 是 U+26A0 ＋ VS16，逐 char 加得 1，
//! 終端畫 2，它後面這一行每一列都錯一格。

use std::sync::atomic::{AtomicBool, Ordering};

use unicode_segmentation::UnicodeSegmentation;
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

/// 歧義寬度（East Asian Ambiguous）的字算不算兩格。
///
/// `— … “” † ‡ ‱ ※ ↑` 與整個畫框字元區（`│ ─ ┌`）都是歧義寬度：拉丁字體一格，
/// CJK 字體兩格。**問終端一次**（見 `ambiguous` 模塊），沒有答案就當一格。
static AMBIGUOUS_IS_WIDE: AtomicBool = AtomicBool::new(false);

pub fn set_ambiguous_wide(wide: bool) {
    AMBIGUOUS_IS_WIDE.store(wide, Ordering::Relaxed);
}

pub fn ambiguous_is_wide() -> bool {
    AMBIGUOUS_IS_WIDE.load(Ordering::Relaxed)
}

/// 私用區：**一律兩格**，不管 Annex #11 怎麼說。
///
/// 碼表裏的私用區碼位都是字根，字根字體每個字形都是全寬。按一格算，字根後面
/// 這一行每一列錯一格，而且 ratatui 不會替你修。
pub fn is_private_use(c: char) -> bool {
    matches!(c as u32, 0xE000..=0xF8FF | 0xF_0000..=0xF_FFFD | 0x10_0000..=0x10_FFFD)
}

/// 單個字自己的寬度。**別在一串字上逐個相加**，用 [`str_width`]。
pub fn char_width(c: char) -> usize {
    if is_private_use(c) {
        return 2;
    }
    match ambiguous_is_wide() {
        true => UnicodeWidthChar::width_cjk(c).unwrap_or(0),
        false => UnicodeWidthChar::width(c).unwrap_or(0),
    }
}

/// 終端畫 `s` 要幾格。
pub fn str_width(s: &str) -> usize {
    s.graphemes(true).map(grapheme_width).sum()
}

/// 一個字素簇的寬度，至少一格（孤立的組合符號也佔得住位置）。
pub fn grapheme_width(g: &str) -> usize {
    match g.as_bytes().first() {
        None => 0,
        Some(&b) if b <= 127 && !g.contains('\u{fe0f}') => 1,
        _ => {
            let base = match ambiguous_is_wide() {
                // `width_cjk` 已經把私用區算兩格，別再加。
                true => UnicodeWidthStr::width_cjk(g),
                false => {
                    UnicodeWidthStr::width(g) + g.chars().filter(|&c| is_private_use(c)).count()
                }
            };
            base.max(1)
        }
    }
}

/// **ratatui 怎麼量 `s`**：純 Annex #11，歧義一律一格，不管上面那個設置。
///
/// 讀回已畫的緩衝（無頭渲染、點擊映射）要按這個走；按 [`str_width`] 走，
/// 在歧義寬的終端上每個 `—` 會吞掉它後面那一個字。
pub fn drawn_width(s: &str) -> usize {
    UnicodeWidthStr::width(s)
}

/// 這個字素簇終端畫兩格，而 ratatui 只給了一格：要補第二格。
pub fn needs_a_second_cell(g: &str) -> bool {
    grapheme_width(g) > drawn_width(g).max(1)
}

/// 截到 `max` 格以內，截了就在末尾放一個 `…`。
pub fn elide(s: &str, max: usize) -> String {
    if str_width(s) <= max {
        return s.to_string();
    }
    let dots = str_width("…");
    if max < dots {
        return String::new();
    }
    let mut out = String::new();
    let mut used = 0;
    for g in s.graphemes(true) {
        let w = grapheme_width(g);
        if used + w + dots > max {
            break;
        }
        out.push_str(g);
        used += w;
    }
    out.push('…');
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn han_ascii_and_private_use() {
        assert_eq!(str_width("中a"), 3);
        assert_eq!(str_width("A\u{e000}B"), 4);
        assert_eq!(drawn_width("A\u{e000}B"), 3);
        assert!(needs_a_second_cell("\u{e000}"));
        assert!(!needs_a_second_cell("中"));
    }

    #[test]
    fn a_cluster_is_measured_whole() {
        // U+26A0 ＋ VS16：逐 char 加是 1，終端畫 2。
        assert_eq!(str_width("\u{26a0}\u{fe0f}"), 2);
        assert_eq!(str_width("\u{26a0}\u{fe0f}x"), 3);
    }

    #[test]
    fn elide_stays_inside() {
        assert_eq!(elide("靈明五碼", 8), "靈明五碼");
        assert_eq!(elide("靈明五碼", 7), "靈明五…");
        assert!(str_width(&elide("abcdef", 4)) <= 4);
    }
}
