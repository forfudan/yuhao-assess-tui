//! 單個方案的七項分析，照網站各頁（`src/pages/*Page.tsx`）。每項一個模塊。
//!
//! 網站對內置方案從來不載碼表（`atomResetService.ts` 的 `應用方案數據`），所以那些
//! 要碼表纔算得出的彈窗對讀存檔來的方案是死的；現算的方案有碼表，那幾樣詳情由
//! [`crate::compute::Details`] 帶着，在各自的視圖裏畫出來。

use serde_json::Value;

use crate::archive::{get, num, Scheme};
use crate::doc::{
    Align, Bin, Block, Cell, Doc, Grade, Histogram, Key, Keyboard, Palette, Table, Tone,
};
use crate::format::{grouped, per_myriad, percent, to_fixed};
use crate::league::FREQUENCIES;

/// 存檔裏的十四個字集鍵，照網站的順序。
pub const CHARSETS: [&str; 14] = [
    "GB2312",
    "通用規範",
    "常用國字",
    "CJK基本",
    "到CJK擴A",
    "到CJK擴B",
    "到CJK擴C",
    "到CJK擴D",
    "到CJK擴E",
    "到CJK擴F",
    "到CJK擴G",
    "到CJK擴H",
    "到CJK擴I",
    "到CJK擴J",
];

fn int(v: Option<&Value>) -> String {
    match num(v) {
        Some(x) => grouped(x as i64),
        None => "-".into(),
    }
}

fn right(t: &str) -> (String, Align) {
    (t.to_string(), Align::Right)
}

fn left(t: &str) -> (String, Align) {
    (t.to_string(), Align::Left)
}

/// 一串編碼最多列這麼多個（最大候選是 1 的方案，每個編碼都並列，可以上萬個）。
pub const CODES_SHOWN: usize = 300;

/// 前 `n` 個，後面寫「…共 N 個」。
pub fn capped(items: &[String], n: usize) -> String {
    match items.len() > n {
        true => format!("{} …共 {} 個", items[..n].join(" "), items.len()),
        false => items.join(" "),
    }
}

#[cfg(test)]
mod capped_tests {
    #[test]
    fn long_lists_are_cut_with_a_count() {
        let codes: Vec<String> = (0..5).map(|i| format!("c{i}")).collect();
        assert_eq!(super::capped(&codes, 10), "c0 c1 c2 c3 c4");
        assert_eq!(super::capped(&codes, 2), "c0 c1 …共 5 個");
    }
}

mod candidates;
mod continuous;
mod dynamic;
mod heatmap;
mod short_code;
mod speed;
mod static_dup;
pub use candidates::*;
pub use continuous::*;
pub use dynamic::*;
pub use heatmap::*;
pub use short_code::*;
pub use speed::*;
pub use static_dup::*;
