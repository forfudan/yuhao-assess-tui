//! 版本字串：發布構建（`YAT_RELEASE`）只寫版本號；平常的構建帶上提交號，
//! 免得一個開發版冒充發布版。

fn main() {
    println!("cargo:rerun-if-env-changed=YAT_RELEASE");
    println!("cargo:rerun-if-changed=../../.git/HEAD");
    // 新提交不動 HEAD 本身，動的是它指向的那個 ref。
    if let Ok(head) = std::fs::read_to_string("../../.git/HEAD") {
        if let Some(r) = head.trim().strip_prefix("ref: ") {
            println!("cargo:rerun-if-changed=../../.git/{r}");
        }
    }
    let version = std::env::var("CARGO_PKG_VERSION").unwrap();
    let full = if std::env::var_os("YAT_RELEASE").is_some() {
        version
    } else {
        let rev = std::process::Command::new("git")
            .args(["rev-parse", "--short", "HEAD"])
            .output()
            .ok()
            .filter(|o| o.status.success())
            .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string());
        match rev {
            Some(r) if !r.is_empty() => format!("{version}-dev+{r}"),
            _ => format!("{version}-dev"),
        }
    };
    println!("cargo:rustc-env=YAT_VERSION={full}");
}
