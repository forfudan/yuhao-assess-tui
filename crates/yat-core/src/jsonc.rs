//! 方案配置是 JSONC（網站 CLI 用 `jsonc-parser`）：`//` 與 `/* */` 註釋、尾隨逗號。
//! 去掉這兩樣再交給 serde_json。

/// 去掉註釋與尾隨逗號；字串裏的不動。
pub fn strip(text: &str) -> String {
    let bytes: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    let mut in_str = false;
    while i < bytes.len() {
        let c = bytes[i];
        if in_str {
            out.push(c);
            if c == '\\' && i + 1 < bytes.len() {
                out.push(bytes[i + 1]);
                i += 2;
                continue;
            }
            if c == '"' {
                in_str = false;
            }
            i += 1;
            continue;
        }
        match c {
            '"' => {
                in_str = true;
                out.push(c);
                i += 1;
            }
            '/' if bytes.get(i + 1) == Some(&'/') => {
                while i < bytes.len() && bytes[i] != '\n' {
                    i += 1;
                }
            }
            '/' if bytes.get(i + 1) == Some(&'*') => {
                i += 2;
                while i + 1 < bytes.len() && !(bytes[i] == '*' && bytes[i + 1] == '/') {
                    i += 1;
                }
                i += 2;
            }
            ',' => {
                // 後面只有空白與註釋就到 `}` 或 `]`：尾隨逗號，丟掉。
                let mut j = i + 1;
                loop {
                    while j < bytes.len() && bytes[j].is_whitespace() {
                        j += 1;
                    }
                    if bytes.get(j) == Some(&'/') && bytes.get(j + 1) == Some(&'/') {
                        while j < bytes.len() && bytes[j] != '\n' {
                            j += 1;
                        }
                    } else if bytes.get(j) == Some(&'/') && bytes.get(j + 1) == Some(&'*') {
                        j += 2;
                        while j + 1 < bytes.len() && !(bytes[j] == '*' && bytes[j + 1] == '/') {
                            j += 1;
                        }
                        j += 2;
                    } else {
                        break;
                    }
                }
                if !matches!(bytes.get(j), Some('}') | Some(']')) {
                    out.push(c);
                }
                i += 1;
            }
            _ => {
                out.push(c);
                i += 1;
            }
        }
    }
    out
}

pub fn parse(text: &str) -> Result<serde_json::Value, String> {
    serde_json::from_str(&strip(text)).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    #[test]
    fn comments_and_trailing_commas() {
        let v = super::parse(
            r#"{
  // 方案名
  "方案名": "靈明", /* 塊 */
  "網址": "https://shurufa.app//x",
  "標籤": ["形碼", "前綴碼",],
}"#,
        )
        .unwrap();
        assert_eq!(v["方案名"], "靈明");
        assert_eq!(v["網址"], "https://shurufa.app//x");
        assert_eq!(v["標籤"].as_array().unwrap().len(), 2);
    }

    /// 改模板時最常寫出來的形狀：尾隨逗號後面跟一條註釋。
    #[test]
    fn a_trailing_comma_before_a_comment() {
        let v =
            super::parse("{\n \"a\": 4, // 四碼\n \"b\": [1, /* x */ 2, /* 尾 */],\n}").unwrap();
        assert_eq!(v["a"], 4);
        assert_eq!(v["b"].as_array().unwrap().len(), 2);
        let v = super::parse("{ \"a\": 4, // 四碼\n }").unwrap();
        assert_eq!(v["a"], 4);
    }
}
