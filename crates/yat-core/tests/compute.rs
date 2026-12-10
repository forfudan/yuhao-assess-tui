//! 拿真碼表現算，與網站存在存檔裏的數逐個比。
//!
//! 碼表在旁邊的 `yuhao-assess-data/tables/`（不在本倉、CI 上沒有）；沒有就**大聲**跳過
//! ——直接寫 stderr，不帶 `--show-output` 也看得見，免得「沒東西可驗」長得和綠一樣。

use std::path::PathBuf;

use serde_json::Value;

fn tables_dir() -> Option<PathBuf> {
    let dir = std::env::var_os("YUHAO_ASSESS_DATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../yuhao-assess-data")
        })
        .join("tables");
    dir.is_dir().then_some(dir)
}

fn skip(why: &str) {
    use std::io::Write;
    let _ = writeln!(std::io::stderr(), "\n!! 跳過（沒有驗）：{why}\n");
}

/// 兩份 JSON 逐個葉子比，浮點要逐位相同；回傳不同的路徑。
fn diff(path: &str, want: &Value, got: &Value, out: &mut Vec<String>, seen: &mut usize) {
    match (want, got) {
        (Value::Object(a), Value::Object(b)) => {
            for (k, v) in a {
                if matches!(k.as_str(), "更新時間" | "計算時間") {
                    continue;
                }
                match b.get(k) {
                    Some(w) => diff(&format!("{path}/{k}"), v, w, out, seen),
                    None => out.push(format!("{path}/{k} 缺")),
                }
            }
        }
        (Value::Array(a), Value::Array(b)) => {
            if a.len() != b.len() {
                out.push(format!("{path} 長度 {} vs {}", a.len(), b.len()));
                return;
            }
            for (i, (x, y)) in a.iter().zip(b).enumerate() {
                diff(&format!("{path}[{i}]"), x, y, out, seen);
            }
        }
        (Value::Number(x), Value::Number(y)) => {
            *seen += 1;
            if x.as_f64() != y.as_f64() {
                out.push(format!("{path}: {x} vs {y}"));
            }
        }
        (x, y) if x != y => out.push(format!("{path}: {x} vs {y}")),
        _ => {}
    }
}

#[test]
fn recomputed_archives_match_the_website() {
    let Some(tables) = tables_dir() else {
        skip("yuhao-assess-data/tables 不在旁邊（或設 YUHAO_ASSESS_DATA）");
        return;
    };
    let data = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data");
    let inputs = yat_core::inputs::load(|n| std::fs::read(data.join(n)).ok()).expect("輸入");
    // 存檔與今天的碼表同一份的幾家（靈明、卿雲、靈明五碼的碼表比存檔新）。
    // `YAT_PARITY_ARCHIVES=<目錄>`：改拿那個目錄裏的存檔比（如網站剛重算、還沒進本倉的那一份），
    // 那時不再放過擴D 那一格，天碼也一起比——兩邊都是 Unicode 18 就該逐數相同。
    let fresh = std::env::var_os("YAT_PARITY_ARCHIVES").map(PathBuf::from);
    let keys: &[&str] = match fresh {
        Some(_) => &["wubi-86", "moling", "wubi-866", "snow-qingyun", "sky"],
        None => &["wubi-86", "moling", "wubi-866", "snow-qingyun"],
    };
    for &key in keys {
        let table = std::fs::read(tables.join(format!("{key}.txt"))).expect(key);
        let archive = match &fresh {
            Some(dir) => dir.join(format!("{key}.json")),
            None => data.join(format!("schemes/{key}.json")),
        };
        let bytes =
            std::fs::read(&archive).unwrap_or_else(|e| panic!("讀不了 {}：{e}", archive.display()));
        let stored: Value = serde_json::from_slice(&bytes).unwrap();
        let mut config = stored.clone();
        config.as_object_mut().unwrap().remove("測評結果");
        let got = yat_core::compute::assess(
            &table,
            &config,
            &inputs,
            Some(Default::default()),
            &mut |_| {},
        )
        .expect(key)
        .archive;
        // 碼表元數據重算過：哈希與網站同一個算法，應與存檔那一份相同。
        assert_eq!(
            got["碼表元數據"]["哈希值"], stored["碼表元數據"]["哈希值"],
            "{key} 的碼表哈希"
        );
        let mut out = Vec::new();
        let mut seen = 0;
        diff(
            "",
            &stored["測評結果"],
            &got["測評結果"],
            &mut out,
            &mut seen,
        );
        // 連續當量的分佈格點也算在內，一家一兩千到上萬個數；太少就是沒比到東西。
        assert!(seen > 1000, "{key} 只比了 {seen} 個數");
        // 唯一已知的差：網站的 cjkBlocks.json 還是 Unicode 17（擴D 止於 U+2B81E 之前一格），
        // 庫裏是 18，所以「到CJK擴D」起各字集的理論字符數多一、覆蓋率跟着動。這四家碼表裏
        // 都沒有 𫠞，所以實際字符數不受影響（天碼有，見 compute.rs 的模塊說明）。
        if fresh.is_none() {
            out.retain(|p| {
                !(p.contains("到CJK擴") && (p.contains("理論字符數") || p.contains("字集覆蓋率")))
            });
        }
        assert!(
            out.is_empty(),
            "{key} 與存檔不同 {} 處：\n{}",
            out.len(),
            out[..out.len().min(20)].join("\n")
        );
    }
}

/// CI 上沒有真碼表：拿一張十幾行的玩具碼表走完整條路，七節都要出來、形狀要對得上視圖。
#[test]
fn a_toy_table_goes_through_the_whole_pipeline() {
    let data = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data");
    let inputs = yat_core::inputs::load(|n| std::fs::read(data.join(n)).ok()).expect("輸入");
    let table = "的\td\n的\tdeee\n一\ty\n一\tyyyy\n是\ts\n是\tsfgh\n不\tb\n不\tbiii\n了\tl\n了\tlkjh\n人\tr\n人\trwww\n我\tw\n我\twqrt\n在\tz\n在\tzaaa\n有\ty\n有\tyfff\n他\tt\n他\ttbbb\n";
    let config = yat_core::jsonc::parse(yat_core::load::SCHEME_TEMPLATE).unwrap();
    // 碼表元數據不是物件、最大碼長寫成字串：都照常算。
    let mut odd = config.clone();
    odd["碼表元數據"] = serde_json::json!("製表符");
    odd["方案參數"]["最大碼長"] = serde_json::json!("4");
    let got = yat_core::compute::assess(
        table.as_bytes(),
        &odd,
        &inputs,
        Some(Default::default()),
        &mut |_| {},
    )
    .unwrap()
    .archive;
    assert_eq!(got["碼表元數據"]["總字符數"], 10);
    odd["方案參數"]["最大碼長"] = serde_json::json!("四");
    assert!(yat_core::compute::assess(
        table.as_bytes(),
        &odd,
        &inputs,
        Some(Default::default()),
        &mut |_| {}
    )
    .is_err());
    let done = yat_core::compute::assess(
        table.as_bytes(),
        &config,
        &inputs,
        Some(Default::default()),
        &mut |_| {},
    )
    .unwrap();
    let det = &done.details;
    assert_eq!(det.selections.len(), 5);
    // 全碼兩兩不同：沒有要選重的字；簡碼 y 上有「一」「有」，出簡兩種次序各一個。
    assert!(det.selections[0][0][0].is_empty());
    assert_eq!(det.selections[0][1][0].len(), 1);
    assert_eq!(det.selections[0][1][1].len(), 1);
    // 頻率降序：「一」比「有」常用，選重的是「有」；碼表原序：「一」先出現，也是「有」。
    assert_eq!(det.selections[0][1][0][0].character, "有");
    assert_eq!(det.selections[0][1][0][0].candidates[0].0, "一");
    assert_eq!(det.chars_on("deee"), ["的"]);
    assert_eq!(det.entries.len(), 10);
    assert_eq!(det.entries[0].character, "的");
    assert_eq!(det.entries[0].full, "deee");
    assert_eq!(det.entries[0].short, "d");
    assert_eq!(det.entries[0].short_with_selection, "d_");
    assert_eq!(det.skipped_lines, 0);
    assert_eq!(det.source_lines.len(), 20);
    assert_eq!(det.equivalence[0].len(), 4);
    assert_eq!(det.short_ranks.len(), 5);
    assert!(det.average_code_length[0] > det.average_code_length[1]);
    // 模板的選重鍵是 ; 與 '，玩具碼表只用字母：不衝突。
    assert!(det.selection_key_conflicts.is_empty());
    let got = done.archive;
    let r = &got["測評結果"];
    for section in [
        "靜態重碼分析",
        "動態選重分析",
        "候選個數分析",
        "速度當量分析",
        "簡碼效率分析",
        "鍵位熱力",
        "連續文本當量",
    ] {
        assert!(r.get(section).is_some(), "缺 {section}");
    }
    // 「一」與「有」的簡碼都是 y：簡碼重碼一組兩字；全碼不重。
    assert_eq!(r["靜態重碼分析"]["GB2312"]["簡碼重碼組數"], 1);
    assert_eq!(r["靜態重碼分析"]["GB2312"]["全碼重碼組數"], 0);
    assert_eq!(r["候選個數分析"]["字符數"], 10);
    assert_eq!(got["碼表元數據"]["總字符數"], 10);
    // 存檔交給原有的讀法，每個視圖都畫得出來。
    let scheme = yat_core::archive::Scheme {
        key: "toy".into(),
        name: "玩具".into(),
        group: String::new(),
        origin: yat_core::archive::Origin::Computed("toy.txt".into()),
        archive: yat_core::archive::Archive { raw: got },
        details: Some(std::sync::Arc::new(done.details)),
        source: Default::default(),
    };
    yat_core::views::static_duplicates(&scheme);
    yat_core::views::heatmap(&scheme, true, true);
    assert!(yat_core::views::has_continuous(&scheme));
    // 每一項可點的格都打得開；有碼表，所以不提示「要碼表」。
    use yat_core::app::Analysis;
    for a in Analysis::ALL {
        for row in 0..12 {
            for col in 0..6 {
                if let Some(d) = yat_core::views::drill(&scheme, a, row, col) {
                    let warned = d.blocks.iter().any(|b| matches!(b, yat_core::doc::Block::Text(t, _) if t.contains("要碼表纔算得出")));
                    assert!(!warned, "{a:?} {row} {col}");
                }
            }
        }
    }
    let table = yat_core::views::code_table(&scheme, "yyyy", false);
    let rows: Vec<_> = table
        .blocks
        .iter()
        .filter_map(|b| match b {
            yat_core::doc::Block::Table(t) => Some(t.rows.len()),
            _ => None,
        })
        .collect();
    assert_eq!(rows, [1]);
}
