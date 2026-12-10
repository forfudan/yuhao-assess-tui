//! 要等的活：抓碼表、重算、打開檔。界面那一層把 [`Request`] 交給另一條線程跑，
//! 跑完拿 [`Outcome`] 回來交給 [`crate::app::App::finish`]。離屏畫圖時就地同步跑。
//!
//! 抓下來的碼表只留在記憶體裏（[`crate::archive::Source::table`]）。唯一寫檔的是
//! [`Request::Export`]：使用者按 `e`，寫到他指定的目錄，從不寫 `data/`。

use std::path::PathBuf;
use std::sync::{Arc, OnceLock};

use serde_json::Value;
use yuhao_metrics_core::continuous::SamplingOptions;

use crate::archive::{Origin, Scheme};
use crate::inputs::Inputs;

#[derive(Debug, Clone)]
pub enum Request {
    /// 重算第 `index` 個方案：本地碼表重讀碼表與配置；其餘按 `碼表下載鏈接` 抓。
    Recompute {
        index: usize,
        scheme: Box<Scheme>,
        sampling: SamplingOptions,
    },
    /// 打開一個檔：方案存檔（.json）或碼表（.txt .tsv .csv .yaml）。
    Open {
        path: PathBuf,
        sampling: SamplingOptions,
    },
    /// 匯出方案 JSON 到 `dir`（網站「匯出方案」的檔名與內容）。
    Export { scheme: Box<Scheme>, dir: PathBuf },
}

impl Request {
    /// 狀態欄上的一句話。
    pub fn label(&self) -> String {
        match self {
            Request::Recompute { scheme, .. } => format!("重算 {}", scheme.name),
            Request::Open { path, .. } => format!("打開 {}", path.display()),
            Request::Export { scheme, .. } => format!("匯出 {}", scheme.name),
        }
    }
}

#[derive(Debug, Clone)]
pub enum Outcome {
    /// 換掉第 `index` 個方案。
    Replace {
        index: usize,
        scheme: Box<Scheme>,
        note: String,
    },
    /// 加一個方案並選中它。`opened` 是使用者打開的檔（記下來，下次啓動重開）。
    Add {
        scheme: Box<Scheme>,
        note: String,
        opened: Option<PathBuf>,
    },
    /// 做完了，只說一句。
    Done(String),
    Failed(String),
}

/// 抓網址的函數：回傳內容或一句錯。
pub type Http = dyn Fn(&str) -> Result<Vec<u8>, String> + Send + Sync;
/// 讀自帶數據的函數（`yat_data::file` 或 `--data-dir`）。
pub type Data = dyn Fn(&str) -> Option<Vec<u8>> + Send + Sync;

/// 跑活要的環境。重算的輸入（字頻、語料）第一次用到時纔解，之後共用。
pub struct Env {
    data: Box<Data>,
    http: Box<Http>,
    inputs: OnceLock<Result<Arc<Inputs>, String>>,
}

impl Env {
    pub fn new(data: Box<Data>, http: Box<Http>) -> Env {
        Env {
            data,
            http,
            inputs: OnceLock::new(),
        }
    }

    /// 已經解好的輸入（命令行那一步解過的，交進來免得再解一次）。
    pub fn with_inputs(self, inputs: Arc<Inputs>) -> Env {
        let _ = self.inputs.set(Ok(inputs));
        self
    }

    pub fn inputs(&self) -> Result<Arc<Inputs>, String> {
        self.inputs
            .get_or_init(|| crate::inputs::load(&*self.data).map(Arc::new))
            .clone()
    }

    pub fn run(&self, request: Request, progress: &mut dyn FnMut(&str)) -> Outcome {
        let result = match request {
            Request::Recompute {
                index,
                scheme,
                sampling,
            } => self.recompute(index, *scheme, sampling, progress),
            Request::Open { path, sampling } => self.open(&path, sampling, progress),
            Request::Export { scheme, dir } => export(&scheme, &dir),
        };
        result.unwrap_or_else(Outcome::Failed)
    }

    fn open(
        &self,
        path: &std::path::Path,
        sampling: SamplingOptions,
        progress: &mut dyn FnMut(&str),
    ) -> Result<Outcome, String> {
        if !path.is_file() {
            return Err(format!("{} 不是一個檔", path.display()));
        }
        let scheme = if crate::load::is_code_table(path) {
            let inputs = self.inputs()?;
            crate::load::computed(path, None, &inputs, Some(sampling), progress)?
        } else {
            crate::load::local(path)?
        };
        let note = format!("打開了 {}", scheme.name);
        Ok(Outcome::Add {
            scheme: Box::new(scheme),
            note,
            opened: Some(path.to_path_buf()),
        })
    }

    fn recompute(
        &self,
        index: usize,
        s: Scheme,
        sampling: SamplingOptions,
        progress: &mut dyn FnMut(&str),
    ) -> Result<Outcome, String> {
        // 本地碼表：碼表與配置都重讀（改了配置按一下就重算，同網站改參數後重算）。
        // 在界面裏改過參數的，用記憶體裏那一份配置，見下面。
        if let Origin::Computed(path) = &s.origin {
            if s.source.table.is_none() && !s.source.edited && !is_url(path) {
                let inputs = self.inputs()?;
                progress("讀碼表");
                let mut fresh = crate::load::computed(
                    std::path::Path::new(path),
                    s.source.config.as_deref(),
                    &inputs,
                    Some(sampling),
                    progress,
                )?;
                fresh.source = s.source.clone();
                let note = format!("重算了 {}", fresh.name);
                return Ok(Outcome::Replace {
                    index,
                    scheme: Box::new(fresh),
                    note,
                });
            }
        }
        let bytes = match (&s.source.table, &s.origin) {
            (Some(b), _) => b.clone(),
            (None, Origin::Computed(path)) if !is_url(path) => {
                progress("讀碼表");
                Arc::new(std::fs::read(path).map_err(|e| format!("{path}：{e}"))?)
            }
            (None, origin) => {
                let link = s.archive.meta("碼表下載鏈接").unwrap_or("").trim();
                let url = match origin {
                    Origin::Computed(p) if link.is_empty() => p.trim(),
                    _ => link,
                };
                if url.is_empty() {
                    return Err(format!("{} 沒有碼表下載鏈接，算不了", s.name));
                }
                let url = url.to_string();
                progress(&format!("下載 {url}"));
                Arc::new((self.http)(&url).map_err(|e| format!("下載 {url}：{e}"))?)
            }
        };
        let inputs = self.inputs()?;
        let config = config_of(&s.archive.raw);
        // 抓回來的碼表與存檔是不是同一張：同一張就只補詳情，存檔的數一個不動；
        // 不同就另算一個方案擺在旁邊，兩邊都看得到。
        let hash = crate::compute::table_hash_of(&bytes, &config)?;
        let same = matches!(&s.origin, Origin::Builtin | Origin::Local(_))
            && !s.source.edited
            && s.archive.hash() == Some(hash.as_str());
        if same {
            let stored = stored_sampling(&s);
            let rerun = stored != Some((sampling.window, sampling.samples));
            let done = crate::compute::assess(
                &bytes,
                &config,
                &inputs,
                rerun.then_some(sampling),
                progress,
            )?;
            let mut next = s.clone();
            if rerun {
                if let (Some(results), Some(c)) = (
                    next.archive.raw.get_mut("測評結果"),
                    done.archive["測評結果"].get("連續文本當量"),
                ) {
                    results["連續文本當量"] = c.clone();
                }
            }
            next.details = Some(Arc::new(done.details));
            next.source.table = Some(bytes);
            let note = match rerun {
                true => format!(
                    "{}：碼表與存檔相同，詳情已算出；連續當量按窗口 {} 字、{} 次抽樣重算",
                    s.name, sampling.window, sampling.samples
                ),
                false => format!(
                    "{}：碼表與存檔相同（哈希 {}），詳情已算出",
                    s.name,
                    &hash[..8]
                ),
            };
            return Ok(Outcome::Replace {
                index,
                scheme: Box::new(next),
                note,
            });
        }
        let origin = match &s.origin {
            Origin::Computed(p) => p.clone(),
            _ => s
                .archive
                .meta("碼表下載鏈接")
                .unwrap_or("")
                .trim()
                .to_string(),
        };
        let mut fresh = crate::load::from_table(
            &bytes,
            &config,
            &s.key,
            &origin,
            &inputs,
            Some(sampling),
            progress,
        )?;
        fresh.source.table = Some(bytes);
        fresh.source.config = s.source.config.clone();
        if let Origin::Computed(_) = &s.origin {
            fresh.name = s.name.clone();
            fresh.key = s.key.clone();
            fresh.origin = s.origin.clone();
            let note = format!("重算了 {}", fresh.name);
            return Ok(Outcome::Replace {
                index,
                scheme: Box::new(fresh),
                note,
            });
        }
        fresh.name = s.name.clone();
        fresh.key = format!("{}@{}", s.key, &hash[..8]);
        let note = format!(
            "{}：下載的碼表與存檔不是同一張（存檔是舊的），另算了一行「{}（重算）」",
            s.name, s.name
        );
        Ok(Outcome::Add {
            scheme: Box::new(fresh),
            note,
            opened: None,
        })
    }
}

/// 寫匯出檔：已有同名的檔就加「 (1)」「 (2)」，同瀏覽器下載，從不蓋掉別的檔。
fn export(s: &Scheme, dir: &std::path::Path) -> Result<Outcome, String> {
    let name = crate::export::file_name(&s.archive);
    let stem = name.trim_end_matches(".json");
    let mut path = dir.join(&name);
    let mut n = 1;
    while path.exists() {
        path = dir.join(format!("{stem} ({n}).json"));
        n += 1;
    }
    let mut text = crate::export::scheme_json(&s.archive);
    text.push('\n');
    // create_new：查過不在、寫時又冒出來（別的程序同時寫）也不蓋。
    use std::io::Write;
    let mut f = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path)
        .map_err(|e| format!("{}：{e}", path.display()))?;
    f.write_all(text.as_bytes())
        .map_err(|e| format!("{}：{e}", path.display()))?;
    Ok(Outcome::Done(format!("匯出了 {}", path.display())))
}

fn is_url(p: &str) -> bool {
    p.starts_with("https://") || p.starts_with("http://")
}

/// 存檔當配置用：去掉 `測評結果`。
fn config_of(raw: &Value) -> Value {
    let mut c = raw.clone();
    if let Some(o) = c.as_object_mut() {
        o.remove("測評結果");
    }
    c
}

/// 存檔裏連續當量用的（窗口, 樣本數）。
pub fn stored_sampling(s: &Scheme) -> Option<(usize, usize)> {
    let c = s.archive.result("連續文本當量")?;
    let n = |k: &str| c.get(k).and_then(Value::as_u64).map(|v| v as usize);
    Some((n("窗口長度")?, n("樣本數")?))
}

/// 這個方案能不能重算：本地碼表，或有碼表下載鏈接，或抓過碼表。
pub fn can_recompute(s: &Scheme) -> bool {
    matches!(&s.origin, Origin::Computed(p) if !p.trim().is_empty())
        || s.source.table.is_some()
        || s.archive
            .meta("碼表下載鏈接")
            .is_some_and(|u| !u.trim().is_empty())
}
