//! 重算要的輸入：五份字頻、字集表、當量表、連續當量的語料。
//!
//! 讀法照網站：字頻檔存的是絕對頻數，按 JSON 鍵序歸一化；繁簡聯合字頻 ＝ 北語與
//! 臺標逐字取大（沒有自己的檔）；當量表在 `data` 欄裏。**字頻要保序**：簡碼效率
//! 與連續當量的簡碼排名，同收益時照字頻檔的鍵序。

use std::collections::HashSet;

use serde_json::Value;
use yuhao_metrics_core::charset::CharsetData;
use yuhao_metrics_core::continuous::Corpus;
use yuhao_metrics_core::equivalence::EquivTable;
use yuhao_metrics_core::{Frequency, OrderedFrequency};

/// 五份字頻的名字，照存檔裏的寫法與順序。
pub const FREQUENCY_NAMES: [&str; 5] = [
    "知乎簡體字頻",
    "北語簡體字頻",
    "臺標繁體字頻",
    "古籍繁體字頻",
    "繁簡聯合字頻",
];

pub struct Inputs {
    /// 與 [`FREQUENCY_NAMES`] 同序，保 JSON 鍵序。
    pub ordered: Vec<OrderedFrequency>,
    /// 同上，查表用的那一份。
    pub frequencies: Vec<Frequency>,
    pub charsets: CharsetData,
    pub equiv: EquivTable,
    /// 清洗過的語料（只留漢字與「，。」）。
    pub corpus: Corpus,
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

/// 從「檔名 → 字節」的來源載入（自帶的就是 `yat_data::file`）。
pub fn load(fetch: impl Fn(&str) -> Option<Vec<u8>>) -> Result<Inputs, String> {
    let bytes = |name: &str| -> Result<Vec<u8>, String> {
        let path = format!("assess/{name}");
        fetch(&path).ok_or_else(|| format!("缺 {path}"))
    };
    let freq = |name: &str| -> Result<OrderedFrequency, String> {
        let f: OrderedFrequency =
            serde_json::from_slice(&bytes(name)?).map_err(|e| format!("{name}：{e}"))?;
        Ok(f.normalized())
    };
    let zhihu = freq("charAbsoluteFrequencyZhihu.json")?;
    let sc = freq("charAbsoluteFrequencySC.json")?;
    let tc = freq("charAbsoluteFrequencyTC.json")?;
    let guji = freq("charAbsoluteFrequencyGuji.json")?;
    let merged = OrderedFrequency::merge_max(&sc, &tc);
    let ordered = vec![zhihu, sc, tc, guji, merged];
    let frequencies = ordered.iter().map(OrderedFrequency::to_frequency).collect();
    let charsets: CharsetData = serde_json::from_slice(&bytes("charsets.json")?)
        .map_err(|e| format!("charsets.json：{e}"))?;
    let equiv_raw: Value = serde_json::from_slice(&bytes("equivTable.json")?)
        .map_err(|e| format!("equivTable.json：{e}"))?;
    let equiv: EquivTable =
        serde_json::from_value(equiv_raw.get("data").cloned().unwrap_or(equiv_raw))
            .map_err(|e| format!("equivTable.json：{e}"))?;
    let text =
        String::from_utf8(bytes("literature.txt")?).map_err(|e| format!("literature.txt：{e}"))?;
    Ok(Inputs {
        ordered,
        frequencies,
        charsets,
        equiv,
        corpus: Corpus::from_raw(&text),
    })
}
