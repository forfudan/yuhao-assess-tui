//! 單方案視圖的「文檔」：一串塊。核心排好每一個數，終端那一層只管擺。

/// 對齊。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Align {
    Left,
    Right,
    Center,
}

/// 字的語氣，終端那一層換成顏色。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    Normal,
    Dim,
    Heading,
    Warn,
    /// 簡碼效率的五檔色：從好到壞。
    Grade(Grade),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Grade {
    VeryLow,
    Low,
    Medium,
    High,
    VeryHigh,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Cell {
    pub text: String,
    pub tone: Tone,
}

impl Cell {
    pub fn new(text: impl Into<String>) -> Cell {
        Cell {
            text: text.into(),
            tone: Tone::Normal,
        }
    }
    pub fn toned(text: impl Into<String>, tone: Tone) -> Cell {
        Cell {
            text: text.into(),
            tone,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Table {
    pub columns: Vec<(String, Align)>,
    pub rows: Vec<Vec<Cell>>,
}

/// 一顆鍵帽。
#[derive(Debug, Clone, PartialEq)]
pub struct Key {
    pub label: String,
    /// `1.6%` 這樣的一行；這顆鍵沒按過就是 `None`。
    pub value: Option<String>,
    /// 原始頻率（0..1），決定字色。
    pub frequency: f64,
    /// 背景濃度：`min(sqrt(freq% / 10), 1.5)`。
    pub intensity: f64,
    /// 佔幾列（空格鍵佔六列）；`0` 是空位。
    pub span: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Palette {
    /// 全碼：藍。
    Blue,
    /// 出簡：橙。
    Orange,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Keyboard {
    pub rows: Vec<Vec<Key>>,
    pub palette: Palette,
}

/// 直方圖的一箱。
#[derive(Debug, Clone, PartialEq)]
pub struct Bin {
    pub lower: f64,
    pub upper: f64,
    pub center: f64,
    /// 平滑後的佔比。
    pub share: f64,
    /// 參考方案正態曲線在這一箱的機率質量。
    pub reference: Option<f64>,
    /// 中心在 90% VaR 以上：紅色那一成。
    pub tail: bool,
    /// 這一箱的原始樣本數（平滑前）。
    pub count: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Histogram {
    pub bins: Vec<Bin>,
    pub min: f64,
    pub max: f64,
    /// （標籤, 值）：平均數、中位數、90% VaR、90% CVaR。
    pub markers: Vec<(String, f64)>,
    /// 游標停在哪一箱（網站滑鼠懸停的那一箱）。
    pub cursor: Option<usize>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Block {
    Text(String, Tone),
    /// 一行選項：`標籤：[甲] 乙 丙`，後面帶換它的鍵。
    Choice {
        label: String,
        options: Vec<String>,
        chosen: Option<usize>,
        keys: String,
    },
    Table(Table),
    Keyboard(Keyboard),
    Histogram(Histogram),
    Blank,
}

/// 文檔裏可以點的那張表：游標走它的資料行，在 `columns` 這幾列之間左右移。
#[derive(Debug, Clone, PartialEq)]
pub struct Pick {
    /// `blocks` 裏那張表的下標。
    pub block: usize,
    /// 游標能停的列（表的列下標）。
    pub columns: Vec<usize>,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Doc {
    pub blocks: Vec<Block>,
    /// 有一張表可以點（按 Enter 看那一格的詳情）。
    pub pick: Option<Pick>,
    /// 彈出的清單：按 `y` 複製的那一段字。
    pub copy: Option<String>,
}

impl Doc {
    pub fn text(&mut self, s: impl Into<String>) {
        self.blocks.push(Block::Text(s.into(), Tone::Normal));
    }
    pub fn dim(&mut self, s: impl Into<String>) {
        self.blocks.push(Block::Text(s.into(), Tone::Dim));
    }
    pub fn heading(&mut self, s: impl Into<String>) {
        self.blocks.push(Block::Text(s.into(), Tone::Heading));
    }
    pub fn warn(&mut self, s: impl Into<String>) {
        self.blocks.push(Block::Text(s.into(), Tone::Warn));
    }
    pub fn blank(&mut self) {
        self.blocks.push(Block::Blank);
    }
    pub fn push(&mut self, b: Block) {
        self.blocks.push(b);
    }
    /// 放一張可以點的表。
    pub fn push_pick(&mut self, t: Table, columns: Vec<usize>) {
        self.pick = Some(Pick {
            block: self.blocks.len(),
            columns,
        });
        self.blocks.push(Block::Table(t));
    }
    /// 可以點的那張表有幾行。
    pub fn pick_rows(&self) -> usize {
        match self.pick.as_ref().and_then(|p| self.blocks.get(p.block)) {
            Some(Block::Table(t)) => t.rows.len(),
            _ => 0,
        }
    }
    /// 只留任一格含 `query` 的表行（大小寫不分）。說明文字照舊。
    pub fn filter(&mut self, query: &str) {
        let q = query.to_lowercase();
        if q.is_empty() {
            return;
        }
        for b in &mut self.blocks {
            if let Block::Table(t) = b {
                t.rows
                    .retain(|r| r.iter().any(|c| c.text.to_lowercase().contains(&q)));
            }
        }
    }
}
