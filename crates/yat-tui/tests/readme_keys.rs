//! README 的鍵表與 `keys::bindings()` 同一份。

#[test]
fn the_readme_key_table_is_generated() {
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
