//! 啓動之間記得的一點東西：哪些方案移出了聯賽表、用 `o` 打開過哪些檔（網站存在
//! localStorage 裏的那兩樣）。放在 `~/.config/yuhao-assess-tui/state.json`。
//! 讀不出來就當沒有；`--shot` 從不讀寫它（畫面要與機器無關）。

use std::path::{Path, PathBuf};

use serde_json::{json, Value};

#[derive(Debug, Clone, Default, PartialEq)]
pub struct State {
    /// 移出聯賽表的方案標識符。
    pub hidden: Vec<String>,
    /// 打開過的檔，照打開的次序。
    pub opened: Vec<PathBuf>,
}

/// 狀態檔在哪：`$XDG_CONFIG_HOME`，否則 `~/.config`；Windows 是 `%APPDATA%`。
pub fn path() -> Option<PathBuf> {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .or_else(|| {
            if cfg!(windows) {
                std::env::var_os("APPDATA").map(PathBuf::from)
            } else {
                std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config"))
            }
        })?;
    Some(base.join("yuhao-assess-tui").join("state.json"))
}

pub fn load(path: &Path) -> State {
    let Ok(text) = std::fs::read_to_string(path) else {
        return State::default();
    };
    let Ok(v) = serde_json::from_str::<Value>(&text) else {
        return State::default();
    };
    let strings = |k: &str| -> Vec<String> {
        v.get(k)
            .and_then(Value::as_array)
            .map(|a| {
                a.iter()
                    .filter_map(|x| x.as_str().map(String::from))
                    .collect()
            })
            .unwrap_or_default()
    };
    State {
        hidden: strings("hidden"),
        opened: strings("opened").into_iter().map(PathBuf::from).collect(),
    }
}

/// 寫回去：先寫旁邊的暫存檔再換名，寫到一半斷電也不會留下半份。
pub fn save(path: &Path, state: &State) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let v = json!({
        "hidden": state.hidden,
        "opened": state.opened.iter().map(|p| p.display().to_string()).collect::<Vec<_>>(),
    });
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, crate::export::stringify(&v, 2) + "\n")?;
    std::fs::rename(&tmp, path)
}
