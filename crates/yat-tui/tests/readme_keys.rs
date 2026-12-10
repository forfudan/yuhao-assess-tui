//! README 的鍵表與 `keys::bindings()` 同一份。

/// 兩條測試都讀寫 README：`UPDATE_GOLDEN` 時並行跑，後寫的會蓋掉先寫的那一段。
static README: std::sync::Mutex<()> = std::sync::Mutex::new(());

#[test]
fn the_readme_key_table_is_generated() {
    let _lock = README.lock().unwrap_or_else(|e| e.into_inner());
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../README.md");
    let text = std::fs::read_to_string(&path)
        .unwrap()
        .replace("\r\n", "\n");
    let (begin, end) = ("<!-- keys:begin -->\n", "<!-- keys:end -->");
    let a = text.find(begin).expect("README 裏沒有 keys:begin") + begin.len();
    let b = text.find(end).expect("README 裏沒有 keys:end");
    let want = yat_tui::keys::markdown_table();
    if std::env::var_os("UPDATE_GOLDEN").is_some() {
        std::fs::write(&path, format!("{}{}{}", &text[..a], want, &text[b..])).unwrap();
        return;
    }
    assert_eq!(
        &text[a..b],
        want,
        "README 的鍵表過期了：UPDATE_GOLDEN=1 cargo test -p yat-tui --test readme_keys"
    );
}

/// README 裏那一幀就是 `--shot=100x32` 畫出來的，由這條測試對着。
#[test]
fn the_readme_frame_is_a_real_shot() {
    let _lock = README.lock().unwrap_or_else(|e| e.into_inner());
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../README.md");
    let text = std::fs::read_to_string(&path)
        .unwrap()
        .replace("\r\n", "\n");
    let (begin, end) = ("<!-- shot:begin -->\n", "<!-- shot:end -->");
    let a = text.find(begin).expect("README 裏沒有 shot:begin") + begin.len();
    let b = text.find(end).expect("README 裏沒有 shot:end");
    let data = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
    let schemes = yat_core::load::builtin(|n| std::fs::read(data.join(n)).ok()).unwrap();
    let mut app = yat_core::app::App::new(schemes);
    let keys = yat_tui::keys::parse("2jjjjj3lll").unwrap();
    let frame = yat_tui::offscreen::shot(&mut app, &keys, 100, 32, None);
    let want = format!("```text\n{frame}```\n");
    if std::env::var_os("UPDATE_GOLDEN").is_some() {
        std::fs::write(&path, format!("{}{}{}", &text[..a], want, &text[b..])).unwrap();
        return;
    }
    assert_eq!(
        &text[a..b],
        want,
        "README 的那一幀過期了：UPDATE_GOLDEN=1 cargo test -p yat-tui --test readme_keys"
    );
}
