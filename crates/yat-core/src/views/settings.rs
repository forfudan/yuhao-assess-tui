//! 方案設置：網站首頁那張表單（元數據、方案參數）與碼表解析頁的分隔符、第一列類型。
//! 改的是記憶體裏的那一份；按 `c` 用改過的參數重算。

use super::*;

/// 一欄怎麼改。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FieldKind {
    /// 一行字。
    Text,
    /// 一串，空格或逗號隔開。
    List,
    /// 整數，閉區間。
    Int(u64, u64),
    /// 開關：Enter 直接翻。
    Bool,
    /// 幾個選項之一：Enter 輪下一個。
    Choice(&'static [&'static str]),
    /// 選重鍵：一個字元，空的是不設。
    Key,
}

/// （所屬的節, 鍵, 顯示名, 怎麼改）。選重鍵的鍵寫成 `選重鍵表.2`。
pub const FIELDS: [(&str, &str, &str, FieldKind); 16] = [
    ("元數據", "方案名", "方案名", FieldKind::Text),
    ("元數據", "標識符", "標識符", FieldKind::Text),
    ("元數據", "作者", "作者", FieldKind::Text),
    ("元數據", "版本", "版本", FieldKind::Text),
    ("元數據", "官網", "官網", FieldKind::Text),
    ("元數據", "碼表下載鏈接", "碼表下載鏈接", FieldKind::Text),
    ("元數據", "描述", "描述", FieldKind::Text),
    ("元數據", "標籤", "標籤", FieldKind::List),
    (
        "方案參數",
        "編碼終止指示符列表",
        "編碼終止指示符",
        FieldKind::List,
    ),
    ("方案參數", "最大碼長", "最大碼長", FieldKind::Int(1, 10)),
    ("方案參數", "選重編碼化", "選重編碼化", FieldKind::Bool),
    ("方案參數", "出簡不出全", "出簡不出全", FieldKind::Bool),
    ("方案參數", "選重鍵表.2", "第2選", FieldKind::Key),
    ("方案參數", "選重鍵表.3", "第3選", FieldKind::Key),
    (
        "碼表元數據",
        "分隔符",
        "碼表分隔符",
        FieldKind::Choice(&["製表符", "空格", "逗號", "分號"]),
    ),
    (
        "碼表元數據",
        "第一列類型",
        "第一列類型",
        FieldKind::Choice(&["字符", "編碼"]),
    ),
];

fn slot<'a>(raw: &'a Value, section: &str, key: &str) -> Option<&'a Value> {
    let sec = raw.get(section)?;
    match key.split_once('.') {
        Some((a, b)) => sec.get(a)?.get(b),
        None => sec.get(key),
    }
}

/// 第 `i` 欄現在的值，寫成輸入框裏的樣子。
pub fn field_text(raw: &Value, i: usize) -> String {
    let Some(&(section, key, _, kind)) = FIELDS.get(i) else {
        return String::new();
    };
    let v = slot(raw, section, key);
    match kind {
        FieldKind::List => crate::league::as_str_list(v).join(" "),
        FieldKind::Bool => match v.and_then(Value::as_bool).unwrap_or(false) {
            true => "是".into(),
            false => "否".into(),
        },
        FieldKind::Int(..) => match v {
            Some(Value::Number(n)) => n.to_string(),
            Some(Value::String(s)) => s.clone(),
            _ => String::new(),
        },
        // 選重鍵沒寫時網站按 ; 與 ' 算。
        FieldKind::Key if raw.get(section).and_then(|p| p.get("選重鍵表")).is_none() => {
            match key {
                "選重鍵表.2" => ";".into(),
                _ => "'".into(),
            }
        }
        _ => v.and_then(Value::as_str).unwrap_or("").to_string(),
    }
}

/// 把輸入框裏的字寫回第 `i` 欄。開關與選項不經輸入框，見 [`toggle_field`]。
pub fn set_field(raw: &mut Value, i: usize, text: &str) -> Result<(), String> {
    let &(section, key, label, kind) = FIELDS.get(i).ok_or("沒有這一欄")?;
    let value = match kind {
        FieldKind::Text => Value::String(text.trim().to_string()),
        FieldKind::List => Value::Array(
            text.split(|c: char| c.is_whitespace() || c == ',' || c == '，' || c == '、')
                .filter(|t| !t.is_empty())
                .map(|t| Value::String(t.to_string()))
                .collect(),
        ),
        FieldKind::Int(lo, hi) => {
            let n: u64 = text
                .trim()
                .parse()
                .ok()
                .filter(|n| (lo..=hi).contains(n))
                .ok_or_else(|| format!("{label}要是 {lo} 到 {hi} 的整數"))?;
            Value::from(n)
        }
        FieldKind::Key => {
            let t = text.trim();
            if t.chars().count() > 1 {
                return Err(format!("{label}只能是一個鍵"));
            }
            Value::String(t.to_string())
        }
        FieldKind::Bool | FieldKind::Choice(_) => return toggle_field(raw, i),
    };
    if !raw.get(section).is_some_and(Value::is_object) {
        raw[section] = serde_json::json!({});
    }
    match key.split_once('.') {
        Some((a, b)) => {
            if !raw[section].get(a).is_some_and(Value::is_object) {
                // 第一次改選重鍵：先把默認的兩個寫進去，免得另一個丟了。
                raw[section][a] = serde_json::json!({ "2": ";", "3": "'" });
            }
            // 網站：清空就刪掉這一位。
            if value.as_str() == Some("") {
                if let Some(m) = raw[section][a].as_object_mut() {
                    m.remove(b);
                }
            } else {
                raw[section][a][b] = value;
            }
        }
        None => raw[section][key] = value,
    }
    Ok(())
}

/// 開關翻一下、選項輪下一個。
pub fn toggle_field(raw: &mut Value, i: usize) -> Result<(), String> {
    let &(section, key, _, kind) = FIELDS.get(i).ok_or("沒有這一欄")?;
    let value = match kind {
        FieldKind::Bool => Value::Bool(
            !slot(raw, section, key)
                .and_then(Value::as_bool)
                .unwrap_or(false),
        ),
        FieldKind::Choice(options) => {
            let now = slot(raw, section, key)
                .and_then(Value::as_str)
                .unwrap_or(options[0]);
            let at = options.iter().position(|o| *o == now).unwrap_or(0);
            Value::String(options[(at + 1) % options.len()].to_string())
        }
        _ => return Err("這一欄要打字".into()),
    };
    if !raw.get(section).is_some_and(Value::is_object) {
        raw[section] = serde_json::json!({});
    }
    raw[section][key] = value;
    Ok(())
}

pub fn scheme_settings(s: &Scheme) -> Doc {
    let mut d = Doc::default();
    d.dim("方案的元數據與參數（網站首頁那張表單）。Enter 改游標那一欄：開關與選項直接換，其餘在底下打字。");
    d.dim("內置方案不改原檔：第一次改時先複製一份（標成「重算」），改的是那一份。改完按 c 重算。");
    d.blank();
    let rows = FIELDS
        .iter()
        .enumerate()
        .map(|(i, (section, _, label, kind))| {
            let how = match kind {
                FieldKind::Text => "文字",
                FieldKind::List => "列表",
                FieldKind::Int(..) => "1–10",
                FieldKind::Bool => "開關",
                FieldKind::Choice(_) => "輪選",
                FieldKind::Key => "一個鍵",
            };
            vec![
                Cell::toned(*section, Tone::Dim),
                Cell::new(*label),
                Cell::new(field_text(&s.archive.raw, i)),
                Cell::toned(how, Tone::Dim),
            ]
        })
        .collect();
    d.push_pick(
        Table {
            columns: vec![left("節"), left("欄"), left("值"), left("")],
            rows,
        },
        vec![2],
    );
    if s.source.edited {
        d.blank();
        d.warn("參數改過了：各頁的數還是改之前的，按 c 用新的參數重算。");
    }
    if let Some(det) = &s.details {
        if !det.selection_key_conflicts.is_empty() {
            d.blank();
            d.warn(format!(
                "選重鍵 {} 同時也是編碼用鍵，實際輸入時會衝突。",
                det.selection_key_conflicts.join(" ")
            ));
        }
    }
    d.blank();
    d.dim("選重編碼化：選重鍵已寫進編碼（‡），重碼算法不可直接比較。出簡不出全：有簡碼的字不再出全碼（†）。");
    d
}
