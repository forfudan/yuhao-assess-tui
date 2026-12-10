//! 有名字的動作。鍵綁到名字上，不在 `match` 裏硬寫鍵：鍵表文檔、`--keys`、
//! 日後讓使用者改鍵，都靠這一張表。

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Action {
    Focus(Panel),
    FocusNext,
    FocusPrev,
    Up,
    Down,
    Left,
    Right,
    PageUp,
    PageDown,
    Top,
    Bottom,
    /// 從側欄進主表。
    Enter,
    /// 從主表回側欄。
    Back,
    NextFrequency,
    PrevFrequency,
    ToggleCode,
    TogglePunctuation,
    NextReference,
    PrevReference,
    NextTier,
    PrevTier,
    Sort,
    /// 方案欄：這個方案進不進聯賽表（網站的「選擇對比方案」）。
    ToggleShown,
    /// 方案欄：全選／只留游標這一個。
    ToggleAll,
    /// 方案欄：拿掉這一次加進來的方案（本地、重算）。
    Remove,
    /// 重算選中的方案：抓碼表（或重讀本地碼表與配置）再算。
    Recompute,
    /// 在主表的清單裏搜索（彈出的詳情清單、碼表）。
    Search,
    /// 打開一個方案存檔或碼表。
    Open,
    /// 連續當量：換窗口長度。
    NextWindow,
    PrevWindow,
    /// 連續當量：換抽樣次數。
    NextSamples,
    PrevSamples,
    /// 把彈出清單裏的字複製到剪貼板（OSC 52）。
    Copy,
    /// 匯出選中的方案 JSON（網站「匯出方案」）。
    Export,
    Help,
    Quit,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Panel {
    Schemes,
    Views,
    Main,
    Detail,
}

impl Panel {
    pub const ALL: [Panel; 4] = [Panel::Schemes, Panel::Views, Panel::Main, Panel::Detail];

    pub fn number(self) -> usize {
        match self {
            Panel::Schemes => 1,
            Panel::Views => 2,
            Panel::Main => 3,
            Panel::Detail => 4,
        }
    }
}

impl Action {
    /// 動作的名字，鍵表與 `--keys` 文檔用。
    pub fn name(self) -> &'static str {
        match self {
            Action::Focus(Panel::Schemes) => "focus.schemes",
            Action::Focus(Panel::Views) => "focus.views",
            Action::Focus(Panel::Main) => "focus.main",
            Action::Focus(Panel::Detail) => "focus.detail",
            Action::FocusNext => "focus.next",
            Action::FocusPrev => "focus.prev",
            Action::Up => "move.up",
            Action::Down => "move.down",
            Action::Left => "move.left",
            Action::Right => "move.right",
            Action::PageUp => "move.page-up",
            Action::PageDown => "move.page-down",
            Action::Top => "move.top",
            Action::Bottom => "move.bottom",
            Action::Enter => "enter",
            Action::Back => "back",
            Action::NextFrequency => "frequency.next",
            Action::PrevFrequency => "frequency.prev",
            Action::ToggleCode => "code.toggle",
            Action::TogglePunctuation => "punctuation.toggle",
            Action::NextReference => "reference.next",
            Action::PrevReference => "reference.prev",
            Action::NextTier => "tier.next",
            Action::PrevTier => "tier.prev",
            Action::Sort => "sort",
            Action::ToggleShown => "scheme.toggle",
            Action::ToggleAll => "scheme.toggle-all",
            Action::Remove => "scheme.remove",
            Action::Recompute => "recompute",
            Action::Search => "search",
            Action::Open => "open",
            Action::NextWindow => "window.next",
            Action::PrevWindow => "window.prev",
            Action::NextSamples => "samples.next",
            Action::PrevSamples => "samples.prev",
            Action::Copy => "copy",
            Action::Export => "export",
            Action::Help => "help",
            Action::Quit => "quit",
        }
    }

    /// 一句話說明，幫助頁用。
    pub fn describe(self) -> &'static str {
        match self {
            Action::Focus(Panel::Schemes) => "到方案欄",
            Action::Focus(Panel::Views) => "到指標欄",
            Action::Focus(Panel::Main) => "到主表",
            Action::Focus(Panel::Detail) => "到詳情",
            Action::FocusNext => "下一欄",
            Action::FocusPrev => "上一欄",
            Action::Up => "上移",
            Action::Down => "下移",
            Action::Left => "左移一列",
            Action::Right => "右移一列",
            Action::PageUp => "上翻半頁",
            Action::PageDown => "下翻半頁",
            Action::Top => "到頂",
            Action::Bottom => "到底",
            Action::Enter => "進主表／打開游標那一格的詳情",
            Action::Back => "關詳情／清搜索／回側欄",
            Action::NextFrequency => "下一份字頻",
            Action::PrevFrequency => "上一份字頻",
            Action::ToggleCode => "全碼／簡碼（出簡）；碼表解析：解析結果／原檔",
            Action::TogglePunctuation => "鍵位熱力：模擬標點開／關",
            Action::NextReference => "連續當量：下一個參考方案",
            Action::PrevReference => "連續當量：上一個參考方案",
            Action::NextTier => "連續當量：下一個簡碼檔位",
            Action::PrevTier => "連續當量：上一個簡碼檔位",
            Action::Sort => "按這一列排序（升→降→原序）",
            Action::ToggleShown => "方案欄：這個方案進／出聯賽表",
            Action::ToggleAll => "方案欄：全部進聯賽表／只留這一個",
            Action::Remove => "方案欄：拿掉打開或重算出來的方案",
            Action::Recompute => "重算選中的方案（抓碼表，或重讀本地碼表與配置）",
            Action::Search => "搜索彈出的清單或碼表；連續當量：按名字找參考方案",
            Action::Open => "打開方案存檔或碼表",
            Action::NextWindow => "連續當量：下一個窗口長度",
            Action::PrevWindow => "連續當量：上一個窗口長度",
            Action::NextSamples => "連續當量：下一個抽樣次數",
            Action::PrevSamples => "連續當量：上一個抽樣次數",
            Action::Copy => "複製彈出清單裏的字",
            Action::Export => "匯出選中的方案 JSON（網站「匯出方案」，寫到當前目錄）",
            Action::Help => "幫助",
            Action::Quit => "退出",
        }
    }
}
