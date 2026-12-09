//! 把倉裏 `data/` 底下的方案存檔與重算用的輸入壓進二進制。
//!
//! **清單就是 `data/schemes.json`**（網站的 `builtin-schemes.json` 原樣抄來），
//! 每一個 `key` 對應 `data/schemes/<key>.json`。清單裏有而檔不在，構建失敗——
//! 一個靜靜少了一個方案的包比沒有包更糟。
//!
//! 每個檔 zstd level 19 單獨壓，生成 `OUT_DIR/data.rs` 的 `include_bytes!` 表。
//! 壓好的檔放在 `OUT_DIR`，cargo 只在 `data/` 變了纔重跑這一支。

use std::path::{Path, PathBuf};

fn main() {
    let manifest = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
    let data = manifest.join("../../data");
    let out = PathBuf::from(std::env::var("OUT_DIR").expect("OUT_DIR"));
    println!("cargo:rerun-if-changed={}", data.display());

    let list = data.join("schemes.json");
    let text =
        std::fs::read_to_string(&list).unwrap_or_else(|e| panic!("讀不了 {}：{e}", list.display()));
    let keys = keys_of(&text);
    assert!(!keys.is_empty(), "{} 裏一個方案都沒有", list.display());

    let mut files: Vec<(String, PathBuf)> = vec![("schemes.json".into(), list.clone())];
    for key in &keys {
        let path = data.join("schemes").join(format!("{key}.json"));
        assert!(path.is_file(), "清單裏有 {key}，可 {} 不在", path.display());
        files.push((format!("schemes/{key}.json"), path));
    }

    // 重算用的輸入：字頻、字集、當量表。清單寫死，少一個就構建失敗。
    for name in ASSESS {
        let path = data.join("assess").join(name);
        assert!(path.is_file(), "{} 不在", path.display());
        files.push((format!("assess/{name}"), path));
    }

    let mut body = String::from("pub static FILES: &[(&str, &[u8])] = &[\n");
    for (name, path) in &files {
        let packed = pack(path, &out, name);
        body.push_str(&format!(
            "    ({name:?}, include_bytes!({:?})),\n",
            packed.display().to_string()
        ));
    }
    body.push_str("];\n");
    std::fs::write(out.join("data.rs"), body).expect("寫 data.rs");
}

/// 重算要的輸入（網站 `public/data`、`public/settings`、`public/texts` 原樣照抄）：
/// 字頻、字集、當量表，與連續當量的語料。
const ASSESS: &[&str] = &[
    "charAbsoluteFrequencySC.json",
    "charAbsoluteFrequencyTC.json",
    "charAbsoluteFrequencyZhihu.json",
    "charAbsoluteFrequencyGuji.json",
    "charsets.json",
    "equivTable.json",
    "literature.txt",
];

/// `{"schemes":[{"key":"…"}, …]}` 裏的每個 `key`，照原序。
///
/// 不為這一件事拉 serde_json 進 build script：那個檔的形狀固定，`"key"` 只在這裏出現。
fn keys_of(text: &str) -> Vec<String> {
    let mut keys = Vec::new();
    let mut rest = text;
    while let Some(at) = rest.find("\"key\"") {
        rest = &rest[at + 5..];
        let open = rest.find('"').expect("key 後面沒有值");
        let value = &rest[open + 1..];
        let close = value.find('"').expect("key 的值沒有收尾");
        keys.push(value[..close].to_string());
        rest = &value[close + 1..];
    }
    keys
}

fn pack(path: &Path, out: &Path, name: &str) -> PathBuf {
    let raw = std::fs::read(path).unwrap_or_else(|e| panic!("讀不了 {}：{e}", path.display()));
    let packed = zstd::encode_all(raw.as_slice(), 19).expect("zstd");
    let to = out.join(format!("{}.zst", name.replace('/', "__")));
    std::fs::write(&to, packed).expect("寫壓縮檔");
    to
}
