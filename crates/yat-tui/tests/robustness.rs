//! 審閱找出來的幾條：矮屏、使用者給的怪存檔、控制字元、檔位空按。

mod common;

fn shot_of(app: &mut yat_core::app::App, keys: &str, w: u16, h: u16) -> String {
    yat_tui::offscreen::shot(app, &yat_tui::keys::parse(keys).unwrap(), w, h, None)
}

#[test]
fn every_small_size_draws_without_panicking() {
    for w in (20..=40u16).step_by(2) {
        for h in 8..=18u16 {
            for keys in ["", "2G", "2Gkk", "2jjjjjjj", "4G", "?"] {
                shot_of(&mut common::app(), keys, w, h);
            }
        }
    }
}

fn local(json: &str) -> yat_core::archive::Scheme {
    let dir = std::env::temp_dir().join(format!("yat-robust-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join(format!("{}.json", json.len()));
    std::fs::write(&path, json).unwrap();
    let s = yat_core::load::local(&path).unwrap();
    let _ = std::fs::remove_file(&path);
    s
}

#[test]
fn non_ascii_metadata_and_control_characters_are_safe() {
    let weird = local(
        r#"{"元數據":{"方案名":"Tab\there\u001b[31mRED","描述":"a\nb\u001b[2J","更新時間":"2025年11月30日"},"碼表元數據":{"哈希值":"雜湊雜湊雜湊雜湊雜湊雜湊雜湊"}}"#,
    );
    let mut app = common::app();
    app.schemes.insert(0, weird);
    let frame = shot_of(&mut app, "", 120, 40);
    assert!(!frame.contains('\u{1b}'), "轉義字元進了畫面");
    assert!(!frame.contains('\t'));
    // 只取前十個字，按字切，不按字節切。
    assert!(frame.contains("更新 2025年11月30"));
}

#[test]
fn tier_presses_never_land_on_a_missing_tier() {
    let mut app = common::app();
    // 指標欄到「連續當量」：靈明（對卿雲）只有 25／50／100／全部 四檔。
    let frame = |app: &mut yat_core::app::App, k: &str| {
        shot_of(app, k, 100, 30)
            .lines()
            .find(|l| l.contains("簡碼檔位"))
            .map(str::to_string)
            .unwrap()
    };
    assert!(frame(&mut app, "2Gkk").contains("[全部]"));
    assert!(frame(&mut app, "[").contains("[前 100]"));
    assert!(frame(&mut app, "]").contains("[全部]"));
    assert!(frame(&mut app, "]").contains("[前 25]"));
}
