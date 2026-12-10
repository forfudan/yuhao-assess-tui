//! 方案存檔：網站 `public/schemes/<key>.json` 那一份，只讀。
//!
//! **這裏只讀，永遠不寫。** 存檔存的是全精度浮點，網站的 `pnpm recompute`
//! 拿 `JSON.stringify` 逐字串比對；任何一條回寫的路都會改掉末位、讓存檔倉
//! 無故變動。要匯出得先問作者。
//!
//! 存檔的形狀隨網站演進，所以這裏不把整份反序列化成死結構，而是留着
//! `serde_json::Value`，每一項指標由各自的讀法去取；缺一項就那一項顯示「-」，
//! 不讓整份方案載不進來。

use serde_json::{Map, Value};

/// 一份方案存檔。
#[derive(Debug, Clone)]
pub struct Archive {
    pub raw: Value,
}

/// 方案從哪裏來。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Origin {
    /// 二進制自帶的（網站的內置方案）。
    Builtin,
    /// 使用者在命令行給的方案存檔。
    Local(String),
    /// 使用者給的碼表，這一次現算的（不寫回任何檔）。
    Computed(String),
}

impl Origin {
    /// 檔的路徑；自帶的方案沒有。
    pub fn path(&self) -> Option<&str> {
        match self {
            Origin::Builtin => None,
            Origin::Local(p) | Origin::Computed(p) => Some(p),
        }
    }
}

/// 清單裏的一個方案，連同它的存檔。
#[derive(Debug, Clone)]
pub struct Scheme {
    pub key: String,
    /// 顯示名：清單裏的 `name`，沒有就取存檔 `元數據.方案名`。
    pub name: String,
    /// 清單裏的 `description`（如「宇浩系列」）。
    pub group: String,
    pub origin: Origin,
    pub archive: Archive,
    /// 現算的方案順手算好的詳情：網站那幾個要碼表纔開得了的彈窗（要選重的字、
    /// 最大候選那個編碼上的字）。讀存檔來的方案沒有。
    pub details: Option<std::sync::Arc<crate::compute::Details>>,
    /// 重算要的東西：配置檔在哪、抓過的碼表。
    pub source: Source,
}

/// 一個方案怎麼重算。
#[derive(Debug, Clone, Default)]
pub struct Source {
    /// 現算本地碼表時用的方案配置（`--scheme` 給的那一份）；`None` 就找碼表旁邊同名的，
    /// 再沒有就拿存檔本身當配置。
    pub config: Option<std::path::PathBuf>,
    /// 抓過的碼表，換抽樣參數重算時不必再抓一次。只在記憶體裏。
    pub table: Option<std::sync::Arc<Vec<u8>>>,
    /// 在「方案設置」裏改過參數、還沒重算：重算時用記憶體裏這一份配置，不重讀配置檔。
    pub edited: bool,
}

impl Archive {
    pub fn parse(bytes: &[u8]) -> Result<Archive, String> {
        let raw: Value = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
        if !raw.is_object() {
            return Err("存檔不是一個 JSON 物件".into());
        }
        Ok(Archive { raw })
    }

    pub fn meta(&self, field: &str) -> Option<&str> {
        self.raw.get("元數據")?.get(field)?.as_str()
    }

    pub fn param(&self, field: &str) -> Option<&Value> {
        self.raw.get("方案參數")?.get(field)
    }

    pub fn table_meta(&self, field: &str) -> Option<&Value> {
        self.raw.get("碼表元數據")?.get(field)
    }

    /// `測評結果.<section>`。
    pub fn result(&self, section: &str) -> Option<&Value> {
        self.raw.get("測評結果")?.get(section)
    }

    /// 方案啓用了「選重編碼化」（‡）。
    pub fn selection_encoded(&self) -> bool {
        self.param("選重編碼化")
            .and_then(Value::as_bool)
            .unwrap_or(false)
    }

    /// 方案啓用了「出簡不出全」（†）。
    pub fn short_without_full(&self) -> bool {
        self.param("出簡不出全")
            .and_then(Value::as_bool)
            .unwrap_or(false)
    }

    pub fn hash(&self) -> Option<&str> {
        self.table_meta("哈希值")?.as_str()
    }
}

/// 一個物件裏除掉時間戳之外的鍵，照存檔原序。
///
/// 存檔把 `更新時間`／`計算時間`／`字符數` 這類標量和逐項結果放在同一層。
pub fn entries(section: &Value) -> Vec<(&str, &Value)> {
    let Some(map) = section.as_object() else {
        return Vec::new();
    };
    map.iter()
        .filter(|(_, v)| v.is_object() || v.is_array())
        .map(|(k, v)| (k.as_str(), v))
        .collect()
}

pub fn num(v: Option<&Value>) -> Option<f64> {
    v?.as_f64()
}

pub fn get<'a>(v: &'a Value, path: &[&str]) -> Option<&'a Value> {
    path.iter().try_fold(v, |at, k| at.get(*k))
}

/// 自帶清單（`schemes.json`）裏的一行。
#[derive(Debug, Clone)]
pub struct Listed {
    pub key: String,
    pub name: String,
    pub group: String,
}

/// 讀 `{"schemes":[{"key","name","description","enabled"}…]}`，略過 `enabled: false` 的。
pub fn parse_list(bytes: &[u8]) -> Result<Vec<Listed>, String> {
    let v: Value = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
    let list = v
        .get("schemes")
        .and_then(Value::as_array)
        .ok_or("清單裏沒有 schemes 陣列")?;
    Ok(list
        .iter()
        .filter(|s| s.get("enabled").and_then(Value::as_bool).unwrap_or(true))
        .filter_map(|s| {
            let s: &Map<String, Value> = s.as_object()?;
            Some(Listed {
                key: s.get("key")?.as_str()?.to_string(),
                name: s
                    .get("name")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string(),
                group: s
                    .get("description")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string(),
            })
        })
        .collect())
}
