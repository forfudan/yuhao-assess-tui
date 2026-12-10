//! `yuhao-assess-tui`（短名 `yat`）：宇浩測評的終端版。

use std::path::PathBuf;
use std::process::ExitCode;

const VERSION: &str = env!("YAT_VERSION");

const HELP: &str = "\
yuhao-assess-tui — 宇浩測評的終端版

用法：
  yuhao-assess-tui [選項] [方案.json …]

  不帶檔：比較二進制自帶的方案存檔（與宇浩測評網站的內置方案同一份）。
  方案.json：再加上這幾份方案存檔（網站「匯出方案」得到的那種），標成「本地」。
  碼表.txt（.tsv .csv .yaml）：現算六項測評與連續當量，標成「重算」；
    方案配置用 --scheme 給，或放在碼表旁邊同名的 .jsonc／.json。不寫回任何檔。

  在界面裏按 c 重算選中的方案：內置方案按「碼表下載鏈接」抓碼表（要聯網，只留在
  記憶體裏），本地碼表重讀碼表與配置；按 o 打開別的方案存檔或碼表。

選項：
  --shot=寬x高        不開終端，畫一幀印到標準輸出（如 --shot=120x40）
  --keys=按鍵         配合 --shot，先按這些鍵（\\{tab} \\{enter} \\{esc} \\{c-d} …）
  --ambiguous=MODE    歧義寬度的字：auto（問終端，默認）／wide／narrow
  --scheme=配置       碼表的方案配置（JSONC：與存檔同形，少「測評結果」）
  --scheme-template   印一份方案配置模板
  --window=字數       重算連續當量的窗口長度（2–1000，默認 100，與存檔可比）
  --samples=次數      重算連續當量的抽樣次數（1–200000，默認 20000）
  --format=json|table 不開界面：算碼表、把結果印出來（同網站 CLI：鍵排序；table 是
                      `路徑<TAB>值` 一行一項）。要正好一張碼表
  --output=檔         配合 --format，寫進這個檔而不是標準輸出
  --data-dir=目錄     改讀這個目錄的 schemes.json、schemes/*.json 與 assess/*
                      （也可以設環境變量 YAT_DATA_DIR）
  -V, --version       版本
  -h, --help          這一段

環境變量：NO_COLOR 設了就不上色；YAT_DATA_DIR 同 --data-dir。

記得的東西（移出聯賽表的方案、按 o 打開過的檔）在 ~/.config/yuhao-assess-tui/state.json，
下次啓動重開；--shot 與 --format 不讀也不寫它。按 e 匯出的方案 JSON 寫到當前目錄。

在界面裏按 ? 看全部按鍵。
";

struct Args {
    shot: Option<(u16, u16)>,
    keys: String,
    ambiguous: String,
    data_dir: Option<PathBuf>,
    scheme: Option<PathBuf>,
    sampling: yuhao_metrics_core::continuous::SamplingOptions,
    files: Vec<PathBuf>,
    /// `--format`：`Some(true)` 是 table，`Some(false)` 是 json。
    format: Option<bool>,
    output: Option<PathBuf>,
}

fn parse_args() -> Result<Option<Args>, String> {
    let mut a = Args {
        shot: None,
        keys: String::new(),
        ambiguous: "auto".into(),
        data_dir: std::env::var_os("YAT_DATA_DIR").map(PathBuf::from),
        scheme: None,
        sampling: Default::default(),
        files: Vec::new(),
        format: None,
        output: None,
    };
    for arg in std::env::args().skip(1) {
        if arg == "-V" || arg == "--version" {
            println!("yuhao-assess-tui {VERSION}");
            return Ok(None);
        } else if arg == "-h" || arg == "--help" {
            print!("{HELP}");
            return Ok(None);
        } else if let Some(v) = arg.strip_prefix("--shot=") {
            let (w, h) = v.split_once('x').ok_or("--shot 要寫成 寬x高，如 120x40")?;
            let w: u16 = w.parse().map_err(|_| "--shot 的寬不是數")?;
            let h: u16 = h.parse().map_err(|_| "--shot 的高不是數")?;
            if w < 20 || h < 8 {
                return Err("--shot 至少 20x8".into());
            }
            a.shot = Some((w, h));
        } else if let Some(v) = arg.strip_prefix("--keys=") {
            a.keys = v.to_string();
        } else if let Some(v) = arg.strip_prefix("--ambiguous=") {
            if !matches!(v, "auto" | "wide" | "narrow") {
                return Err(format!("--ambiguous 只認 auto／wide／narrow，不認 {v}"));
            }
            a.ambiguous = v.to_string();
        } else if arg == "--scheme-template" {
            print!("{}", yat_core::load::SCHEME_TEMPLATE);
            return Ok(None);
        } else if let Some(v) = arg.strip_prefix("--window=") {
            a.sampling.window = v
                .parse()
                .ok()
                .filter(|n| (2..=1_000).contains(n))
                .ok_or("--window 要是 2 到 1000 的整數")?;
        } else if let Some(v) = arg.strip_prefix("--samples=") {
            a.sampling.samples = v
                .parse()
                .ok()
                .filter(|n| (1..=200_000).contains(n))
                .ok_or("--samples 要是 1 到 200000 的整數")?;
        } else if let Some(v) = arg.strip_prefix("--scheme=") {
            a.scheme = Some(PathBuf::from(v));
        } else if let Some(v) = arg.strip_prefix("--format=") {
            a.format = Some(match v {
                "json" => false,
                "table" => true,
                _ => return Err(format!("--format 只認 json／table，不認 {v}")),
            });
        } else if let Some(v) = arg.strip_prefix("--output=") {
            a.output = Some(PathBuf::from(v));
        } else if let Some(v) = arg.strip_prefix("--data-dir=") {
            a.data_dir = Some(PathBuf::from(v));
        } else if arg.starts_with('-') {
            return Err(format!("不認得的選項 {arg}（--help 看用法）"));
        } else {
            a.files.push(PathBuf::from(arg));
        }
    }
    Ok(Some(a))
}

/// 抓一個網址（碼表）。只認 http(s)，一分鐘逾時，最多 64 MB。
fn download(url: &str) -> Result<Vec<u8>, String> {
    use std::io::Read;
    if !(url.starts_with("https://") || url.starts_with("http://")) {
        return Err("只認 http(s) 網址".into());
    }
    let agent = ureq::AgentBuilder::new()
        .timeout(std::time::Duration::from_secs(60))
        .user_agent(concat!("yuhao-assess-tui/", env!("CARGO_PKG_VERSION")))
        .build();
    let response = agent.get(url).call().map_err(|e| match e {
        ureq::Error::Status(code, _) => format!("伺服器回 {code}"),
        ureq::Error::Transport(t) => t.to_string(),
    })?;
    const LIMIT: u64 = 64 << 20;
    let mut bytes = Vec::new();
    response
        .into_reader()
        .take(LIMIT + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| e.to_string())?;
    // 截斷的碼表解析得出一部分、雜湊又對不上，會冒出一行錯的「重算」：寧可報錯。
    if bytes.len() as u64 > LIMIT {
        return Err("檔超過 64 MB，不像碼表".into());
    }
    Ok(bytes)
}

fn main() -> ExitCode {
    let args = match parse_args() {
        Ok(Some(a)) => a,
        Ok(None) => return ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("yuhao-assess-tui: {e}");
            return ExitCode::from(2);
        }
    };
    let data_dir = args.data_dir.clone();
    let fetch = move |name: &str| match &data_dir {
        Some(dir) => std::fs::read(dir.join(name)).ok(),
        None => yat_data::file(name),
    };
    let any_table = args.files.iter().any(|f| yat_core::load::is_code_table(f));
    if !any_table && args.scheme.is_some() {
        eprintln!("yuhao-assess-tui: --scheme 只對碼表有用，這一次沒有碼表，略過。");
    }
    let env = yat_core::jobs::Env::new(Box::new(fetch.clone()), Box::new(download));
    if let Some(table) = args.format {
        return headless(&args, &env, table);
    }
    if args.output.is_some() {
        eprintln!("yuhao-assess-tui: --output 只配合 --format 用，這一次略過。");
    }
    let mut schemes = Vec::new();
    for f in &args.files {
        let loaded = if yat_core::load::is_code_table(f) {
            // 重算的輸入只在真有碼表時纔解。
            let inputs = match env.inputs() {
                Ok(i) => i,
                Err(e) => {
                    eprintln!("yuhao-assess-tui: {e}");
                    return ExitCode::FAILURE;
                }
            };
            let started = std::time::Instant::now();
            yat_core::load::computed(
                f,
                args.scheme.as_deref(),
                &inputs,
                Some(args.sampling),
                &mut |step| {
                    eprintln!(
                        "[{:>5.1}s] {}：{step}",
                        started.elapsed().as_secs_f64(),
                        f.display()
                    );
                },
            )
        } else {
            yat_core::load::local(f)
        };
        match loaded {
            Ok(s) => schemes.push(s),
            Err(e) => {
                eprintln!("yuhao-assess-tui: {e}");
                return ExitCode::FAILURE;
            }
        }
    }
    let builtin = yat_core::load::builtin(fetch);
    match builtin {
        Ok(b) => schemes.extend(b),
        Err(e) => {
            eprintln!("yuhao-assess-tui: {e}");
            return ExitCode::FAILURE;
        }
    }
    let mut app = yat_core::app::App::new(schemes);
    app.sampling = args.sampling;
    if let Ok(dir) = std::env::current_dir() {
        app.export_dir = dir;
    }
    // 上一次記得的：重開打開過的檔、移出聯賽表的照舊移出。離屏畫圖不讀，畫面與機器無關。
    let state_path = if args.shot.is_none() {
        yat_core::state::path()
    } else {
        None
    };
    if let Some(p) = &state_path {
        let state = yat_core::state::load(p);
        for f in &state.opened {
            if args.files.contains(f) {
                continue;
            }
            eprintln!("yuhao-assess-tui: 重開 {}", f.display());
            let request = yat_core::jobs::Request::Open {
                path: f.clone(),
                sampling: args.sampling,
            };
            match env.run(request, &mut |_| {}) {
                yat_core::jobs::Outcome::Failed(e) => {
                    eprintln!("yuhao-assess-tui: {e}（下次不再重開）")
                }
                outcome => app.finish(outcome),
            }
        }
        let keep: Vec<PathBuf> = app.opened.clone();
        let mut state = state;
        state.opened = keep;
        app.restore(&state);
        app.scheme = 0;
        app.message = None;
    }
    yat_tui::theme::set_plain(std::env::var_os("NO_COLOR").is_some_and(|v| !v.is_empty()));

    if let Some((w, h)) = args.shot {
        yat_tui::width::set_ambiguous_wide(args.ambiguous == "wide");
        let keys = match yat_tui::keys::parse(&args.keys) {
            Ok(k) => k,
            Err(e) => {
                eprintln!("yuhao-assess-tui: --keys：{e}");
                return ExitCode::from(2);
            }
        };
        print!(
            "{}",
            yat_tui::offscreen::shot(&mut app, &keys, w, h, Some(&env))
        );
        return ExitCode::SUCCESS;
    }

    let wide = match args.ambiguous.as_str() {
        "wide" => true,
        "narrow" => false,
        _ => yat_tui::ambiguous::probe().unwrap_or(false),
    };
    yat_tui::width::set_ambiguous_wide(wide);
    let result = yat_tui::run::run(&mut app, std::sync::Arc::new(env));
    if let Some(p) = &state_path {
        if let Err(e) = yat_core::state::save(p, &app.state()) {
            eprintln!(
                "yuhao-assess-tui: 記不下這一次的選擇（{}：{e}）",
                p.display()
            );
        }
    }
    if let Err(e) = result {
        eprintln!("yuhao-assess-tui: {e}");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}

/// `--format`：算一張碼表、印出結果（網站 CLI 的輸出），不開界面。
fn headless(args: &Args, env: &yat_core::jobs::Env, table: bool) -> ExitCode {
    let tables: Vec<&PathBuf> = args
        .files
        .iter()
        .filter(|f| yat_core::load::is_code_table(f))
        .collect();
    let [path] = tables.as_slice() else {
        eprintln!(
            "yuhao-assess-tui: --format 要正好一張碼表（.txt .tsv .csv .yaml），這一次是 {} 張",
            tables.len()
        );
        return ExitCode::from(2);
    };
    let inputs = match env.inputs() {
        Ok(i) => i,
        Err(e) => {
            eprintln!("yuhao-assess-tui: {e}");
            return ExitCode::FAILURE;
        }
    };
    let started = std::time::Instant::now();
    let scheme = match yat_core::load::computed(
        path,
        args.scheme.as_deref(),
        &inputs,
        Some(args.sampling),
        &mut |step| eprintln!("[{:>5.1}s] {step}", started.elapsed().as_secs_f64()),
    ) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("yuhao-assess-tui: {e}");
            return ExitCode::FAILURE;
        }
    };
    let text = yat_core::export::format_output(&scheme.archive.raw, table) + "\n";
    match &args.output {
        Some(out) => {
            if let Err(e) = std::fs::write(out, text) {
                eprintln!("yuhao-assess-tui: {}：{e}", out.display());
                return ExitCode::FAILURE;
            }
            eprintln!("yuhao-assess-tui: 結果寫進了 {}", out.display());
        }
        None => print!("{text}"),
    }
    ExitCode::SUCCESS
}
