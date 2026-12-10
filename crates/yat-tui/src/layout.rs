//! 一幀的佈局。**一幀只算一次**，繪製、點擊、事件迴圈三邊共用這一份
//! （算在三處，三處遲早差一行，點擊就落到錯的字上）。

use ratatui::layout::Rect;

/// 每個面板畫在哪：畫完記下來，點擊按記錄查，事件處理裏不重算佈局。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Seats {
    pub schemes: Rect,
    pub views: Rect,
    pub main: Rect,
    pub detail: Rect,
    pub status: Rect,
    /// 聯賽表畫在哪：表頭一行、每一行對應的方案、每一列的橫向範圍。
    pub league: Option<LeagueSeats>,
    /// 單方案視圖裏可點那張表的格：（y, 起 x, 止 x（不含）, 表的行, 表的列）。
    pub cells: Vec<(u16, u16, u16, usize, usize)>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LeagueSeats {
    pub header_y: u16,
    /// （行的 y, 方案下標）。
    pub rows: Vec<(u16, usize)>,
    /// （起, 止（不含）, 數據列下標）。
    pub columns: Vec<(u16, u16, usize)>,
}

/// 指標欄要的高度：18 行內容加上下兩條邊。
pub const VIEWS_HEIGHT: u16 = 20;

pub fn seats(area: Rect) -> Seats {
    let status = Rect::new(
        area.x,
        area.bottom().saturating_sub(1),
        area.width,
        1.min(area.height),
    );
    let body = Rect::new(area.x, area.y, area.width, area.height.saturating_sub(1));
    // 左欄：方案名最長五個字，加游標、邊框，二十二格夠；窄屏讓給主表。
    let left_w = match body.width {
        w if w >= 100 => 24,
        w if w >= 70 => 20,
        w => (w / 4).max(12).min(w),
    };
    let left = Rect::new(body.x, body.y, left_w, body.height);
    let right = Rect::new(body.x + left_w, body.y, body.width - left_w, body.height);
    let views_h = VIEWS_HEIGHT
        .min(left.height / 2 + left.height % 2)
        .max(3.min(left.height));
    let views_h = if left.height >= VIEWS_HEIGHT + 8 {
        VIEWS_HEIGHT
    } else {
        views_h
    };
    let schemes = Rect::new(left.x, left.y, left.width, left.height - views_h);
    let views = Rect::new(left.x, left.y + schemes.height, left.width, views_h);
    // 詳情欄：高屏給九行，矮屏收到五行，再矮就不要了。
    let detail_h = match right.height {
        h if h >= 36 => 10,
        h if h >= 20 => 7,
        _ => 0,
    };
    let main = Rect::new(right.x, right.y, right.width, right.height - detail_h);
    let detail = Rect::new(right.x, right.y + main.height, right.width, detail_h);
    Seats {
        schemes,
        views,
        main,
        detail,
        status,
        league: None,
        cells: Vec::new(),
    }
}
