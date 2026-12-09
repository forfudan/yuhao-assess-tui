//! 把方案載進來：自帶的存檔，加上使用者給的檔。

use crate::archive::{parse_list, Archive, Origin, Scheme};

/// 從一個「檔名 → 字節」的來源載出自帶的方案清單，照清單序。
///
/// `fetch("schemes.json")` 是清單，`fetch("schemes/<key>.json")` 是每一份。
/// 清單裏有而存檔讀不出來，是構建壞了，直接報錯。
pub fn builtin(fetch: impl Fn(&str) -> Option<Vec<u8>>) -> Result<Vec<Scheme>, String> {
    let list = fetch("schemes.json").ok_or("沒有方案清單 schemes.json")?;
    let listed = parse_list(&list)?;
    listed
        .into_iter()
        .map(|l| {
            let name = format!("schemes/{}.json", l.key);
            let bytes = fetch(&name).ok_or_else(|| format!("清單裏有 {}，存檔不在", l.key))?;
            let archive = Archive::parse(&bytes).map_err(|e| format!("{name}：{e}"))?;
            let display = match l.name.is_empty() {
                true => archive.meta("方案名").unwrap_or(&l.key).to_string(),
                false => l.name,
            };
            Ok(Scheme {
                key: l.key,
                name: display,
                group: l.group,
                origin: Origin::Builtin,
                archive,
            })
        })
        .collect()
}

/// 使用者在命令行給的一份方案 JSON（網站「匯出方案」得到的那種）。
pub fn local(path: &std::path::Path) -> Result<Scheme, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("{}：{e}", path.display()))?;
    let archive = Archive::parse(&bytes).map_err(|e| format!("{}：{e}", path.display()))?;
    let stem = path
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    let key = archive
        .meta("標識符")
        .map(str::to_string)
        .unwrap_or(stem.clone());
    let name = archive.meta("方案名").map(str::to_string).unwrap_or(stem);
    Ok(Scheme {
        key,
        name,
        group: "本地".into(),
        origin: Origin::Local(path.display().to_string()),
        archive,
    })
}
