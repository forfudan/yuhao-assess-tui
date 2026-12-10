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

/// 單個方案的七項分析。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Analysis {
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
    pub const ALL: [Analysis; 7] = [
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
        match action {
            Action::Quit => self.quit = true,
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
                }
            }
            Action::Back => {
                if matches!(self.focus, Panel::Main | Panel::Detail) {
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
    }

    /// 選中第 `i` 個方案（點擊用）。
    pub fn select_scheme(&mut self, i: usize) {
        if i < self.schemes.len() && i != self.scheme {
            self.scheme = i;
            self.detail_scroll = 0;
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
                View::Single(_) => {
                    self.main_scroll = clamp_add(self.main_scroll, delta, usize::MAX / 4);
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
            Analysis::Static => views::static_duplicates(s),
            Analysis::Dynamic => {
                views::dynamic_selection(s, self.frequency, self.code == Code::Short)
            }
            Analysis::Candidates => views::maximum_candidates(s),
            Analysis::Speed => views::speed_equivalent(s, self.frequency, self.code == Code::Short),
            Analysis::ShortCode => views::short_code_efficiency(s),
            Analysis::Heatmap => views::heatmap(s, self.code == Code::Short, self.punctuation),
            Analysis::Continuous => views::continuous(
                s,
                views::ContinuousChoice {
                    frequency: self.frequency_name(),
                    tier: self.tier,
                    reference: self.reference.and_then(|i| self.schemes.get(i)),
                    bins,
                },
            ),
        }
    }
}

/// 單方案視圖按一下 h/l 橫向捲幾格。
pub const HSCROLL_STEP: usize = 8;

/// `at + delta`，夾在 `0..len` 裏。
fn clamp_add(at: usize, delta: isize, len: usize) -> usize {
    if len == 0 {
        return 0;
    }
    let to = at as isize + delta;
    to.clamp(0, len as isize - 1) as usize
}
