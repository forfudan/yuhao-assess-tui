//! 從使用者的碼表現算一份存檔：網站的六項測評 ＋ 連續文本當量。
//!
//! 算法全在 `yuhao-metrics-core`，這裏只把它們接成網站 `pnpm recompute` 那條路
//! （`scripts/recompute-schemes.mts` ＋ `src/cli/analyzer.ts`），結果排成存檔的形狀，
//! 交給原有的視圖。**只在記憶體裏，不寫回任何檔。**
//!
//! 庫與網站的 `cjkBlocks.json` 都是 Unicode 18（擴展 D 止於 U+2B81E 𫠞）。自帶的存檔
//! 卻還是按 17 算的，所以現算與存檔相比，「到CJK擴D」起的理論字符數多一；碼表裏真有 𫠞
//! 的（如天碼）連實際字符數、重碼字數、總字符數也多一。存檔按 18 重算之後這個差就沒了。

use std::collections::{HashMap, HashSet};

use serde_json::{json, Map, Value};
use yuhao_metrics_core::charset::CumulativeCharset;
use yuhao_metrics_core::continuous::{
    continuous_equivalent, short_code_tier_equivalents, SamplingOptions,
};
use yuhao_metrics_core::duplicate::{
    dynamic_selection, dynamic_selection_from_selection_keys, maximum_candidates,
    static_duplicates, CandidateOrder,
};
use yuhao_metrics_core::equivalence::{
    short_table_up_to, weighted_equivalent, Aggregation, CodeNormalization, SelectionKeys,
    UnknownPair,
};
use yuhao_metrics_core::ergonomics::key_counts;
use yuhao_metrics_core::short_code::{short_code_efficiency_by_rank, SITE_N_VALUES};
use yuhao_metrics_core::table_text::{
    decode_table_bytes, derive_tables, parse_code_table, DeriveOptions, FirstColumn, ParseOptions,
    Separator,
};
use yuhao_metrics_core::CodeTable;

use crate::inputs::{Inputs, FREQUENCY_NAMES};

/// 方案配置裏算法要讀的那幾項。配置與存檔同形（少 `測評結果`）。
pub struct Params {
    pub max_code_length: usize,
    /// 配置裏沒寫分隔符：先試製表符（網站 CLI 的缺省），解析不出字再試空格
    /// （`recompute-schemes.mts` 的缺省）。
    pub separator_given: bool,
    pub terminators: Vec<String>,
    pub selection_keys: SelectionKeys,
    pub separator: Separator,
    pub first_column: FirstColumn,
}

impl Params {
    pub fn from_config(config: &Value) -> Result<Params, String> {
        let p = &config["方案參數"];
        let m = &config["碼表元數據"];
        Ok(Params {
            max_code_length: max_code_length(&p["最大碼長"])?,
            separator_given: m["分隔符"].is_string(),
            terminators: p["編碼終止指示符列表"]
                .as_array()
                .map(|a| {
                    a.iter()
                        .filter_map(|v| v.as_str().map(String::from))
                        .collect()
                })
                .unwrap_or_default(),
            // 沒寫就是網站的默認：二重 `;`、三重 `'`。
            selection_keys: match p["選重鍵表"].as_object() {
                Some(o) => o
                    .iter()
                    .filter_map(|(k, v)| Some((k.clone(), v.as_str()?.to_string())))
                    .collect(),
                None => [("2", ";"), ("3", "'")]
                    .into_iter()
                    .map(|(k, v)| (k.to_string(), v.to_string()))
                    .collect(),
            },
            // 網站 CLI 缺省是製表符與「字符」。
            separator: Separator::from_ts_name(m["分隔符"].as_str().unwrap_or("製表符")),
            first_column: FirstColumn::from_ts_name(m["第一列類型"].as_str().unwrap_or("字符")),
        })
    }
}

/// `最大碼長`：整數，或寫成字串的整數（網站那邊 JS 會把 `"4"` 當 4）。沒寫是 0，
/// 派生表那一步再按 4 算，同網站。
fn max_code_length(v: &Value) -> Result<usize, String> {
    let n = match v {
        Value::Null => return Ok(0),
        Value::Number(n) => n.as_f64(),
        Value::String(s) => s.trim().parse::<f64>().ok(),
        _ => None,
    };
    match n {
        Some(x) if x.is_finite() && x >= 0.0 && x.fract() == 0.0 && x <= 64.0 => Ok(x as usize),
        _ => Err(format!("方案參數.最大碼長 要是 0 到 64 的整數，不認 {v}")),
    }
}

/// 碼表的 SHA-256：解析出的每一行 `字\t碼` 照行序以換行接起來（網站 `計算碼表哈希`）。
fn table_hash(raw: &yuhao_metrics_core::table_text::RawTable) -> String {
    use sha2::{Digest, Sha256};
    let mut h = Sha256::new();
    for (i, e) in raw.entries.iter().enumerate() {
        if i > 0 {
            h.update(b"\n");
        }
        h.update(e.character.as_bytes());
        h.update(b"\t");
        h.update(e.code.as_bytes());
    }
    h.finalize().iter().map(|b| format!("{b:02x}")).collect()
}

/// 按配置解析碼表；配置沒寫分隔符時製表符解析不出字就換空格。
fn parse_raw(
    table: &[u8],
    config: &Value,
) -> Result<(Params, yuhao_metrics_core::table_text::RawTable), String> {
    let mut params = Params::from_config(config)?;
    let text = decode_table_bytes(table);
    let parse = |separator| {
        parse_code_table(
            &text,
            &ParseOptions {
                separator,
                first_column: params.first_column,
            },
        )
    };
    let raw = match parse(params.separator) {
        Err(_) if !params.separator_given => {
            params.separator = Separator::Space;
            parse(Separator::Space)
        }
        r => r,
    }
    .map_err(|e| format!("碼表解析不出字：{e}（分隔符或第一列類型可能不對）"))?;
    Ok((params, raw))
}

/// 只解析、算哈希（與存檔的 `碼表元數據.哈希值` 比，看是不是同一張碼表）。
pub fn table_hash_of(table: &[u8], config: &Value) -> Result<String, String> {
    parse_raw(table, config).map(|(_, raw)| table_hash(&raw))
}

/// 現算的結果：一份存檔（配置原樣保留，加上 `測評結果`），連同存檔裏放不下的詳情。
pub struct Assessed {
    pub archive: Value,
    pub details: Details,
}

/// 一個要選重的字（網站動態選重頁「重碼詳情」的一行）。
#[derive(Debug, Clone, PartialEq)]
pub struct Selection {
    pub character: String,
    pub code: String,
    pub frequency: f64,
    /// 這個編碼上的全部字與各自的字頻，按候選次序（頻率降序或碼表原序）。
    pub candidates: Vec<(String, f64)>,
}

/// 碼表裏一個字的五樣編碼（網站「碼表解析」頁的預覽表）。
#[derive(Debug, Clone, PartialEq)]
pub struct Entry {
    pub character: String,
    pub full: String,
    pub short: String,
    pub full_with_selection: String,
    pub short_with_selection: String,
}

/// 簡碼效率排名裏的一個字：簡碼、全碼（都帶選重）與加權節約碼長。
#[derive(Debug, Clone, PartialEq)]
pub struct ShortRank {
    pub character: String,
    pub short: String,
    pub full: String,
    /// 字頻 ×（全碼長 − 簡碼長）；網站顯示成負數。
    pub saved: f64,
}

#[derive(Debug, Clone, Default)]
pub struct Details {
    /// `[字頻][0 全碼，1 出簡][0 頻率降序，1 原始碼表]`，字頻同 [`FREQUENCY_NAMES`] 的次序。
    /// 每一張都是全部要選重的字，字頻降序（網站動態選重頁點數值的那一張）。
    pub selections: Vec<[[Vec<Selection>; 2]; 2]>,
    /// 全碼表上每個編碼（取首碼）與它上面的字，碼表次序（網站候選個數頁點編碼看到的）。
    pub by_code: HashMap<String, Vec<String>>,
    /// `[字頻][全碼，一級簡碼，二級簡碼，全部簡碼]` 的當量分佈：1.0 到 2.1，每 0.1 一檔，
    /// 當量降序（網站速度當量頁點數值看到的那一張）。
    pub equivalence: Vec<[Vec<yuhao_metrics_core::equivalence::EquivBucket>; 4]>,
    /// `[字頻]` 的當量例字：按加權當量差的絕對值降序，全部。
    pub examples: Vec<Vec<Example>>,
    /// `[字頻]` 簡碼效率排名的字，與存檔裏的 `完整字符字符串` 同序。
    pub short_ranks: Vec<Vec<ShortRank>>,
    /// 碼表裏的每個字，全碼表次序。
    pub entries: Vec<Entry>,
    /// 碼表原檔裏沒收的行（詞語、符號、擴展區以外的字）有幾行：測評只用單個漢字。
    pub skipped_lines: usize,
    /// `[全碼，簡碼]` 加選重鍵表裏每一個編碼的平均長度（網站鍵位熱力模擬標點用）。
    pub average_code_length: [f64; 2],
    /// 選重鍵同時又是編碼用鍵的那幾個（網站首頁的「選重鍵衝突」）。
    pub selection_key_conflicts: Vec<String>,
    /// 碼表原檔的每一行（解碼後；網站碼表解析頁的「文件預覽」）。
    pub source_lines: Vec<String>,
    /// 解析出的字數與碼長分佈（網站「碼表解析」頁那幾個數）：`[0 全碼，1 簡碼]` 各一張
    /// （碼長, 字數），碼長從小到大。
    pub parsed_chars: usize,
    pub code_lengths: [Vec<(usize, usize)>; 2],
}

impl Details {
    /// 「到CJK擴J」一行（或任一行）的編碼列表上的字：網站點編碼看到的那一份。
    pub fn chars_on(&self, code: &str) -> &[String] {
        self.by_code.get(code).map(Vec::as_slice).unwrap_or(&[])
    }
}

/// 一個當量例字（網站速度當量頁點字頻來源看到的那一行）。
#[derive(Debug, Clone, PartialEq)]
pub struct Example {
    pub character: String,
    pub full: String,
    pub short: String,
    pub full_equivalent: f64,
    pub short_equivalent: f64,
    pub frequency: f64,
    /// （簡碼當量 − 全碼當量）× 字頻。
    pub weighted_difference: f64,
}

/// `sampling`：連續當量的窗口長度、抽樣次數與種子（網站缺省 100 字、20 000 次、20260801）；
/// `None` 不算連續當量（存檔裏已經有了的時候）。
pub fn assess(
    table: &[u8],
    config: &Value,
    inputs: &Inputs,
    sampling: Option<SamplingOptions>,
    progress: &mut dyn FnMut(&str),
) -> Result<Assessed, String> {
    let (params, raw) = parse_raw(table, config)?;
    let t = derive_tables(
        &raw,
        &DeriveOptions {
            max_code_length: params.max_code_length,
            terminators: params.terminators.clone(),
        },
    );
    if t.full.is_empty() {
        return Err("碼表解析出 0 個字符（編碼或分隔符設置可能不對）".into());
    }
    let now = crate::time::now_iso();
    let mut results = Map::new();

    progress("靜態重碼分析");
    let keys = |c: &CodeTable| -> Vec<String> { c.iter().map(|e| e.character.clone()).collect() };
    let (full_keys, short_keys) = (keys(&t.full), keys(&t.short));
    let mut stat = Map::new();
    for cs in CumulativeCharset::ALL {
        let set = |ks: &[String]| -> HashSet<String> {
            cs.filter(ks.iter().map(String::as_str), Some(&inputs.charsets))
                .into_iter()
                .map(String::from)
                .collect()
        };
        let full = static_duplicates(&t.full, Some(&set(&full_keys)));
        let short = static_duplicates(&t.short, Some(&set(&short_keys)));
        let theoretical = cs.theoretical_size(Some(&inputs.charsets));
        let cover = if theoretical > 0 {
            full.total_chars as f64 / theoretical as f64
        } else {
            0.0
        };
        stat.insert(
            cs.name().into(),
            json!({
                "全碼重碼組數": full.duplicate_groups,
                "簡碼重碼組數": short.duplicate_groups,
                "全碼重碼字數": full.duplicate_count,
                "簡碼重碼字數": short.duplicate_count,
                "實際字符數": full.total_chars,
                "理論字符數": theoretical,
                "字集覆蓋率": cover,
            }),
        );
    }
    stat.insert("更新時間".into(), json!(now));
    results.insert("靜態重碼分析".into(), Value::Object(stat));

    progress("動態選重分析");
    let mut dynamic = Map::new();
    for (name, f) in FREQUENCY_NAMES.iter().zip(&inputs.frequencies) {
        let prefix = name.trim_end_matches("字頻");
        dynamic.insert(
            format!("{prefix}動態選重率"),
            json!({
                "全碼": dynamic_selection(&t.full, f, CandidateOrder::ByFrequency).rate,
                "簡碼": dynamic_selection(&t.short, f, CandidateOrder::ByFrequency).rate,
            }),
        );
        dynamic.insert(
            format!("{prefix}動態選重率原序"),
            json!({
                "全碼": dynamic_selection_from_selection_keys(&t.full_with_selection, f).rate,
                "簡碼": dynamic_selection_from_selection_keys(&t.short_with_selection, f).rate,
            }),
        );
    }
    dynamic.insert("更新時間".into(), json!(now));
    results.insert("動態選重分析".into(), Value::Object(dynamic));

    progress("候選個數分析");
    let mut candidates = Map::new();
    for cs in CumulativeCharset::ALL {
        let m = maximum_candidates(&t.full, |c| cs.contains(c, Some(&inputs.charsets)));
        candidates.insert(
            cs.name().into(),
            json!({ "最大候選個數": m.max_candidates, "編碼列表": m.codes }),
        );
    }
    candidates.insert("字符數".into(), json!(t.full.len()));
    candidates.insert("更新時間".into(), json!(now));
    results.insert("候選個數分析".into(), Value::Object(candidates));

    progress("速度當量分析");
    let normalization = CodeNormalization::with_selection_keys(params.selection_keys.clone());
    // 一級、二級簡碼表：CLI 交的確認鍵是空的（見 `cli/analyses/speed-equivalent.ts`）。
    let first = short_table_up_to(&t.short_with_selection, &t.full_with_selection, 2, &[]);
    let second = short_table_up_to(&t.short_with_selection, &t.full_with_selection, 3, &[]);
    let mut speed = Map::new();
    for (name, f) in FREQUENCY_NAMES.iter().zip(&inputs.frequencies) {
        for (suffix, table) in [
            ("全碼速度當量", &t.full_with_selection),
            ("一級簡碼速度當量", &first),
            ("二級簡碼速度當量", &second),
            ("全部簡碼速度當量", &t.short_with_selection),
        ] {
            let v = weighted_equivalent(
                table,
                f,
                &inputs.equiv,
                Aggregation::PerPair,
                &normalization,
                UnknownPair::Skip,
            );
            speed.insert(format!("{name}{suffix}"), json!(v));
        }
    }
    speed.insert("更新時間".into(), json!(now));
    results.insert("速度當量分析".into(), Value::Object(speed));

    progress("簡碼效率分析");
    let mut efficiency = Map::new();
    let mut ranked = Vec::new();
    for (name, f) in FREQUENCY_NAMES.iter().zip(&inputs.ordered) {
        let r = short_code_efficiency_by_rank(
            f,
            &t.short_with_selection,
            &t.full_with_selection,
            params.max_code_length,
            &SITE_N_VALUES,
        );
        let points: Vec<Value> = r
            .points
            .iter()
            .map(|p| json!({ "最有效率的簡碼個數": p.n, "字頻加權碼長": p.weighted_code_length }))
            .collect();
        efficiency.insert(
            format!("{name}下之簡碼效率"),
            json!({ "完整字符字符串": r.ranked_characters, "N值結果": points }),
        );
        ranked.push(r.ranked_characters);
    }
    efficiency.insert("計算時間".into(), json!(crate::time::now_millis()));
    results.insert("簡碼效率分析".into(), Value::Object(efficiency));

    progress("鍵位熱力");
    let counts = |c: &CodeTable| -> HashMap<String, f64> {
        key_counts(c, inputs.frequency("北語簡體字頻"), &normalization)
    };
    results.insert(
        "鍵位熱力".into(),
        json!({
            "全碼": counts(&t.full_with_selection),
            "簡碼": counts(&t.short_with_selection),
            "更新時間": now,
        }),
    );

    if let Some(sampling) = sampling {
        progress("連續文本當量");
        results.insert(
            "連續文本當量".into(),
            continuous(&t, &params, inputs, sampling, &now)?,
        );
    }

    // 碼表元數據換成這一張碼表的（配置若是從舊存檔來的，哈希與時間都是那一張的）。
    let mut archive = config.clone();
    if !archive.is_object() {
        archive = json!({});
    }
    let separator_name = match params.separator {
        Separator::Space => "空格",
        Separator::Tab => "製表符",
        Separator::Comma => "逗號",
        Separator::Semicolon => "分號",
    };
    let first_column_name = match params.first_column {
        FirstColumn::Character => "字符",
        FirstColumn::Code => "編碼",
    };
    archive["碼表元數據"] = json!({
        "分隔符": separator_name,
        "第一列類型": first_column_name,
        "哈希值": table_hash(&raw),
        "總字符數": t.full.len(),
    });
    if !archive["元數據"].is_object() {
        archive["元數據"] = json!({});
    }
    archive["元數據"]["更新時間"] = json!(now);
    archive["測評結果"] = Value::Object(results);
    progress("詳情");
    let mut details = details(&t, &params, inputs, &ranked);
    details.source_lines = decode_table_bytes(table)
        .lines()
        .map(str::to_string)
        .collect();
    // 解析器只收單個漢字：空行、註釋以外的行，減去收下的，就是沒收的。
    let content = details
        .source_lines
        .iter()
        .map(|l| l.trim_start_matches('\u{feff}').trim())
        .filter(|l| !l.is_empty() && !l.starts_with('#') && !l.starts_with("//"))
        .count();
    details.skipped_lines = content.saturating_sub(raw.entries.len());
    Ok(Assessed { archive, details })
}

fn details(
    t: &yuhao_metrics_core::table_text::DerivedTables,
    params: &Params,
    inputs: &Inputs,
    ranked: &[String],
) -> Details {
    use yuhao_metrics_core::duplicate::non_first_duplicates;
    let pick = |table: &CodeTable, f: &yuhao_metrics_core::Frequency, order| -> Vec<Selection> {
        let freq = |c: &str| f.get(c).copied().filter(|x| x.is_finite()).unwrap_or(0.0);
        non_first_duplicates(table, f, order)
            .into_iter()
            .map(|d| Selection {
                candidates: d
                    .candidates
                    .into_iter()
                    .map(|c| {
                        let x = freq(&c);
                        (c, x)
                    })
                    .collect(),
                character: d.character,
                code: d.code,
                frequency: d.frequency,
            })
            .collect()
    };
    let selections = inputs
        .frequencies
        .iter()
        .map(|f| {
            let both = |table: &CodeTable| {
                [
                    pick(table, f, CandidateOrder::ByFrequency),
                    pick(table, f, CandidateOrder::AsListed),
                ]
            };
            [both(&t.full), both(&t.short)]
        })
        .collect();
    let selection_keys = &params.selection_keys;
    let normalization = CodeNormalization::with_selection_keys(selection_keys.clone());
    // 一級、二級簡碼表：同速度當量那一步（確認鍵是空的）。
    let first = short_table_up_to(&t.short_with_selection, &t.full_with_selection, 2, &[]);
    let second = short_table_up_to(&t.short_with_selection, &t.full_with_selection, 3, &[]);
    let equivalence = inputs
        .frequencies
        .iter()
        .map(|f| {
            let dist = |table: &CodeTable| {
                let pairs =
                    yuhao_metrics_core::equivalence::pair_frequencies(table, f, &normalization);
                yuhao_metrics_core::equivalence::equivalent_distribution(
                    &pairs,
                    &inputs.equiv,
                    (1.0, 2.1),
                    0.1,
                )
            };
            [
                dist(&t.full_with_selection),
                dist(&first),
                dist(&second),
                dist(&t.short_with_selection),
            ]
        })
        .collect();
    let examples = inputs
        .frequencies
        .iter()
        .map(|f| examples(t, f, selection_keys, &inputs.equiv))
        .collect();
    let mut by_code: HashMap<String, Vec<String>> = HashMap::new();
    for e in t.full.iter() {
        if let Some(code) = e.codes.first() {
            by_code
                .entry(code.clone())
                .or_default()
                .push(e.character.clone());
        }
    }
    let lengths = |table: &CodeTable| {
        let mut count: std::collections::BTreeMap<usize, usize> = Default::default();
        for e in table.iter() {
            if let Some(code) = e.codes.first() {
                *count.entry(code.chars().count()).or_default() += 1;
            }
        }
        count.into_iter().collect::<Vec<_>>()
    };
    // 網站取簡碼加選重鍵表裏最短的、全碼加選重鍵表裏最長的（等長取先出現的）。
    let shortest = |table: &CodeTable, c: &str| -> String {
        table
            .get(c)
            .and_then(|e| {
                e.codes
                    .iter()
                    .reduce(|a, b| if a.len() <= b.len() { a } else { b })
            })
            .cloned()
            .unwrap_or_default()
    };
    let longest = |table: &CodeTable, c: &str| -> String {
        table
            .get(c)
            .and_then(|e| {
                e.codes
                    .iter()
                    .reduce(|a, b| if a.len() >= b.len() { a } else { b })
            })
            .cloned()
            .unwrap_or_default()
    };
    let short_ranks = ranked
        .iter()
        .zip(&inputs.frequencies)
        .map(|(chars, f)| {
            chars
                .chars()
                .map(|ch| {
                    let c = ch.to_string();
                    let short = shortest(&t.short_with_selection, &c);
                    let full = longest(&t.full_with_selection, &c);
                    let freq = f.get(&c).copied().filter(|x| x.is_finite()).unwrap_or(0.0);
                    // 網站用 JS 的 `.length`（UTF-16 碼元）；編碼都是 ASCII，同字數。
                    let saved = match short.is_empty() || full.is_empty() {
                        true => 0.0,
                        false => {
                            freq * (full.encode_utf16().count() as f64
                                - short.encode_utf16().count() as f64)
                        }
                    };
                    ShortRank {
                        character: c,
                        short,
                        full,
                        saved,
                    }
                })
                .collect()
        })
        .collect();
    let first_code = |table: &CodeTable, c: &str| -> String {
        table
            .get(c)
            .and_then(|e| e.codes.first().cloned())
            .unwrap_or_default()
    };
    let entries: Vec<Entry> = t
        .full
        .iter()
        .map(|e| Entry {
            character: e.character.clone(),
            full: e.codes.first().cloned().unwrap_or_default(),
            short: first_code(&t.short, &e.character),
            full_with_selection: first_code(&t.full_with_selection, &e.character),
            short_with_selection: first_code(&t.short_with_selection, &e.character),
        })
        .collect();
    let average = |table: &CodeTable| {
        let (mut sum, mut n) = (0usize, 0usize);
        for e in table.iter() {
            for code in e.codes.iter().filter(|c| !c.is_empty()) {
                sum += code.encode_utf16().count();
                n += 1;
            }
        }
        if n > 0 {
            sum as f64 / n as f64
        } else {
            crate::views::FALLBACK_CODE_LENGTH
        }
    };
    // 編碼用鍵：去掉末尾的選重數字與補位的 `_`（網站 `選重鍵衝突列表`）。
    let mut used: HashSet<char> = HashSet::new();
    for e in t.full_with_selection.iter() {
        if let Some(code) = e.codes.first() {
            used.extend(
                code.trim_end_matches(|c: char| c.is_ascii_digit())
                    .chars()
                    .filter(|&c| c != '_'),
            );
        }
    }
    let mut selection_key_conflicts: Vec<String> = Vec::new();
    // JS 物件的整數鍵按數值序：二重、三重……
    let mut ordered: Vec<(&String, &String)> = selection_keys.iter().collect();
    ordered.sort_by_key(|(k, _)| (k.parse::<u64>().unwrap_or(u64::MAX), (*k).clone()));
    for (_, k) in ordered {
        let mut cs = k.chars();
        if let (Some(c), None) = (cs.next(), cs.next()) {
            if used.contains(&c) && !selection_key_conflicts.contains(k) {
                selection_key_conflicts.push(k.clone());
            }
        }
    }
    Details {
        selections,
        by_code,
        equivalence,
        examples,
        short_ranks,
        entries,
        skipped_lines: 0,
        average_code_length: [
            average(&t.full_with_selection),
            average(&t.short_with_selection),
        ],
        selection_key_conflicts,
        source_lines: Vec::new(),
        parsed_chars: t.full.len(),
        code_lengths: [lengths(&t.full), lengths(&t.short)],
    }
}

/// 一個碼的平均碼對當量，查不到的碼對不計（網站速度當量頁 `顯示當量例字`）。
fn mean_pair_equivalent(code: &str, equiv: &yuhao_metrics_core::equivalence::EquivTable) -> f64 {
    let chars: Vec<char> = code.chars().collect();
    let (mut sum, mut n) = (0.0, 0usize);
    for w in chars.windows(2) {
        let pair: String = w.iter().collect();
        if let Some(v) = equiv.get(&pair) {
            sum += v;
            n += 1;
        }
    }
    if n > 0 {
        sum / n as f64
    } else {
        0.0
    }
}

fn examples(
    t: &yuhao_metrics_core::table_text::DerivedTables,
    f: &yuhao_metrics_core::Frequency,
    keys: &SelectionKeys,
    equiv: &yuhao_metrics_core::equivalence::EquivTable,
) -> Vec<Example> {
    use yuhao_metrics_core::equivalence::replace_selection_key;
    let mut out: Vec<Example> = t
        .full_with_selection
        .iter()
        .filter_map(|e| {
            let freq = f.get(&e.character).copied().filter(|x| *x > 0.0)?;
            let full = replace_selection_key(e.codes.first()?, keys);
            let short = replace_selection_key(
                t.short_with_selection.get(&e.character)?.codes.first()?,
                keys,
            );
            let (fe, se) = (
                mean_pair_equivalent(&full, equiv),
                mean_pair_equivalent(&short, equiv),
            );
            Some(Example {
                character: e.character.clone(),
                full,
                short,
                full_equivalent: fe,
                short_equivalent: se,
                frequency: freq,
                weighted_difference: (se - fe) * freq,
            })
        })
        .collect();
    out.sort_by(|a, b| {
        b.weighted_difference
            .abs()
            .total_cmp(&a.weighted_difference.abs())
    });
    out
}

/// 每個字取第一個碼（網站 `構建字符按鍵映射` 取 `碼表.get(字)?.[0]`）。
fn first_codes(c: &CodeTable) -> HashMap<String, String> {
    c.iter()
        .filter_map(|e| Some((e.character.clone(), e.codes.first()?.clone())))
        .collect()
}

fn continuous(
    t: &yuhao_metrics_core::table_text::DerivedTables,
    params: &Params,
    inputs: &Inputs,
    options: SamplingOptions,
    now: &str,
) -> Result<Value, String> {
    // 每一次都從同一個種子起（網站也是），所以各口徑抽到的是同一批窗口。
    let full = first_codes(&t.full_with_selection);
    let short = first_codes(&t.short_with_selection);
    let run = |codes: &HashMap<String, String>| {
        continuous_equivalent(
            &inputs.corpus,
            codes,
            &inputs.equiv,
            &params.selection_keys,
            &options,
        )
        .map_err(|e| format!("連續文本當量：{e}"))
        .and_then(|s| serde_json::to_value(s).map_err(|e| e.to_string()))
    };
    // 五份字頻各自獨立、各從同一個種子起，分線程算，結果與順序算逐位相同。
    let per_frequency: Vec<_> = std::thread::scope(|scope| {
        let handles: Vec<_> = inputs
            .ordered
            .iter()
            .map(|f| {
                let (full, short) = (&full, &short);
                scope.spawn(move || {
                    short_code_tier_equivalents(
                        &inputs.corpus,
                        full,
                        short,
                        f,
                        params.max_code_length,
                        &inputs.equiv,
                        &params.selection_keys,
                        &options,
                    )
                })
            })
            .collect();
        handles
            .into_iter()
            .map(|h| h.join().expect("連續當量的線程"))
            .collect()
    });
    let mut tiers = Map::new();
    for (name, list) in FREQUENCY_NAMES.iter().zip(per_frequency) {
        let list = list.map_err(|e| format!("連續文本當量：{e}"))?;
        let mut per = Map::new();
        for ts in list {
            per.insert(
                ts.tier.label().to_string(),
                json!({
                    "簡碼個數": ts.short_code_count,
                    "統計": serde_json::to_value(&ts.stats).map_err(|e| e.to_string())?,
                }),
            );
        }
        tiers.insert(
            name.trim_end_matches("字頻").to_string(),
            Value::Object(per),
        );
    }
    Ok(json!({
        "統計": { "全碼加選重": run(&full)?, "全部簡碼加選重": run(&short)? },
        "簡碼分檔": tiers,
        "樣本數": options.samples,
        "窗口長度": options.window,
        "更新時間": now,
    }))
}
