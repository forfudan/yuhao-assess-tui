//! **不開終端畫一幀成字串**。單元測試、CI 冒煙測試、Homebrew formula 的
//! `test do` 都靠它：沒有它既測不了畫面，也沒法誠實地打包。

use ratatui::backend::TestBackend;
use ratatui::Terminal;
use yat_core::app::App;

use crate::keys::Key;
use crate::width::drawn_width;

/// 按 `keys` 一個個鍵按下去（每兩鍵之間都畫一幀，與真的事件迴圈同序），
/// 最後畫一幀成字串。按鍵交出的活（重算、打開檔）有 `env` 就當場同步跑完，
/// 沒有就丟掉。
pub fn shot(
    app: &mut App,
    keys: &[Key],
    width: u16,
    height: u16,
    env: Option<&yat_core::jobs::Env>,
) -> String {
    let mut terminal = Terminal::new(TestBackend::new(width, height)).expect("緩衝上的終端");
    for &k in keys {
        terminal
            .draw(|f| {
                crate::draw::draw(f.buffer_mut(), app);
            })
            .expect("畫一幀");
        crate::keys::dispatch(app, k);
        if let Some(request) = app.request.take() {
            match env {
                Some(env) => {
                    let outcome = env.run(request, &mut |_| {});
                    app.finish(outcome);
                }
                None => app.busy = None,
            }
        }
        app.clipboard = None;
    }
    // 最後一幀讀**畫出來的那一份緩衝**，不讀測試後端：後端只收到差量，又不知道
    // 歧義寬的字蓋住了旁邊標 `skip` 的那一格，上一幀的字會從那一格漏出來——
    // 真的終端裏那一格已經被寬字蓋掉了。
    let mut buf = ratatui::buffer::Buffer::empty(ratatui::layout::Rect::new(0, 0, width, height));
    crate::draw::draw(&mut buf, app);
    buffer_to_text(&buf)
}

/// 已畫的緩衝讀成字。**按 [`drawn_width`] 走**：格子是 ratatui 擺的，
/// 寬字後面那一格它留作空白，照抄出來每兩個漢字之間就多一個空格。
pub fn buffer_to_text(buffer: &ratatui::buffer::Buffer) -> String {
    let mut out = String::new();
    for y in 0..buffer.area.height {
        let mut row = String::new();
        let mut x = 0;
        while x < buffer.area.width {
            let symbol = buffer[(x, y)].symbol();
            row.push_str(symbol);
            x += drawn_width(symbol).max(1) as u16;
        }
        out.push_str(row.trim_end());
        out.push('\n');
    }
    out
}
