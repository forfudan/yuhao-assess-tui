//! 亂按：每個綁定的鍵、輸入框裏打字與刪字，在幾種屏幕大小上各按幾千下，每一下都畫一幀。
//! 只要不 panic、狀態不出界。種子固定，紅了可以重現。

mod common;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use yat_tui::keys::Key;

/// 一個有碼表的方案（玩具碼表現算），好讓詳情清單、碼表解析有真東西可畫。
fn with_a_table() -> yat_core::app::App {
    let data = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data");
    let inputs = yat_core::inputs::load(|n| std::fs::read(data.join(n)).ok()).unwrap();
    let table =
        "的\td\n的\tdeee\n一\ty\n一\tyyyy\n有\ty\n有\tyfff\n是\ts\n是\tsfgh\n他\tt\n他\ttbbb\n";
    let mut config = yat_core::jsonc::parse(yat_core::load::SCHEME_TEMPLATE).unwrap();
    config["元數據"]["碼表下載鏈接"] = "https://example.test/t.txt".into();
    // 抽樣參數的型別在算法庫裏；從 App 的缺省值改，免得這個測試程序也依賴它。
    let mut options = common::app().sampling;
    options.window = 5;
    options.samples = 50;
    let s = yat_core::load::from_table(
        table.as_bytes(),
        &config,
        "toy",
        "toy.txt",
        &inputs,
        Some(options),
        &mut |_| {},
    )
    .unwrap();
    let mut app = common::app();
    app.schemes.insert(0, s);
    app.shown.insert(0, true);
    app
}

#[test]
fn random_keys_never_panic() {
    let mut keys: Vec<Key> = yat_tui::keys::bindings()
        .into_iter()
        .map(|(k, _)| k)
        .collect();
    // 輸入框裏打的字與刪字、確定、取消。
    keys.extend([
        Key::Char('的'),
        Key::Char('y'),
        Key::Char('0'),
        Key::Backspace,
        Key::Enter,
        Key::Esc,
    ]);
    // `q` 與 C-c 會退出：照按，按到就重開一個。
    let mut seed: u64 = 20261210;
    let mut next = || {
        seed = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (seed >> 33) as usize
    };
    for (w, h) in [(120u16, 40u16), (80, 24), (40, 12), (200, 60)] {
        let mut app = with_a_table();
        let mut buf = Buffer::empty(Rect::new(0, 0, w, h));
        for _ in 0..500 {
            let k = keys[next() % keys.len()];
            yat_tui::keys::dispatch(&mut app, k);
            // 交出的活不跑（離屏不聯網），當作立刻失敗。
            if app.request.take().is_some() {
                app.finish(yat_core::jobs::Outcome::Failed("測試裏不跑".into()));
            }
            app.clipboard = None;
            if app.quit {
                app = with_a_table();
            }
            yat_tui::draw::draw(&mut buf, &mut app);
            assert!(app.scheme < app.schemes.len());
            assert_eq!(app.shown.len(), app.schemes.len());
            assert!(app.reference.is_none_or(|r| r < app.schemes.len()));
        }
    }
}
