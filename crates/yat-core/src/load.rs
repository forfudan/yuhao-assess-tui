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
                details: None,
                source: Default::default(),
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
        details: None,
        source: Default::default(),
    })
}

/// 碼表檔的副檔名（網站 CLI 認的那幾種）。
pub fn is_code_table(path: &std::path::Path) -> bool {
    path.extension().and_then(|e| e.to_str()).is_some_and(|e| {
        yuhao_metrics_core::table_text::SUPPORTED_EXTENSIONS
            .contains(&e.to_ascii_lowercase().as_str())
    })
}

/// 碼表的方案配置：給了 `--scheme` 就用它，否則找碼表旁邊同名的 `.jsonc`／`.json`。
pub fn config_for(
    table: &std::path::Path,
    given: Option<&std::path::Path>,
) -> Result<serde_json::Value, String> {
    let path = match given {
        Some(p) => p.to_path_buf(),
        None => ["jsonc", "json"]
            .iter()
            .map(|e| table.with_extension(e))
            .find(|p| p.is_file())
            .ok_or_else(|| {
                format!(
                    "{} 沒有方案配置：用 --scheme=配置.jsonc 指定，或在旁邊放一份同名的 .jsonc（--scheme-template 印一份模板）",
                    table.display()
                )
            })?,
    };
    let text = std::fs::read_to_string(&path).map_err(|e| format!("{}：{e}", path.display()))?;
    let v = crate::jsonc::parse(&text).map_err(|e| format!("{}：{e}", path.display()))?;
    if !v.is_object() {
        return Err(format!("{}：方案配置頂層要是 JSON 物件", path.display()));
    }
    Ok(v)
}

/// 現算一個本地碼表，成為「重算」來源的方案。`given` 是 `--scheme` 給的配置；
/// 沒給就找碼表旁邊同名的 `.jsonc`／`.json`。`sampling` 是 `None` 就不算連續當量。
pub fn computed(
    table: &std::path::Path,
    given: Option<&std::path::Path>,
    inputs: &crate::inputs::Inputs,
    sampling: Option<yuhao_metrics_core::continuous::SamplingOptions>,
    progress: &mut dyn FnMut(&str),
) -> Result<Scheme, String> {
    let config = config_for(table, given)?;
    let bytes = std::fs::read(table).map_err(|e| format!("{}：{e}", table.display()))?;
    let stem = table
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    let mut s = from_table(
        &bytes,
        &config,
        &stem,
        &table.display().to_string(),
        inputs,
        sampling,
        progress,
    )
    .map_err(|e| format!("{}：{e}", table.display()))?;
    s.source.config = given.map(std::path::Path::to_path_buf);
    Ok(s)
}

/// 從碼表字節現算一個方案（本地檔或抓下來的）。`stem` 是元數據裏沒有名字時的退路，
/// `origin` 寫進 [`Origin::Computed`]（路徑或網址）。
pub fn from_table(
    bytes: &[u8],
    config: &serde_json::Value,
    stem: &str,
    origin: &str,
    inputs: &crate::inputs::Inputs,
    sampling: Option<yuhao_metrics_core::continuous::SamplingOptions>,
    progress: &mut dyn FnMut(&str),
) -> Result<Scheme, String> {
    let done = crate::compute::assess(bytes, config, inputs, sampling, progress)?;
    let archive = Archive { raw: done.archive };
    let pick = |k: &str| {
        archive
            .meta(k)
            .filter(|n| !n.is_empty())
            .map(str::to_string)
            .unwrap_or(stem.to_string())
    };
    Ok(Scheme {
        key: pick("標識符"),
        name: pick("方案名"),
        group: "重算".into(),
        origin: Origin::Computed(origin.to_string()),
        archive,
        details: Some(std::sync::Arc::new(done.details)),
        source: Default::default(),
    })
}

/// 方案配置模板（同網站 CLI 的 `generateSchemeTemplate`，去掉時間戳）。
pub const SCHEME_TEMPLATE: &str = r#"{
  // 方案元數據
  "元數據": {
    // 方案名稱，如「靈明」
    "方案名": "",
    // 唯一標識符，如「yuhao-ling」
    "標識符": "",
    "作者": "",
    "版本": "1.0.0",
    "官網": "",
    "描述": "",
    // 標籤列表，如 ["形碼", "前綴碼", "四碼限長"]
    "標籤": [],
    "碼表下載鏈接": ""
  },
  // 方案參數
  "方案參數": {
    // 最大編碼長度，如 4 或 5
    "最大碼長": 4,
    // 編碼終止指示符列表，如 ["a", "o", "e", "i", "u", "_"]
    "編碼終止指示符列表": [],
    // 選重鍵：第二重、第三重按什麼鍵（不寫就是 ; 與 '）
    "選重鍵表": { "2": ";", "3": "'" }
  },
  // 碼表元數據
  "碼表元數據": {
    // 碼表列分隔符：製表符、空格、逗號、分號
    "分隔符": "製表符",
    // 碼表第一列的含義：字符、編碼
    "第一列類型": "字符"
  }
}
"#;
