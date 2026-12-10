//! 寫給人拿走的 JSON：網站「匯出方案」那一份，與網站 CLI 的 `--format json|table` 輸出。
//!
//! 數字照 JS 的 `Number.prototype.toString`（`1` 不寫成 `1.0`，`1e-7` 而不是 `0.0000001`），
//! 縮進照 `JSON.stringify(v, null, 2)`——匯出的檔與網站匯出的逐字節相同（測試拿自帶的
//! 28 份存檔重排一遍來對）。**只用在使用者按 `e` 或給 `--format` 時；從不寫 `data/`。**

use serde_json::Value;

/// JS 的 `String(x)`：最短往返的數字，按 ECMAScript 的規則選寫法。
pub fn js_number(x: f64) -> String {
    if !x.is_finite() {
        return "null".into(); // JSON.stringify 對 NaN 與無窮寫 null
    }
    if x == 0.0 {
        return "0".into(); // -0 也是 "0"
    }
    // Rust 的 `{:e}` 給最短往返的有效數字，形如 `-1.2345e-7`。
    let sci = format!("{:e}", x.abs());
    let (mantissa, exp) = sci.split_once('e').expect("{:e} 有 e");
    let exp: i32 = exp.parse().expect("指數");
    let digits: String = mantissa.chars().filter(|c| *c != '.').collect();
    let k = digits.len() as i32;
    let n = exp + 1; // 小數點在第 n 位之後
    let body = if k <= n && n <= 21 {
        format!("{digits}{}", "0".repeat((n - k) as usize))
    } else if 0 < n && n <= 21 {
        format!("{}.{}", &digits[..n as usize], &digits[n as usize..])
    } else if -6 < n && n <= 0 {
        format!("0.{}{digits}", "0".repeat((-n) as usize))
    } else {
        let e = n - 1;
        let sign = if e < 0 { '-' } else { '+' };
        match k {
            1 => format!("{digits}e{sign}{}", e.abs()),
            _ => format!("{}.{}e{sign}{}", &digits[..1], &digits[1..], e.abs()),
        }
    };
    if x < 0.0 {
        format!("-{body}")
    } else {
        body
    }
}

fn number(n: &serde_json::Number) -> String {
    if let Some(i) = n.as_i64() {
        return i.to_string();
    }
    if let Some(u) = n.as_u64() {
        return u.to_string();
    }
    js_number(n.as_f64().unwrap_or(f64::NAN))
}

/// `JSON.stringify` 的字串引號：只轉義引號、反斜線與控制字元。
fn quote(s: &str, out: &mut String) {
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{8}' => out.push_str("\\b"),
            '\u{c}' => out.push_str("\\f"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
}

/// `JSON.stringify(v, null, indent)`；`indent` 為 0 是不換行的那一種。
pub fn stringify(v: &Value, indent: usize) -> String {
    let mut out = String::new();
    write(v, indent, 0, &mut out);
    out
}

fn write(v: &Value, indent: usize, depth: usize, out: &mut String) {
    let pad = |d: usize, out: &mut String| {
        if indent > 0 {
            out.push('\n');
            out.push_str(&" ".repeat(indent * d));
        }
    };
    match v {
        Value::Null => out.push_str("null"),
        Value::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        Value::Number(n) => out.push_str(&number(n)),
        Value::String(s) => quote(s, out),
        Value::Array(a) if a.is_empty() => out.push_str("[]"),
        Value::Array(a) => {
            out.push('[');
            for (i, x) in a.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                pad(depth + 1, out);
                write(x, indent, depth + 1, out);
            }
            pad(depth, out);
            out.push(']');
        }
        Value::Object(m) if m.is_empty() => out.push_str("{}"),
        Value::Object(m) => {
            out.push('{');
            for (i, (k, x)) in m.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                pad(depth + 1, out);
                quote(k, out);
                out.push(':');
                if indent > 0 {
                    out.push(' ');
                }
                write(x, indent, depth + 1, out);
            }
            pad(depth, out);
            out.push('}');
        }
    }
}

/// JS 的 `a < b`：按 UTF-16 碼元比（輔助平面的字排在 U+E000 以上的字前面）。
fn js_cmp(a: &str, b: &str) -> std::cmp::Ordering {
    a.encode_utf16().cmp(b.encode_utf16())
}

/// 網站 CLI 的 `sortObjectKeys`：每一層物件的鍵按 JS 字串序排，陣列次序不動。
pub fn sort_keys(v: &Value) -> Value {
    match v {
        Value::Array(a) => Value::Array(a.iter().map(sort_keys).collect()),
        Value::Object(m) => {
            let mut keys: Vec<&String> = m.keys().collect();
            keys.sort_by(|a, b| js_cmp(a, b));
            Value::Object(
                keys.into_iter()
                    .map(|k| (k.clone(), sort_keys(&m[k])))
                    .collect(),
            )
        }
        x => x.clone(),
    }
}

/// 網站 CLI 的 `formatTableValue`。
fn table_value(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        // 單行 JSON，逗號後加一個空格（`/,(?=\S)/g` → `, `）。
        Value::Array(_) => {
            let compact = stringify(v, 0);
            let chars: Vec<char> = compact.chars().collect();
            let mut out = String::with_capacity(compact.len());
            for (i, c) in chars.iter().enumerate() {
                out.push(*c);
                if *c == ',' && chars.get(i + 1).is_some_and(|n| !n.is_whitespace()) {
                    out.push(' ');
                }
            }
            out
        }
        x => stringify(x, 0),
    }
}

fn flatten(v: &Value, prefix: &str, rows: &mut Vec<(String, String)>) {
    match v {
        Value::Object(m) => {
            for (k, x) in m {
                let path = if prefix.is_empty() {
                    k.clone()
                } else {
                    format!("{prefix}.{k}")
                };
                match x {
                    Value::Object(_) => flatten(x, &path, rows),
                    _ => rows.push((path, table_value(x))),
                }
            }
        }
        x => rows.push((prefix.to_string(), table_value(x))),
    }
}

/// 網站 CLI 的 `formatOutput`：先排鍵；`json` 縮進兩格，`table` 是按路徑排好的 `路徑\t值` 行。
pub fn format_output(v: &Value, table: bool) -> String {
    let sorted = sort_keys(v);
    if !table {
        return stringify(&sorted, 2);
    }
    let mut rows = Vec::new();
    flatten(&sorted, "", &mut rows);
    rows.sort_by(|a, b| js_cmp(&a.0, &b.0));
    rows.iter()
        .map(|(p, x)| format!("{p}\t{x}"))
        .collect::<Vec<_>>()
        .join("\n")
}

/// 網站「匯出方案」的檔名：`標識符-方案名-作者-版本.json`（作者、版本缺了是 unknown、1.0.0）。
/// 路徑分隔符與控制字元換成 `_`，免得寫到別的目錄去。
pub fn file_name(archive: &crate::archive::Archive) -> String {
    let get = |k: &str, or: &str| {
        archive
            .meta(k)
            .filter(|v| !v.is_empty())
            .unwrap_or(or)
            .to_string()
    };
    let name = format!(
        "{}-{}-{}-{}.json",
        archive.meta("標識符").unwrap_or(""),
        archive.meta("方案名").unwrap_or(""),
        get("作者", "unknown"),
        get("版本", "1.0.0"),
    );
    name.chars()
        .map(|c| match c {
            '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|' => '_',
            c if c.is_control() => '_',
            c => c,
        })
        .collect()
}

/// 匯出的內容：存檔原樣（配置在前、測評結果在後），網站的縮進與數字寫法。
pub fn scheme_json(archive: &crate::archive::Archive) -> String {
    stringify(&archive.raw, 2)
}

#[cfg(test)]
mod tests {
    use super::js_number;

    #[test]
    fn numbers_print_like_javascript() {
        for (x, want) in [
            (1.0, "1"),
            (-0.0, "0"),
            (0.1, "0.1"),
            (1.3939189189189203, "1.3939189189189203"),
            (123456789012345680000.0, "123456789012345680000"),
            (1e21, "1e+21"),
            (1.5e-7, "1.5e-7"),
            (0.000001, "0.000001"),
            (0.0000012, "0.0000012"),
            (1e-7, "1e-7"),
            (-2.5, "-2.5"),
            (100.0, "100"),
            (f64::NAN, "null"),
        ] {
            assert_eq!(js_number(x), want, "{x:e}");
        }
    }
}
