//! 重算六項指標要的輸入：五份字頻、三個按表定義的字集、當量表。
//!
//! 讀法照網站 CLI 的 `node-adapter.ts`：字頻檔存的是絕對頻數，除以總數變成頻率；
//! 繁簡聯合字頻 ＝ 北語與臺標逐字取大（沒有自己的檔）；當量表在 `data` 欄裏。

use std::collections::HashSet;

use serde_json::Value;
use yuhao_metrics_core::charset::CharsetData;
use yuhao_metrics_core::equivalence::EquivTable;
use yuhao_metrics_core::Frequency;

/// 五份字頻的名字，照存檔裏的寫法與順序。
pub const FREQUENCY_NAMES: [&str; 5] = [
    "知乎簡體字頻",
    "北語簡體字頻",
    "臺標繁體字頻",
    "古籍繁體字頻",
    "繁簡聯合字頻",
];

pub struct Inputs {
    /// 與 [`FREQUENCY_NAMES`] 同序。
    pub frequencies: Vec<Frequency>,
    pub charsets: CharsetData,
    pub equiv: EquivTable,
}

impl Inputs {
    pub fn frequency(&self, name: &str) -> &Frequency {
        let i = FREQUENCY_NAMES
            .iter()
            .position(|n| *n == name)
            .expect("字頻名");
        &self.frequencies[i]
    }

    /// GB2312／通用規範／常用國字這三個按表定義的字集。
    pub fn table_charset(&self, name: &str) -> HashSet<String> {
        self.charsets
            .iter()
            .filter(|(_, r)| match name {
                "GB2312" => r.is_gb2312,
                "通用規範" => r.is_tonggui,
                "常用國字" => r.is_guozi,
                _ => false,
            })
            .map(|(c, _)| c.clone())
            .collect()
    }
}

fn parse(bytes: &[u8], name: &str) -> Result<Value, String> {
    serde_json::from_slice(bytes).map_err(|e| format!("{name}：{e}"))
}

/// 頻數 → 頻率。
fn normalize(raw: &Value, name: &str) -> Result<Frequency, String> {
    let map = raw.as_object().ok_or_else(|| format!("{name} 不是物件"))?;
    let total: f64 = map.values().filter_map(Value::as_f64).sum();
    Ok(map
        .iter()
        .filter_map(|(k, v)| Some((k.clone(), v.as_f64()? / total)))
        .collect())
}

/// 從「檔名 → 字節」的來源載入（自帶的就是 `yat_data::file`）。
pub fn load(fetch: impl Fn(&str) -> Option<Vec<u8>>) -> Result<Inputs, String> {
    let read = |name: &str| -> Result<Value, String> {
        let path = format!("assess/{name}");
        let bytes = fetch(&path).ok_or_else(|| format!("缺 {path}"))?;
        parse(&bytes, &path)
    };
    let zhihu = normalize(&read("charAbsoluteFrequencyZhihu.json")?, "知乎")?;
    let sc = normalize(&read("charAbsoluteFrequencySC.json")?, "北語")?;
    let tc = normalize(&read("charAbsoluteFrequencyTC.json")?, "臺標")?;
    let guji = normalize(&read("charAbsoluteFrequencyGuji.json")?, "古籍")?;
    let mut merged = sc.clone();
    for (c, f) in &tc {
        let slot = merged.entry(c.clone()).or_insert(0.0);
        if *slot < *f {
            *slot = *f;
        }
    }
    let charsets: CharsetData = serde_json::from_value(read("charsets.json")?)
        .map_err(|e| format!("charsets.json：{e}"))?;
    let equiv_raw = read("equivTable.json")?;
    let table = equiv_raw.get("data").unwrap_or(&equiv_raw);
    let equiv: EquivTable = table
        .as_object()
        .ok_or("equivTable.json 沒有 data")?
        .iter()
        .filter_map(|(k, v)| Some((k.clone(), v.as_f64()?)))
        .collect();
    Ok(Inputs {
        frequencies: vec![zhihu, sc, tc, guji, merged],
        charsets,
        equiv,
    })
}
