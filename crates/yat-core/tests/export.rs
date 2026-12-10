//! 匯出的 JSON 與網站匯出的逐字節相同：拿自帶的存檔（網站寫的）讀進來再寫出去比。

#[test]
fn every_builtin_archive_round_trips_byte_for_byte() {
    let dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data/schemes");
    let mut n = 0;
    for entry in std::fs::read_dir(&dir).unwrap() {
        let path = entry.unwrap().path();
        let text = std::fs::read_to_string(&path)
            .unwrap()
            .replace("\r\n", "\n");
        let archive = yat_core::archive::Archive::parse(text.as_bytes()).unwrap();
        let got = yat_core::export::scheme_json(&archive);
        assert_eq!(got.trim_end(), text.trim_end(), "{}", path.display());
        n += 1;
    }
    assert!(n >= 28, "只比了 {n} 份");
}

#[test]
fn cli_output_sorts_keys_and_flattens_like_the_website() {
    let v = serde_json::json!({ "b": { "y": [1, "a"], "x": 1.0 }, "a": "字", "c": null });
    assert_eq!(
        yat_core::export::format_output(&v, false),
        "{\n  \"a\": \"字\",\n  \"b\": {\n    \"x\": 1,\n    \"y\": [\n      1,\n      \"a\"\n    ]\n  },\n  \"c\": null\n}"
    );
    assert_eq!(
        yat_core::export::format_output(&v, true),
        "a\t字\nb.x\t1\nb.y\t[1, \"a\"]\nc\tnull"
    );
}

#[test]
fn file_names_follow_the_website_and_stay_in_the_directory() {
    let a = yat_core::archive::Archive::parse(
        r#"{"元數據":{"標識符":"x/y","方案名":"甲","作者":"","版本":"2"}}"#.as_bytes(),
    )
    .unwrap();
    assert_eq!(yat_core::export::file_name(&a), "x_y-甲-unknown-2.json");
}
