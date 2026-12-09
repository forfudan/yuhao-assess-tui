//! 從使用者的碼表現算一份存檔：網站的六項測評 ＋ 連續文本當量。
//!
//! 算法全在 `yuhao-metrics-core`，這裏只把它們接成網站 `pnpm recompute` 那條路
//! （`scripts/recompute-schemes.mts` ＋ `src/cli/analyzer.ts`），結果排成存檔的形狀，
//! 交給原有的視圖。**只在記憶體裏，不寫回任何檔。**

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
    pub terminators: Vec<String>,
    pub selection_keys: SelectionKeys,
    pub separator: Separator,
    pub first_column: FirstColumn,
}

impl Params {
    pub fn from_config(config: &Value) -> Params {
        let p = &config["方案參數"];
        let m = &config["碼表元數據"];
        Params {
            max_code_length: p["最大碼長"].as_u64().unwrap_or(0) as usize,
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
        }
    }
}

/// 算出來的一份存檔：配置原樣保留，加上 `測評結果`。
pub fn assess(
    table: &[u8],
    config: &Value,
    inputs: &Inputs,
    progress: &mut dyn FnMut(&str),
) -> Result<Value, String> {
    let params = Params::from_config(config);
    let text = decode_table_bytes(table);
    let raw = parse_code_table(
        &text,
        &ParseOptions {
            separator: params.separator,
            first_column: params.first_column,
        },
    )
    .map_err(|e| format!("碼表解析不出字：{e}（分隔符或第一列類型可能不對）"))?;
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

    progress("連續文本當量");
    results.insert(
        "連續文本當量".into(),
        continuous(&t, &params, inputs, &now)?,
    );

    let mut archive = config.clone();
    if !archive.is_object() {
        archive = json!({});
    }
    archive["碼表元數據"]["總字符數"] = json!(t.full.len());
    archive["測評結果"] = Value::Object(results);
    Ok(archive)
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
    now: &str,
) -> Result<Value, String> {
    // 每一次都從同一個種子起（網站也是），所以各口徑抽到的是同一批窗口。
    let options = SamplingOptions::default();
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
        .map_err(|e| format!("連續文本當量：{e:?}"))
        .and_then(|s| serde_json::to_value(s).map_err(|e| e.to_string()))
    };
    let mut tiers = Map::new();
    for (name, f) in FREQUENCY_NAMES.iter().zip(&inputs.ordered) {
        let list = short_code_tier_equivalents(
            &inputs.corpus,
            &full,
            &short,
            f,
            params.max_code_length,
            &inputs.equiv,
            &params.selection_keys,
            &options,
        )
        .map_err(|e| format!("連續文本當量：{e:?}"))?;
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
