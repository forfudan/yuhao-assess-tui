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
}

#[derive(Debug, Clone, PartialEq)]
pub struct Histogram {
    pub bins: Vec<Bin>,
    pub min: f64,
    pub max: f64,
    /// （標籤, 值）：平均數、中位數、90% VaR、90% CVaR。
    pub markers: Vec<(String, f64)>,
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

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Doc {
    pub blocks: Vec<Block>,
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
}
