//! 全部界面狀態。終端那一層只做「狀態 → 畫面」，凡是能在這裏測的都在這裏測。

use crate::action::{Action, Panel};
use crate::archive::Scheme;
use crate::league::{self, Code, Kind};

/// 指標欄裏的一項。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum View {
    /// 全部方案並排比一項（網站的 `/comparison`）。
    League(Kind),
    /// 單個方案的一項分析。
    Single(Analysis),
}

/// 單個方案的九頁。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Analysis {
    /// 方案設置：元數據與參數（網站首頁）。
    Settings,
    /// 碼表解析：碼表裏每個字的編碼（要碼表）。
    Table,
    Static,
    Dynamic,
    Candidates,
    Speed,
    ShortCode,
    Heatmap,
    Continuous,
}

impl Analysis {
    /// 照網站側欄的順序（`Sidebar.tsx`）：連續當量排在速度當量後面。
    pub const ALL: [Analysis; 9] = [
        Analysis::Settings,
        Analysis::Table,
        Analysis::Static,
        Analysis::Dynamic,
        Analysis::Candidates,
        Analysis::Speed,
        Analysis::Continuous,
        Analysis::ShortCode,
        Analysis::Heatmap,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Analysis::Settings => "方案設置",
            Analysis::Table => "碼表解析",
            Analysis::Static => "靜態重碼",
            Analysis::Dynamic => "動態選重",
            Analysis::Candidates => "候選個數",
            Analysis::Speed => "速度當量",
            Analysis::ShortCode => "簡碼效率",
            Analysis::Heatmap => "鍵位熱力",
            Analysis::Continuous => "連續當量",
        }
    }
}

/// 指標欄的一行：標題行不能選。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ViewRow {
    Heading(&'static str),
    Item(View),
}

pub fn view_rows() -> Vec<ViewRow> {
    let mut rows = vec![ViewRow::Heading("對比全部方案")];
    rows.extend(Kind::ALL.iter().map(|&k| ViewRow::Item(View::League(k))));
    rows.push(ViewRow::Heading("單個方案"));
    rows.extend(
        Analysis::ALL
            .iter()
            .map(|&a| ViewRow::Item(View::Single(a))),
    );
    rows
}

/// 底下那一行輸入框。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PromptKind {
    /// 搜索彈出的清單或碼表：邊打邊篩。
    Search,
    /// 打開一個檔：方案存檔或碼表的路徑。
    Open,
    /// 改「方案設置」的第幾欄（欄, 要改的方案下標）。方案記下來：輸入框開着時
    /// 選中的方案可能變（背景的活跑完加了一行），改的仍是打開輸入框時那一份。
    Edit(usize, usize),
    /// 連續當量：按名字找參考方案（網站那個可搜索的下拉）。
    Reference,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Prompt {
    pub kind: PromptKind,
    pub text: String,
}

/// 輸入框開着時交進來的鍵。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Typed {
    Char(char),
    Backspace,
    Enter,
    Esc,
}

/// 狀態欄上的一句話，按下一個鍵就收掉。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Message {
    pub text: String,
    pub error: bool,
}

/// 連續當量能選的窗口長度與抽樣次數（網站連續當量頁的兩個下拉）。
pub const WINDOWS: [usize; 5] = [10, 20, 50, 100, 200];
pub const SAMPLES: [usize; 4] = [5_000, 20_000, 50_000, 100_000];

pub struct App {
    pub schemes: Vec<Scheme>,
    /// 每個方案進不進聯賽表（與 `schemes` 同長）。單方案視圖不受影響。
    pub shown: Vec<bool>,
    pub focus: Panel,
    /// 選中的方案（`schemes` 的下標）。聯賽表的游標行就是這一個。
    pub scheme: usize,
    /// 選中的指標（`view_rows()` 的下標，一定落在 `Item` 上）。
    pub view_row: usize,
    /// 字頻來源（`league::FREQUENCIES` 的下標）。
    pub frequency: usize,
    pub code: Code,
    /// 鍵位熱力：模擬標點使用頻率（網站默認開）。
    pub punctuation: bool,
    /// 連續當量的參考方案（`schemes` 的下標）；`None` 是「不顯示」。
    pub reference: Option<usize>,
    /// 連續當量想要的簡碼檔位（`views::TIERS` 的下標）。
    pub tier: usize,
    /// 主表的列游標（聯賽表的數據列，從 0 數）。
    pub column: usize,
    /// 聯賽表按哪一列排、是不是降序。
    pub sort: Option<(usize, bool)>,
    /// 主表的縱向捲動（不跟游標的視圖用）。
    pub main_scroll: usize,
    pub detail_scroll: usize,
    pub help: bool,
    /// 幫助頁捲到第幾行（矮屏放不下全部鍵）。
    pub help_scroll: usize,
    pub quit: bool,
    /// 四欄（方案、指標、主表、詳情）各一屏有幾行，畫完那一層寫回來，翻半頁用。
    pub panel_heights: [usize; 4],
    /// 單方案視圖的橫向捲動（格）。表比主表寬時 h/l 左右捲。
    pub main_hscroll: usize,
    /// 單方案視圖裏可點那張表的游標：（行, `Pick::columns` 的下標）。
    pub cursor: (usize, usize),
    /// 打開了的詳情清單：（行, 表的列下標）。主表換成那一張清單，同網站的彈窗。
    pub drill: Option<(usize, usize)>,
    pub drill_scroll: usize,
    /// 搜索：篩彈出的清單（或碼表解析那一頁）。
    pub query: String,
    pub prompt: Option<Prompt>,
    /// 在跑的活（重算、打開檔）與它跑到哪一步。
    pub busy: Option<String>,
    pub message: Option<Message>,
    /// 交給界面那一層去跑的活；它取走後跑完叫 [`App::finish`]。
    pub request: Option<crate::jobs::Request>,
    /// 重算時連續當量的窗口與抽樣次數。
    pub sampling: yuhao_metrics_core::continuous::SamplingOptions,
    /// 要寫進剪貼板的字；界面那一層取走後送 OSC 52。
    pub clipboard: Option<String>,
    /// 連續當量直方圖上的游標（第幾箱）；`None` 是沒開。
    pub bin: Option<usize>,
    /// 碼表解析：看原檔而不是解析結果。
    pub raw_table: bool,
    /// 上一幀畫的游標格：游標動了纔把它捲進窗口，不然 h/l 捲表會被拉回來。
    pub cursor_drawn: Option<(usize, usize)>,
    /// 這幾次用 `o` 打開的檔：記進狀態檔，下次啓動重開；`x` 拿掉的就忘了。
    pub opened: Vec<std::path::PathBuf>,
    /// 匯出檔寫到哪個目錄（啓動時的當前目錄）。
    pub export_dir: std::path::PathBuf,
}

impl App {
    pub fn new(schemes: Vec<Scheme>) -> App {
        let reference = schemes
            .iter()
            .position(|s| {
                s.key == crate::views::DEFAULT_REFERENCE && crate::views::has_continuous(s)
            })
            .or_else(|| schemes.iter().position(crate::views::has_continuous));
        App {
            reference,
            shown: vec![true; schemes.len()],
            schemes,
            focus: Panel::Main,
            scheme: 0,
            view_row: 1,
            frequency: 0,
            code: Code::Full,
            punctuation: true,
            tier: crate::views::TIERS.len() - 1,
            column: 0,
            sort: None,
            main_scroll: 0,
            detail_scroll: 0,
            help: false,
            help_scroll: 0,
            quit: false,
            panel_heights: [20; 4],
            main_hscroll: 0,
            cursor: (0, 0),
            drill: None,
            drill_scroll: 0,
            query: String::new(),
            prompt: None,
            busy: None,
            message: None,
            request: None,
            sampling: Default::default(),
            clipboard: None,
            bin: None,
            raw_table: false,
            cursor_drawn: None,
            opened: Vec::new(),
            export_dir: std::path::PathBuf::from("."),
        }
    }

    pub fn view(&self) -> View {
        match view_rows()[self.view_row] {
            ViewRow::Item(v) => v,
            ViewRow::Heading(_) => View::League(Kind::StaticCount),
        }
    }

    pub fn frequency_name(&self) -> &'static str {
        league::FREQUENCIES[self.frequency]
    }

    pub fn selected(&self) -> Option<&Scheme> {
        self.schemes.get(self.scheme)
    }

    /// 現在這一張聯賽表：只有進了表的方案，已排序。
    pub fn league_table(&self, kind: Kind) -> league::Table {
        let mut t = league::table(&self.schemes, kind, self.frequency_name(), self.code);
        t.rows
            .retain(|r| self.shown.get(r.scheme).copied().unwrap_or(true));
        if let Some((col, desc)) = self.sort {
            league::sort(&mut t, col, desc);
        }
        t
    }

    pub fn apply(&mut self, action: Action) {
        if self.help {
            // 幫助頁開着：上下翻它自己，別的鍵都不動狀態。畫的那一層按行數夾回來。
            match action {
                Action::Help | Action::Back | Action::Quit => self.help = false,
                Action::Down => self.help_scroll += 1,
                Action::Up => self.help_scroll = self.help_scroll.saturating_sub(1),
                Action::PageDown => self.help_scroll += 10,
                Action::PageUp => self.help_scroll = self.help_scroll.saturating_sub(10),
                Action::Bottom => self.help_scroll = usize::MAX / 2,
                Action::Top => self.help_scroll = 0,
                _ => {}
            }
            return;
        }
        self.message = None;
        match action {
            Action::Quit => self.quit = true,
            Action::Recompute => self.recompute(),
            Action::Search => self.start_search(),
            Action::Open => {
                self.prompt = Some(Prompt {
                    kind: PromptKind::Open,
                    text: String::new(),
                })
            }
            Action::NextWindow | Action::PrevWindow => {
                let w = step_in(&WINDOWS, self.sampling.window, action == Action::NextWindow);
                self.sampling.window = w;
                self.say(format!("連續當量窗口改成 {w} 字：按 c 重算"), false);
            }
            Action::NextSamples | Action::PrevSamples => {
                let n = step_in(
                    &SAMPLES,
                    self.sampling.samples,
                    action == Action::NextSamples,
                );
                self.sampling.samples = n;
                self.say(format!("連續當量抽樣改成 {n} 次：按 c 重算"), false);
            }
            Action::Copy => match self.drill_doc().and_then(|d| d.copy) {
                Some(text) => {
                    let n = text.chars().count();
                    self.clipboard = Some(text);
                    self.say(format!("已複製 {n} 個字到剪貼板"), false);
                }
                None => self.say("這裏沒有可複製的字（先按 Enter 打開簡碼效率的一格）", true),
            },
            Action::Help => {
                self.help = true;
                self.help_scroll = 0;
            }
            Action::Focus(p) => self.focus = p,
            Action::FocusNext | Action::FocusPrev => {
                let i = Panel::ALL
                    .iter()
                    .position(|&p| p == self.focus)
                    .unwrap_or(0);
                let n = Panel::ALL.len();
                let j = match action {
                    Action::FocusNext => (i + 1) % n,
                    _ => (i + n - 1) % n,
                };
                self.focus = Panel::ALL[j];
            }
            Action::Enter => {
                if matches!(self.focus, Panel::Schemes | Panel::Views) {
                    self.focus = Panel::Main;
                } else if self.focus == Panel::Main {
                    if self.view() == View::Single(Analysis::Settings) {
                        self.begin_edit();
                    } else {
                        self.open_drill();
                    }
                }
            }
            Action::Back => {
                if self.drill.is_some() && self.focus == Panel::Main {
                    if self.query.is_empty() {
                        self.drill = None;
                    } else {
                        self.query.clear();
                        self.drill_scroll = 0;
                    }
                } else if !self.query.is_empty() && self.focus == Panel::Main {
                    self.query.clear();
                    self.main_scroll = 0;
                } else if self.bin.is_some() && self.focus == Panel::Main {
                    self.bin = None;
                } else if matches!(self.focus, Panel::Main | Panel::Detail) {
                    self.focus = Panel::Views;
                }
            }
            Action::NextFrequency => {
                self.frequency = (self.frequency + 1) % league::FREQUENCIES.len()
            }
            Action::PrevFrequency => {
                let n = league::FREQUENCIES.len();
                self.frequency = (self.frequency + n - 1) % n;
            }
            Action::ToggleCode if self.view() == View::Single(Analysis::Table) => {
                self.raw_table = !self.raw_table;
                self.main_scroll = 0;
            }
            Action::ToggleCode => {
                self.code = match self.code {
                    Code::Full => Code::Short,
                    Code::Short => Code::Full,
                }
            }
            Action::TogglePunctuation => self.punctuation = !self.punctuation,
            Action::NextReference | Action::PrevReference => {
                self.reference = self.cycle_reference(action == Action::NextReference)
            }
            Action::NextTier | Action::PrevTier => self.step_tier(action == Action::NextTier),
            Action::ToggleShown => {
                if self.focus == Panel::Schemes {
                    if let Some(v) = self.shown.get_mut(self.scheme) {
                        *v = !*v;
                    }
                }
            }
            Action::Remove => self.remove_scheme(),
            Action::Export => self.export(),
            Action::ToggleAll => {
                if self.focus == Panel::Schemes {
                    let all = self.shown.iter().all(|&v| v);
                    for (i, v) in self.shown.iter_mut().enumerate() {
                        *v = !all || i == self.scheme;
                    }
                }
            }
            Action::Sort => {
                if let View::League(_) = self.view() {
                    self.sort = match self.sort {
                        Some((c, false)) if c == self.column => Some((c, true)),
                        Some((c, true)) if c == self.column => None,
                        _ => Some((self.column, false)),
                    };
                }
            }
            Action::Up
            | Action::Down
            | Action::PageUp
            | Action::PageDown
            | Action::Top
            | Action::Bottom => self.step(action),
            Action::Left | Action::Right => self.sideways(action),
        }
    }

    /// 換到指標欄的第 `row` 行：捲動、列游標、排序都歸零。
    pub fn select_view_row(&mut self, row: usize) {
        self.view_row = row;
        self.main_scroll = 0;
        self.main_hscroll = 0;
        self.column = 0;
        self.sort = None;
        self.cursor = (0, 0);
        self.drill = None;
        self.drill_scroll = 0;
        self.query.clear();
        self.bin = None;
    }

    /// 選中第 `i` 個方案（點擊用）。
    pub fn select_scheme(&mut self, i: usize) {
        if i < self.schemes.len() && i != self.scheme {
            self.scheme = i;
            self.detail_scroll = 0;
            self.drill_scroll = 0;
            self.sync_drill();
        }
    }

    /// 打開着的詳情在現在這個方案上沒有那一格（換了方案）：關掉它。
    pub fn sync_drill(&mut self) {
        if self.drill.is_some() && self.drill_doc().is_none() {
            self.drill = None;
            self.drill_scroll = 0;
            self.query.clear();
        }
    }

    /// 點聯賽表的列頭：同 `s`，只是列由點擊決定。
    pub fn sort_by(&mut self, column: usize) {
        self.column = column;
        self.apply(Action::Sort);
    }

    fn step(&mut self, action: Action) {
        let i = Panel::ALL
            .iter()
            .position(|&p| p == self.focus)
            .unwrap_or(2);
        let half = (self.panel_heights[i] / 2).max(1);
        let delta: isize = match action {
            Action::Up => -1,
            Action::Down => 1,
            Action::PageUp => -(half as isize),
            Action::PageDown => half as isize,
            Action::Top => isize::MIN / 2,
            _ => isize::MAX / 2,
        };
        match self.focus {
            Panel::Schemes => {
                let to = clamp_add(self.scheme, delta, self.schemes.len());
                if to != self.scheme {
                    self.scheme = to;
                    self.detail_scroll = 0;
                }
            }
            Panel::Views => {
                let rows = view_rows();
                let items: Vec<usize> = rows
                    .iter()
                    .enumerate()
                    .filter(|(_, r)| matches!(r, ViewRow::Item(_)))
                    .map(|(i, _)| i)
                    .collect();
                let at = items.iter().position(|&i| i == self.view_row).unwrap_or(0);
                let to = clamp_add(at, delta, items.len());
                if to != at {
                    self.select_view_row(items[to]);
                }
            }
            Panel::Main => match self.view() {
                View::League(kind) => {
                    // 游標走的是排好序的那一張表的行。
                    let t = self.league_table(kind);
                    // 選中的方案不在表裏（被移出了）：往下從第一行起，往上從最後一行起。
                    let to = match t.rows.iter().position(|r| r.scheme == self.scheme) {
                        Some(at) => clamp_add(at, delta, t.rows.len()),
                        None if delta > 0 => clamp_add(0, delta - 1, t.rows.len()),
                        None => clamp_add(t.rows.len().saturating_sub(1), delta + 1, t.rows.len()),
                    };
                    if let Some(r) = t.rows.get(to) {
                        let s = r.scheme;
                        self.select_scheme(s);
                    }
                }
                View::Single(a) => {
                    if self.drill.is_some() {
                        self.drill_scroll = clamp_add(self.drill_scroll, delta, usize::MAX / 4);
                        return;
                    }
                    let doc = self.doc(a, 40);
                    match doc.pick {
                        Some(_) => self.cursor.0 = clamp_add(self.cursor.0, delta, doc.pick_rows()),
                        None => {
                            self.main_scroll = clamp_add(self.main_scroll, delta, usize::MAX / 4)
                        }
                    }
                }
            },
            Panel::Detail => {
                self.detail_scroll = clamp_add(self.detail_scroll, delta, usize::MAX / 4);
            }
        }
    }

    fn sideways(&mut self, action: Action) {
        let right = action == Action::Right;
        match self.focus {
            Panel::Main => {
                if let View::League(kind) = self.view() {
                    let n = self.league_table(kind).columns.len();
                    self.column = match right {
                        true => (self.column + 1).min(n.saturating_sub(1)),
                        false => self.column.saturating_sub(1),
                    };
                } else if self.view() == View::Single(Analysis::Continuous) {
                    // 直方圖的游標：第一下停在中間，之後左右走；畫的那一層按箱數夾回來。
                    self.bin = Some(match (self.bin, right) {
                        (None, _) => crate::views::DEFAULT_BINS / 2,
                        (Some(b), true) => b + 1,
                        (Some(b), false) => b.saturating_sub(1),
                    });
                } else if let Some(n) = self
                    .pick_columns()
                    .filter(|&n| n > 1 && self.drill.is_none())
                {
                    // 游標在最右（左）一格時再按，整張表往右（左）捲：游標以外的列也看得到。
                    match (right, self.cursor.1) {
                        (true, c) if c + 1 >= n => self.main_hscroll += HSCROLL_STEP,
                        (false, 0) => {
                            self.main_hscroll = self.main_hscroll.saturating_sub(HSCROLL_STEP)
                        }
                        (true, c) => self.cursor.1 = c + 1,
                        (false, c) => self.cursor.1 = c - 1,
                    }
                } else {
                    // 畫的那一層按表寬夾回來。
                    self.main_hscroll = match right {
                        true => self.main_hscroll + HSCROLL_STEP,
                        false => self.main_hscroll.saturating_sub(HSCROLL_STEP),
                    };
                }
            }
            // 側欄裏 h/l 換欄：方案 ↔ 指標 → 主表。
            Panel::Schemes | Panel::Views if right => self.focus = Panel::Main,
            _ => {}
        }
    }
}

impl App {
    fn say(&mut self, text: impl Into<String>, error: bool) {
        self.message = Some(Message {
            text: text.into(),
            error,
        });
    }

    /// 現在這一頁單方案視圖的文檔（聯賽表與打開了詳情時是 `None`）。
    pub fn current_doc(&self) -> Option<crate::doc::Doc> {
        match self.view() {
            View::Single(a) if self.drill.is_none() => Some(self.doc(a, 40)),
            _ => None,
        }
    }

    /// 單方案視圖裏可點那張表有幾列可停；沒有可點的表是 `None`。
    fn pick_columns(&self) -> Option<usize> {
        match self.view() {
            View::Single(a) => self.doc(a, 40).pick.map(|p| p.columns.len()),
            View::League(_) => None,
        }
    }

    /// 游標那一格落在表的哪一行哪一列（夾在表裏）。
    pub fn cursor_cell(&self, doc: &crate::doc::Doc) -> Option<(usize, usize)> {
        let p = doc.pick.as_ref()?;
        let rows = doc.pick_rows();
        if rows == 0 || p.columns.is_empty() {
            return None;
        }
        let col = p.columns[self.cursor.1.min(p.columns.len() - 1)];
        Some((self.cursor.0.min(rows - 1), col))
    }

    fn open_drill(&mut self) {
        let View::Single(a) = self.view() else { return };
        if self.drill.is_some() {
            return;
        }
        let doc = self.doc(a, 40);
        let Some(cell) = self.cursor_cell(&doc) else {
            return;
        };
        let Some(s) = self.selected() else { return };
        if crate::views::drill(s, a, cell.0, cell.1).is_some() {
            self.drill = Some(cell);
            self.drill_scroll = 0;
            self.query.clear();
        }
    }

    /// 打開了的詳情清單（已按搜索篩過）。
    pub fn drill_doc(&self) -> Option<crate::doc::Doc> {
        let View::Single(a) = self.view() else {
            return None;
        };
        let (row, col) = self.drill?;
        let mut d = crate::views::drill(self.selected()?, a, row, col)?;
        d.filter(&self.query);
        Some(d)
    }

    /// `e`：匯出選中的方案（網站「匯出方案」）。
    fn export(&mut self) {
        if self.busy.is_some() {
            self.say("還有一件在跑，等它跑完", true);
            return;
        }
        let Some(s) = self.selected() else { return };
        if s.source.edited {
            self.say("參數改過還沒重算：先按 c，匯出的數纔對得上參數", true);
            return;
        }
        let request = crate::jobs::Request::Export {
            scheme: Box::new(s.clone()),
            dir: self.export_dir.clone(),
        };
        self.busy = Some(request.label());
        self.request = Some(request);
    }

    /// 下次啓動要記得的：移出聯賽表的方案（按標識符）、打開過的檔。
    pub fn state(&self) -> crate::state::State {
        crate::state::State {
            hidden: self
                .schemes
                .iter()
                .zip(&self.shown)
                .filter(|(_, shown)| !**shown)
                .map(|(s, _)| s.key.clone())
                .collect(),
            opened: self.opened.clone(),
        }
    }

    /// 套上記得的：標識符在 `hidden` 裏的方案移出聯賽表。
    pub fn restore(&mut self, state: &crate::state::State) {
        for (s, shown) in self.schemes.iter().zip(self.shown.iter_mut()) {
            if state.hidden.contains(&s.key) {
                *shown = false;
            }
        }
        self.opened = state.opened.clone();
    }

    /// 從清單裏拿掉選中的方案（只限這一次加進來的：本地、重算；內置的不拿）。
    fn remove_scheme(&mut self) {
        if self.focus != Panel::Schemes {
            return;
        }
        let Some(s) = self.selected() else { return };
        if s.origin == crate::archive::Origin::Builtin {
            self.say("內置方案拿不掉；要它不進聯賽表，按空格", true);
            return;
        }
        if self.busy.is_some() {
            self.say("還有一件在跑，等它跑完", true);
            return;
        }
        let i = self.scheme;
        let name = crate::league::marked_name(s);
        if let Some(p) = s.origin.path() {
            let p = std::path::PathBuf::from(p);
            self.opened.retain(|o| *o != p);
        }
        self.schemes.remove(i);
        self.shown.remove(i);
        self.reference = match self.reference {
            Some(r) if r == i => None,
            Some(r) if r > i => Some(r - 1),
            r => r,
        };
        self.scheme = i.min(self.schemes.len().saturating_sub(1));
        self.drill = None;
        self.detail_scroll = 0;
        self.say(format!("拿掉了 {name}"), false);
    }

    /// 名字或標識符含 `text` 的第一個有連續當量的方案當參考；空的是「不顯示」。
    fn pick_reference(&mut self, text: &str) {
        let q = text.trim().to_lowercase();
        if q.is_empty() {
            self.reference = None;
            self.say("參考方案：不顯示", false);
            return;
        }
        let found = self.schemes.iter().position(|s| {
            crate::views::has_continuous(s)
                && (s.name.to_lowercase().contains(&q) || s.key.to_lowercase().contains(&q))
        });
        match found {
            Some(i) => {
                self.reference = Some(i);
                let name = crate::league::marked_name(&self.schemes[i]);
                self.say(format!("參考方案：{name}"), false);
            }
            None => self.say(
                format!("沒有名字含「{}」又有連續當量的方案", text.trim()),
                true,
            ),
        }
    }

    /// 「方案設置」裏 Enter：開關與選項直接換，其餘開輸入框。
    fn begin_edit(&mut self) {
        if self.busy.is_some() {
            self.say("還有一件在跑：等它跑完再改（不然跑完會蓋掉改的）", true);
            return;
        }
        let field = self.cursor.0;
        let Some(&(_, _, label, kind)) = crate::views::FIELDS.get(field) else {
            return;
        };
        let Some(i) = self.editable() else { return };
        match kind {
            crate::views::FieldKind::Bool | crate::views::FieldKind::Choice(_) => {
                let s = &mut self.schemes[i];
                match crate::views::toggle_field(&mut s.archive.raw, field) {
                    Ok(()) => {
                        s.source.edited = true;
                        let now = crate::views::field_text(&s.archive.raw, field);
                        self.say(format!("{label}改成「{now}」：按 c 重算"), false);
                    }
                    Err(e) => self.say(e, true),
                }
            }
            _ => {
                let text = crate::views::field_text(&self.schemes[i].archive.raw, field);
                self.prompt = Some(Prompt {
                    kind: PromptKind::Edit(field, i),
                    text,
                });
            }
        }
    }

    fn finish_edit(&mut self, field: usize, target: usize, text: &str) {
        let Some(&(_, key, label, _)) = crate::views::FIELDS.get(field) else {
            return;
        };
        if self.busy.is_some() {
            self.say("還有一件在跑：等它跑完再改（不然跑完會蓋掉改的）", true);
            return;
        }
        let i = target;
        let Some(s) = self.schemes.get_mut(i) else {
            return;
        };
        match crate::views::set_field(&mut s.archive.raw, field, text) {
            Ok(()) => {
                // 名字與標識符跟着元數據走（方案欄、聯賽表用的是這兩個）。
                match key {
                    "方案名" if !text.trim().is_empty() => s.name = text.trim().to_string(),
                    "標識符" if !text.trim().is_empty() => s.key = text.trim().to_string(),
                    // 換了碼表下載鏈接：丟掉抓過的那一份，下一次重算照新的鏈接抓。
                    "碼表下載鏈接" => {
                        s.source.table = None;
                        if let crate::archive::Origin::Computed(p) = &s.origin {
                            if p.starts_with("http://") || p.starts_with("https://") || p.is_empty()
                            {
                                s.origin =
                                    crate::archive::Origin::Computed(text.trim().to_string());
                            }
                        }
                    }
                    _ => {}
                }
                s.source.edited = true;
                self.say(format!("{label}改好了：按 c 用新的參數重算"), false);
            }
            Err(e) => self.say(e, true),
        }
    }

    /// 要改的那一份方案的下標：現算的就是它自己；內置與本地存檔先複製一份（不動原來那一行）。
    fn editable(&mut self) -> Option<usize> {
        let s = self.selected()?;
        if let crate::archive::Origin::Computed(_) = s.origin {
            return Some(self.scheme);
        }
        if !crate::jobs::can_recompute(s) {
            let name = s.name.clone();
            self.say(format!("{name} 沒有碼表下載鏈接，改了參數也算不了"), true);
            return None;
        }
        // 這個方案已經有一份複製了：改那一份，不再多一行。
        let copy_key = format!("{}@copy", s.key);
        if let Some(j) = self.schemes.iter().position(|x| x.key == copy_key) {
            self.select_scheme(j);
            return Some(j);
        }
        let mut copy = s.clone();
        let url = s
            .archive
            .meta("碼表下載鏈接")
            .unwrap_or("")
            .trim()
            .to_string();
        copy.origin = crate::archive::Origin::Computed(url);
        copy.group = "重算".into();
        copy.key = copy_key;
        let name = copy.name.clone();
        self.schemes.push(copy);
        self.shown.push(true);
        self.select_scheme(self.schemes.len() - 1);
        self.say(
            format!("內置的{name}不改：複製了一份「{name}（重算）」，改的是這一份"),
            false,
        );
        Some(self.scheme)
    }

    fn start_search(&mut self) {
        if self.view() == View::Single(Analysis::Continuous) && self.drill.is_none() {
            self.focus = Panel::Main;
            self.prompt = Some(Prompt {
                kind: PromptKind::Reference,
                text: String::new(),
            });
            return;
        }
        let searchable = self.drill.is_some() || self.view() == View::Single(Analysis::Table);
        if !searchable {
            self.say(
                "先按 Enter 打開一格的詳情清單，或到「碼表解析」，再按 / 搜索",
                true,
            );
            return;
        }
        self.focus = Panel::Main;
        self.prompt = Some(Prompt {
            kind: PromptKind::Search,
            text: self.query.clone(),
        });
    }

    fn recompute(&mut self) {
        if self.busy.is_some() {
            self.say("還有一件在跑，等它跑完", true);
            return;
        }
        let Some(s) = self.selected() else { return };
        if !crate::jobs::can_recompute(s) {
            self.say(
                format!("{} 沒有碼表下載鏈接，也不是本地碼表，算不了", s.name),
                true,
            );
            return;
        }
        let request = crate::jobs::Request::Recompute {
            index: self.scheme,
            scheme: Box::new(s.clone()),
            sampling: self.sampling,
        };
        self.busy = Some(request.label());
        self.request = Some(request);
    }

    /// 輸入框開着時的一個鍵。
    pub fn type_key(&mut self, t: Typed) {
        let Some(p) = self.prompt.as_mut() else {
            return;
        };
        match t {
            Typed::Char(c) if !c.is_control() => p.text.push(c),
            Typed::Char(_) => {}
            Typed::Backspace => {
                p.text.pop();
            }
            Typed::Enter => {
                let p = self.prompt.take().expect("開着");
                if let PromptKind::Edit(field, target) = p.kind {
                    self.finish_edit(field, target, &p.text);
                    return;
                }
                if p.kind == PromptKind::Reference {
                    self.pick_reference(&p.text);
                    return;
                }
                if p.kind == PromptKind::Open {
                    let path = expand_home(p.text.trim());
                    if path.as_os_str().is_empty() {
                        return;
                    }
                    if self.busy.is_some() {
                        self.say("還有一件在跑，等它跑完", true);
                        return;
                    }
                    let request = crate::jobs::Request::Open {
                        path,
                        sampling: self.sampling,
                    };
                    self.busy = Some(request.label());
                    self.request = Some(request);
                }
                return;
            }
            Typed::Esc => {
                let p = self.prompt.take().expect("開着");
                if p.kind == PromptKind::Search {
                    self.query.clear();
                    self.drill_scroll = 0;
                    self.main_scroll = 0;
                }
                return;
            }
        }
        if let Some(p) = &self.prompt {
            if p.kind == PromptKind::Search {
                self.query = p.text.clone();
                self.drill_scroll = 0;
                self.main_scroll = 0;
            }
        }
    }

    /// 在跑的活報一步。
    pub fn progress(&mut self, step: &str) {
        if let Some(b) = &mut self.busy {
            let head = b.split(" · ").next().unwrap_or("").to_string();
            *b = format!("{head} · {step}");
        }
    }

    /// 活跑完了。
    pub fn finish(&mut self, outcome: crate::jobs::Outcome) {
        use crate::jobs::Outcome;
        self.busy = None;
        match outcome {
            Outcome::Replace {
                index,
                scheme,
                note,
            } => {
                if let Some(slot) = self.schemes.get_mut(index) {
                    *slot = *scheme;
                }
                self.say(note, false);
            }
            Outcome::Add {
                scheme,
                note,
                opened,
            } => {
                if let Some(p) = opened {
                    if !self.opened.contains(&p) {
                        self.opened.push(p);
                    }
                }
                // 同一張新碼表又算了一次：換掉上次那一行，不疊一行一樣的。
                let same = self.schemes.iter().position(|x| {
                    x.key == scheme.key && matches!(x.origin, crate::archive::Origin::Computed(_))
                });
                let at = match same {
                    Some(j) => {
                        self.schemes[j] = *scheme;
                        j
                    }
                    None => {
                        self.schemes.push(*scheme);
                        self.shown.push(true);
                        self.schemes.len() - 1
                    }
                };
                self.select_scheme(at);
                self.say(note, false);
            }
            Outcome::Done(note) => self.say(note, false),
            Outcome::Failed(e) => self.say(e, true),
        }
    }

    /// 參考方案輪一格：有連續當量的方案照清單序，最後是「不顯示」。
    fn cycle_reference(&self, forward: bool) -> Option<usize> {
        let mut options: Vec<Option<usize>> = self
            .schemes
            .iter()
            .enumerate()
            .filter(|(_, s)| crate::views::has_continuous(s))
            .map(|(i, _)| Some(i))
            .collect();
        options.push(None);
        let at = options
            .iter()
            .position(|o| *o == self.reference)
            .unwrap_or(0);
        let n = options.len();
        options[if forward {
            (at + 1) % n
        } else {
            (at + n - 1) % n
        }]
    }

    /// 簡碼檔位輪一格：只在這個方案（與參考方案）都有的檔位之間走，沒有空按。
    fn step_tier(&mut self, forward: bool) {
        let Some(s) = self.selected() else { return };
        let reference = self.reference.and_then(|i| self.schemes.get(i));
        let options = crate::views::comparable_tiers(s, self.frequency_name(), reference);
        // 現在生效的那一檔：想要的那檔在不在，不在就退到「全部」或第一檔（同網站）。
        let all = crate::views::TIERS.len() - 1;
        let at = options
            .iter()
            .position(|&t| t == self.tier)
            .or_else(|| options.iter().position(|&t| t == all))
            .unwrap_or(0);
        let n = options.len();
        self.tier = options[if forward {
            (at + 1) % n
        } else {
            (at + n - 1) % n
        }];
    }

    /// 選中方案的單方案視圖。`bins` 是連續當量直方圖的箱數（隨屏寬）。
    pub fn doc(&self, analysis: Analysis, bins: usize) -> crate::doc::Doc {
        use crate::views;
        let Some(s) = self.selected() else {
            return crate::doc::Doc::default();
        };
        match analysis {
            Analysis::Settings => views::scheme_settings(s),
            Analysis::Table => views::code_table(s, &self.query, self.raw_table),
            Analysis::Static => views::static_duplicates(s),
            Analysis::Dynamic => views::dynamic_selection(s),
            Analysis::Candidates => views::maximum_candidates(s),
            Analysis::Speed => views::speed_equivalent(s),
            Analysis::ShortCode => views::short_code_efficiency(s),
            Analysis::Heatmap => views::heatmap(s, self.code == Code::Short, self.punctuation),
            Analysis::Continuous => views::continuous(
                s,
                views::ContinuousChoice {
                    frequency: self.frequency_name(),
                    tier: self.tier,
                    reference: self.reference.and_then(|i| self.schemes.get(i)),
                    bins,
                    sampling: (self.sampling.window, self.sampling.samples),
                    bin: self.bin,
                },
            ),
        }
    }
}

/// 單方案視圖按一下 h/l 橫向捲幾格。
pub const HSCROLL_STEP: usize = 8;

/// 在 `options` 裏往前／後走一格；`at` 不在裏面時走到它前／後最近的那一個。
fn step_in(options: &[usize], at: usize, forward: bool) -> usize {
    match options.iter().position(|&o| o == at) {
        Some(i) if forward => options[(i + 1) % options.len()],
        Some(i) => options[(i + options.len() - 1) % options.len()],
        None if forward => options
            .iter()
            .copied()
            .find(|&o| o > at)
            .unwrap_or(options[0]),
        None => options
            .iter()
            .rev()
            .copied()
            .find(|&o| o < at)
            .unwrap_or(options[options.len() - 1]),
    }
}

/// 開頭的 `~` 換成家目錄。
fn expand_home(path: &str) -> std::path::PathBuf {
    if let Some(rest) = path
        .strip_prefix("~/")
        .or_else(|| (path == "~").then_some(""))
    {
        if let Some(home) = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE")) {
            return std::path::PathBuf::from(home).join(rest);
        }
    }
    std::path::PathBuf::from(path)
}

/// `at + delta`，夾在 `0..len` 裏。
fn clamp_add(at: usize, delta: isize, len: usize) -> usize {
    if len == 0 {
        return 0;
    }
    let to = at as isize + delta;
    to.clamp(0, len as isize - 1) as usize
}
