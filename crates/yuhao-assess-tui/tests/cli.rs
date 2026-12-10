//! 命令行：`--format` 不開界面印結果；`--shot` 不碰狀態檔。

use std::path::PathBuf;
use std::process::Command;

const TOY: &str = "的\td\n的\tdeee\n一\ty\n一\tyyyy\n是\ts\n是\tsfgh\n不\tb\n不\tbiii\n";

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("yat-cli-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn yat() -> Command {
    let mut c = Command::new(env!("CARGO_BIN_EXE_yuhao-assess-tui"));
    c.env("NO_COLOR", "1");
    c
}

#[test]
fn format_prints_sorted_results_like_the_website_cli() {
    let dir = scratch("format");
    std::fs::write(dir.join("toy.txt"), TOY).unwrap();
    let template = yat().arg("--scheme-template").output().unwrap().stdout;
    std::fs::write(dir.join("toy.jsonc"), template).unwrap();
    let out = yat()
        .args(["--format=table", "--window=5", "--samples=20"])
        .arg(dir.join("toy.txt"))
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let text = String::from_utf8(out.stdout).unwrap();
    let paths: Vec<&str> = text
        .lines()
        .map(|l| l.split('\t').next().unwrap())
        .collect();
    let mut sorted = paths.clone();
    sorted.sort_by(|a, b| a.encode_utf16().cmp(b.encode_utf16()));
    assert_eq!(paths, sorted, "按路徑排");
    assert!(text.contains("碼表元數據.總字符數\t4\n"), "{text}");
    assert!(text.contains("測評結果.靜態重碼分析.GB2312.全碼重碼組數\t0\n"));
    // json 寫進檔。
    let file = dir.join("out.json");
    let status = yat()
        .args(["--format=json", "--window=5", "--samples=20"])
        .arg(format!("--output={}", file.display()))
        .arg(dir.join("toy.txt"))
        .status()
        .unwrap();
    assert!(status.success());
    let v: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&file).unwrap()).unwrap();
    assert_eq!(v["碼表元數據"]["總字符數"], 4);
    // 沒有碼表：報錯，退出碼 2。
    let none = yat().arg("--format=json").output().unwrap();
    assert_eq!(none.status.code(), Some(2));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn shots_never_touch_the_state_file() {
    let dir = scratch("state");
    let out = yat()
        .env("XDG_CONFIG_HOME", &dir)
        .args(["--shot=80x24", "--keys=1 "])
        .output()
        .unwrap();
    assert!(out.status.success());
    assert!(!dir.join("yuhao-assess-tui").exists(), "離屏畫圖寫了狀態檔");
    let _ = std::fs::remove_dir_all(&dir);
}
