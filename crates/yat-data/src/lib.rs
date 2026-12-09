//! 二進制自帶的方案存檔。
//!
//! 檔名照倉裏 `data/` 底下的相對路徑：`schemes.json`（方案清單）與
//! `schemes/<key>.json`（每個方案一份）。都壓着放，要的時候纔解。

mod built {
    include!(concat!(env!("OUT_DIR"), "/data.rs"));
}

/// 自帶的所有檔名，照清單序。
pub fn names() -> impl Iterator<Item = &'static str> {
    built::FILES.iter().map(|(name, _)| *name)
}

/// `name` 解壓後的字節；沒帶這個檔就是 `None`。
pub fn file(name: &str) -> Option<Vec<u8>> {
    let (_, packed) = built::FILES.iter().find(|(n, _)| *n == name)?;
    zstd::decode_all(*packed).ok()
}

/// 壓縮後一共多少字節。
pub fn packed_size() -> usize {
    built::FILES.iter().map(|(_, b)| b.len()).sum()
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_listed_scheme_unpacks() {
        let list = super::file("schemes.json").expect("清單");
        assert!(!list.is_empty());
        let n = super::names().filter(|n| n.starts_with("schemes/")).count();
        assert_eq!(n, 28);
        for name in super::names() {
            let bytes = super::file(name).unwrap_or_else(|| panic!("{name} 解不開"));
            if name.ends_with(".json") {
                assert_eq!(bytes.first(), Some(&b'{'), "{name}");
            } else {
                assert!(std::str::from_utf8(&bytes).is_ok(), "{name} 不是 UTF-8");
            }
        }
    }
}
