//! 金樣幀：逐字節比對。`UPDATE_GOLDEN=1 cargo test` 重寫。
// 每個測試程序各用其中一部分。
#![allow(dead_code)]

use std::path::PathBuf;

/// 自帶方案只讀一次，每個測試拿一份拷貝。
pub fn app() -> yat_core::app::App {
    static SCHEMES: std::sync::OnceLock<Vec<yat_core::archive::Scheme>> =
        std::sync::OnceLock::new();
    let schemes = SCHEMES.get_or_init(|| {
        let data = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data");
        yat_core::load::builtin(|n| std::fs::read(data.join(n)).ok()).expect("自帶方案")
    });
    yat_core::app::App::new(schemes.clone())
}

pub fn check(name: &str, keys: &str, width: u16, height: u16) {
    let keys = yat_tui::keys::parse(keys).expect("鍵");
    let got = yat_tui::offscreen::shot(&mut app(), &keys, width, height, None);
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/golden")
        .join(format!("{name}.txt"));
    if std::env::var_os("UPDATE_GOLDEN").is_some() {
        std::fs::write(&path, &got).unwrap();
        return;
    }
    let want = std::fs::read_to_string(&path).unwrap_or_else(|_| {
        panic!(
            "沒有金樣 {}；UPDATE_GOLDEN=1 cargo test 生成",
            path.display()
        )
    });
    if got != want {
        panic!("{name} 與金樣不同。\n── 現在 ──\n{got}\n── 金樣 ──\n{want}");
    }
}
