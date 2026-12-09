//! 鍵表：鍵 → 動作名。`--keys` 與幫助頁讀的是同一張表。

use yat_core::action::{Action, Panel};

/// 一個鍵，不依賴 crossterm，好在測試與 `--keys` 裏用。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    Char(char),
    Ctrl(char),
    Tab,
    BackTab,
    Enter,
    Esc,
    Up,
    Down,
    Left,
    Right,
    PageUp,
    PageDown,
    Home,
    End,
}

impl Key {
    /// 幫助頁與狀態欄上的寫法。
    pub fn label(self) -> String {
        match self {
            Key::Char(' ') => "空格".into(),
            Key::Char(c) => c.to_string(),
            Key::Ctrl(c) => format!("C-{c}"),
            Key::Tab => "Tab".into(),
            Key::BackTab => "S-Tab".into(),
            Key::Enter => "Enter".into(),
            Key::Esc => "Esc".into(),
            Key::Up => "↑".into(),
            Key::Down => "↓".into(),
            Key::Left => "←".into(),
            Key::Right => "→".into(),
            Key::PageUp => "PgUp".into(),
            Key::PageDown => "PgDn".into(),
            Key::Home => "Home".into(),
            Key::End => "End".into(),
        }
    }
}

pub fn bindings() -> Vec<(Key, Action)> {
    use Action::*;
    use Key::*;
    vec![
        (Char('1'), Focus(Panel::Schemes)),
        (Char('2'), Focus(Panel::Views)),
        (Char('3'), Focus(Panel::Main)),
        (Char('4'), Focus(Panel::Detail)),
        (Tab, FocusNext),
        (BackTab, FocusPrev),
        (Char('j'), Action::Down),
        (Key::Down, Action::Down),
        (Char('k'), Action::Up),
        (Key::Up, Action::Up),
        (Char('h'), Action::Left),
        (Key::Left, Action::Left),
        (Char('l'), Action::Right),
        (Key::Right, Action::Right),
        (Ctrl('d'), Action::PageDown),
        (Key::PageDown, Action::PageDown),
        (Ctrl('u'), Action::PageUp),
        (Key::PageUp, Action::PageUp),
        (Char('g'), Action::Top),
        (Home, Action::Top),
        (Char('G'), Action::Bottom),
        (End, Action::Bottom),
        (Key::Enter, Action::Enter),
        (Esc, Back),
        (Char('f'), NextFrequency),
        (Char('F'), PrevFrequency),
        (Char('t'), ToggleCode),
        (Char('s'), Sort),
        (Char(' '), ToggleShown),
        (Char('a'), ToggleAll),
        (Char('p'), TogglePunctuation),
        (Char('r'), NextReference),
        (Char('R'), PrevReference),
        (Char(']'), NextTier),
        (Char('['), PrevTier),
        (Char('?'), Help),
        (Char('q'), Quit),
        (Ctrl('c'), Quit),
    ]
}

pub fn action_for(key: Key) -> Option<Action> {
    bindings()
        .into_iter()
        .find(|(k, _)| *k == key)
        .map(|(_, a)| a)
}

/// 一個動作的所有鍵，寫成 `j/↓`。
pub fn keys_of(action: Action) -> String {
    bindings()
        .into_iter()
        .filter(|(_, a)| *a == action)
        .map(|(k, _)| k.label())
        .collect::<Vec<_>>()
        .join("/")
}

/// 讀 `--keys` 的字串：普通字元是它自己，`\{name}` 是特殊鍵。
///
/// 特殊鍵：`space` `tab` `s-tab` `enter` `esc` `up` `down` `left` `right`
/// `pgup` `pgdn` `home` `end` `c-<字母>`。
pub fn parse(s: &str) -> Result<Vec<Key>, String> {
    let mut out = Vec::new();
    let mut rest = s;
    while let Some(c) = rest.chars().next() {
        if let Some(after) = rest.strip_prefix("\\{") {
            let end = after
                .find('}')
                .ok_or_else(|| format!("`\\{{` 沒有收尾：{rest}"))?;
            let name = &after[..end];
            out.push(match name {
                "space" => Key::Char(' '),
                "tab" => Key::Tab,
                "s-tab" => Key::BackTab,
                "enter" => Key::Enter,
                "esc" => Key::Esc,
                "up" => Key::Up,
                "down" => Key::Down,
                "left" => Key::Left,
                "right" => Key::Right,
                "pgup" => Key::PageUp,
                "pgdn" => Key::PageDown,
                "home" => Key::Home,
                "end" => Key::End,
                n if n.starts_with("c-") && n.chars().count() == 3 => {
                    Key::Ctrl(n.chars().nth(2).unwrap())
                }
                other => return Err(format!("不認得的鍵 `\\{{{other}}}`")),
            });
            rest = &after[end + 1..];
        } else {
            out.push(Key::Char(c));
            rest = &rest[c.len_utf8()..];
        }
    }
    Ok(out)
}

/// 鍵表的 Markdown：README 裏 `<!-- keys:begin -->` 與 `<!-- keys:end -->` 之間那一段
/// 就是它，由測試對着（`UPDATE_GOLDEN=1` 重寫），不手抄。
pub fn markdown_table() -> String {
    let mut out = String::from("| 鍵 | 做什麼 |\n| --- | --- |\n");
    let mut seen: Vec<Action> = Vec::new();
    for (_, a) in bindings() {
        if seen.contains(&a) {
            continue;
        }
        seen.push(a);
        let keys: Vec<String> = keys_of(a).split('/').map(|k| format!("`{k}`")).collect();
        out.push_str(&format!("| {} | {} |\n", keys.join(" "), a.describe()));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_parse() {
        assert_eq!(
            parse("2j\\{enter}\\{c-d}").unwrap(),
            vec![Key::Char('2'), Key::Char('j'), Key::Enter, Key::Ctrl('d')]
        );
        assert!(parse("\\{nope}").is_err());
    }

    #[test]
    fn every_key_is_bound_once() {
        let b = bindings();
        for (i, (k, _)) in b.iter().enumerate() {
            assert!(!b[i + 1..].iter().any(|(k2, _)| k2 == k), "{k:?} 綁了兩次");
        }
    }
}
