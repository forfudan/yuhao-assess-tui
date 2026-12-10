//! 連續文本當量。

use super::*;

pub const TIERS: [&str; 8] = ["25", "50", "100", "200", "300", "400", "500", "全部"];
pub const DEFAULT_REFERENCE: &str = "yuhao-joy";

/// 存檔 `分佈`（`{起始, 步長, 個數[]}`）展開成（當量值, 個數），丟掉零格。
pub fn unpack_distribution(v: &Value) -> Vec<(f64, f64)> {
    let start = num(v.get("起始")).unwrap_or(0.0);
    let step = num(v.get("步長")).unwrap_or(0.001);
    let counts = v
        .get("個數")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    counts
        .iter()
        .enumerate()
        .filter_map(|(i, c)| {
            let c = c.as_f64()?;
            if c <= 0.0 {
                return None;
            }
            let x = ((start + i as f64 * step) / step).round() * step;
            Some(((x * 1e6).round() / 1e6, c))
        })
        .collect()
}

/// 重新分箱並做 1-2-1 三角平滑（`分佈重新分箱`）。回傳（箱, 原始計數, 總數）。
pub fn rebin(dist: &[(f64, f64)], bins: usize, min: f64, max: f64) -> (Vec<f64>, Vec<f64>, f64) {
    let span = max - min;
    let span = if span > 1e-9 { span } else { 0.001 };
    let width = span / bins as f64;
    let mut counts = vec![0.0; bins];
    let mut total = 0.0;
    for &(v, c) in dist {
        let i = ((v - min) / width).floor().max(0.0) as usize;
        counts[i.min(bins - 1)] += c;
        total += c;
    }
    let smooth = (0..bins)
        .map(|i| {
            let mid = counts[i];
            let l = if i == 0 { mid } else { counts[i - 1] };
            let r = counts.get(i + 1).copied().unwrap_or(mid);
            (l + 2.0 * mid + r) / 4.0
        })
        .collect();
    (smooth, counts, total)
}

fn normal_pdf(x: f64, mu: f64, sigma: f64) -> f64 {
    if sigma <= 0.0 {
        return 0.0;
    }
    let z = (x - mu) / sigma;
    (-0.5 * z * z).exp() / (sigma * (2.0 * std::f64::consts::PI).sqrt())
}

/// 連續當量那一頁的選擇。
/// 直方圖最多幾箱（網站是 56）。
pub const DEFAULT_BINS: usize = 56;

#[derive(Debug, Clone, Copy)]
pub struct ContinuousChoice<'a> {
    pub frequency: &'a str,
    /// 想要的檔位（`TIERS` 的下標）。
    pub tier: usize,
    /// 參考方案；`None` 是「不顯示」。
    pub reference: Option<&'a Scheme>,
    /// 直方圖幾箱（網站是 56，窄屏少一點）。
    pub bins: usize,
    /// 重算時要用的（窗口, 抽樣次數）。
    pub sampling: (usize, usize),
    /// 直方圖上游標停的那一箱（h/l 移）。
    pub bin: Option<usize>,
}

struct Stat<'a>(&'a Value);

impl Stat<'_> {
    fn f(&self, k: &str) -> f64 {
        num(self.0.get(k)).unwrap_or(f64::NAN)
    }
}

/// 連續當量這一頁現在給得出的簡碼檔位（`TIERS` 的下標），沒有分檔時只有「全部」。
///
/// 一個數字檔只有在當前方案和參考方案都有時纔出現（網站 `可比較檔位`）。
pub fn comparable_tiers(s: &Scheme, frequency: &str, reference: Option<&Scheme>) -> Vec<usize> {
    let tiers_of = |x: &Scheme| {
        x.archive
            .result("連續文本當量")
            .and_then(|c| c.get("簡碼分檔"))
            .and_then(|v| v.get(frequency))
            .filter(|v| v.as_object().is_some_and(|m| !m.is_empty()))
            .cloned()
    };
    let Some(cur) = tiers_of(s) else {
        return vec![TIERS.len() - 1];
    };
    // 窗口不同的參考方案不可比，不限檔位（同 `continuous`）。
    let window = |x: &Scheme| {
        x.archive
            .result("連續文本當量")
            .and_then(|c| num(c.get("窗口長度")))
    };
    let reference = reference.filter(|r| window(r) == window(s));
    let theirs = reference.and_then(tiers_of);
    let out: Vec<usize> = TIERS
        .iter()
        .enumerate()
        .filter(|(_, k)| {
            cur.get(**k).is_some()
                && (reference.is_none() || theirs.as_ref().and_then(|r| r.get(**k)).is_some())
        })
        .map(|(i, _)| i)
        .collect();
    if out.is_empty() {
        vec![TIERS.len() - 1]
    } else {
        out
    }
}

pub fn has_continuous(s: &Scheme) -> bool {
    s.archive
        .result("連續文本當量")
        .and_then(|c| c.get("統計"))
        .is_some()
}

pub fn continuous(s: &Scheme, ch: ContinuousChoice) -> Doc {
    let mut d = Doc::default();
    let Some(cur) = s.archive.result("連續文本當量") else {
        d.warn("存檔裏沒有連續文本當量。");
        return d;
    };
    let window = num(cur.get("窗口長度"));
    let ref_name = ch.reference.map(|r| r.name.clone());
    let refc = ch
        .reference
        .and_then(|r| r.archive.result("連續文本當量"))
        .filter(|r| num(r.get("窗口長度")) == window);
    let cur_tiers = cur
        .get("簡碼分檔")
        .and_then(|v| v.get(ch.frequency))
        .filter(|v| v.as_object().is_some_and(|m| !m.is_empty()));
    // 窗口不同的參考方案「不可比」：除了那一句提示，處處當作沒有參考方案（不限檔位、
    // 不寫它的簡碼個數、不畫曲線、不出 Δ 表）。
    let reference = ch.reference.filter(|r| {
        r.archive
            .result("連續文本當量")
            .and_then(|c| num(c.get("窗口長度")))
            == window
    });
    let ref_tiers = reference
        .and_then(|r| r.archive.result("連續文本當量"))
        .and_then(|r| r.get("簡碼分檔"))
        .and_then(|v| v.get(ch.frequency));
    let comparable: Vec<&str> = match cur_tiers {
        None => Vec::new(),
        Some(t) => TIERS
            .iter()
            .copied()
            .filter(|k| {
                t.get(*k).is_some()
                    && (reference.is_none() || ref_tiers.and_then(|r| r.get(*k)).is_some())
            })
            .collect(),
    };
    let tiered = !comparable.is_empty();
    let wanted = TIERS[ch.tier.min(TIERS.len() - 1)];
    let tier = if !tiered {
        "全部"
    } else if comparable.contains(&wanted) {
        wanted
    } else if comparable.contains(&"全部") {
        "全部"
    } else {
        comparable[0]
    };

    // 選項行。
    d.push(Block::Choice {
        label: "字頻".into(),
        options: FREQUENCIES.iter().map(|s| s.to_string()).collect(),
        chosen: FREQUENCIES.iter().position(|f| *f == ch.frequency),
        keys: "f/F".into(),
    });
    let tier_options: Vec<&str> = if tiered {
        comparable.clone()
    } else {
        vec!["全部"]
    };
    d.push(Block::Choice {
        label: "簡碼檔位".into(),
        options: tier_options
            .iter()
            .map(|t| {
                if *t == "全部" {
                    "全部".to_string()
                } else {
                    format!("前 {t}")
                }
            })
            .collect(),
        chosen: tier_options.iter().position(|t| *t == tier),
        keys: "[/]".into(),
    });
    d.push(Block::Choice {
        label: "參考方案".into(),
        options: vec![ref_name.clone().unwrap_or_else(|| "不顯示".into())],
        chosen: Some(0),
        keys: "r/R  / 按名字找".into(),
    });
    // 有碼表（或抓得到碼表）的方案：網站那兩個下拉與「計算連續文本當量」鈕。
    if crate::jobs::can_recompute(s) {
        let (w, n) = ch.sampling;
        let mut windows: Vec<usize> = crate::app::WINDOWS.to_vec();
        let mut samples: Vec<usize> = crate::app::SAMPLES.to_vec();
        for (list, v) in [(&mut windows, w), (&mut samples, n)] {
            if !list.contains(&v) {
                list.push(v);
                list.sort_unstable();
            }
        }
        d.push(Block::Choice {
            label: "窗口".into(),
            options: windows.iter().map(|x| format!("{x} 字")).collect(),
            chosen: windows.iter().position(|&x| x == w),
            keys: "w/W".into(),
        });
        d.push(Block::Choice {
            label: "樣本".into(),
            options: samples.iter().map(|x| grouped(*x as i64)).collect(),
            chosen: samples.iter().position(|&x| x == n),
            keys: "n/N".into(),
        });
        let stored = crate::jobs::stored_sampling(s);
        if stored != Some((w, n)) {
            d.warn(format!(
                "現在顯示的是 {} 的結果；按 c 按 {w} 字窗口、{} 次抽樣重算。",
                match stored {
                    Some((sw, sn)) => format!("{sw} 字窗口、{} 次抽樣", grouped(sn as i64)),
                    None => "存檔".into(),
                },
                grouped(n as i64)
            ));
        }
    }
    if reference.is_some() && cur_tiers.is_some() && ref_tiers.is_none() {
        d.warn("參考方案還没有簡碼分檔，暫按全部簡碼比較");
    }
    if let (Some(r), Some(rc)) = (
        ch.reference,
        ch.reference.and_then(|r| r.archive.result("連續文本當量")),
    ) {
        if num(rc.get("窗口長度")) != window {
            d.warn(format!(
                "{}的存檔是按 {} 字窗口算的，和當前的 {} 字不可比，故不畫參考曲線。",
                r.name,
                num(rc.get("窗口長度"))
                    .map(|x| x.to_string())
                    .unwrap_or("?".into()),
                window.map(|x| x.to_string()).unwrap_or("?".into()),
            ));
        }
    }
    // 抽樣次數不同也照比（網站只看窗口），但說一聲：σ 與尾部的數受樣本數影響。
    if let Some(rc) = refc {
        let (mine, theirs) = (num(cur.get("樣本數")), num(rc.get("樣本數")));
        if let (Some(m), Some(t)) = (mine, theirs) {
            if m != t {
                d.warn(format!(
                    "參考方案的存檔按 {} 次抽樣，這裏是 {} 次：σ、VaR、CVaR 的差要打折扣看。",
                    grouped(t as i64),
                    grouped(m as i64)
                ));
            }
        }
    }
    d.blank();

    let Some(full) = get(cur, &["統計", "全碼加選重"]) else {
        d.warn("存檔裏沒有全碼加選重的統計。");
        return d;
    };
    let tier_entry = tiered
        .then(|| cur_tiers.and_then(|t| t.get(tier)))
        .flatten();
    let short = match tier_entry {
        Some(e) => e.get("統計"),
        None => get(cur, &["統計", "全部簡碼加選重"]),
    };
    let ref_of = |stat: Option<&Value>| -> Option<(f64, f64)> {
        let st = stat?;
        Some((num(st.get("平均數"))?, num(st.get("標準差"))?))
    };
    // 參考方案同一口徑的整份統計（Δ 表要用），以及它的 μ、σ（畫曲線用）。
    let full_ref_stat = refc.and_then(|r| get(r, &["統計", "全碼加選重"]));
    let short_ref_stat = if tiered && reference.is_some() {
        refc.and_then(|r| r.get("簡碼分檔"))
            .and_then(|t| get(t, &[ch.frequency, tier, "統計"]))
    } else {
        refc.and_then(|r| get(r, &["統計", "全部簡碼加選重"]))
    };
    let full_ref = ref_of(full_ref_stat);
    let short_ref = ref_of(short_ref_stat);

    // 兩張圖共用的橫軸範圍。
    let mut lo = Stat(full).f("最小值");
    let mut hi = Stat(full).f("最大值");
    if let Some(st) = short {
        lo = lo.min(Stat(st).f("最小值"));
        hi = hi.max(Stat(st).f("最大值"));
    }
    for (mu, sigma) in [full_ref, short_ref].into_iter().flatten() {
        lo = lo.min(mu - 3.0 * sigma);
        hi = hi.max(mu + 3.0 * sigma);
    }

    let short_title = if !tiered {
        "全部簡碼加選重".to_string()
    } else if tier == "全部" {
        "簡碼加選重 · 全部".to_string()
    } else {
        format!("簡碼加選重 · 前 {tier}")
    };
    let subtitle = tier_entry.and_then(|e| num(e.get("簡碼個數"))).map(|n| {
        let mine = format!("{} {} 個簡碼", s.name, grouped(n as i64));
        let theirs = ref_tiers
            .and_then(|t| t.get(tier))
            .and_then(|e| num(e.get("簡碼個數")));
        match (reference, theirs) {
            (Some(r), Some(m)) => format!("{mine} · {} {} 個簡碼", r.name, grouped(m as i64)),
            _ => mine,
        }
    });

    chart(
        &mut d,
        "全碼加選重",
        None,
        full,
        full_ref,
        ref_name.as_deref(),
        lo,
        hi,
        ch.bins,
        ch.bin,
    );
    if let Some(st) = short {
        d.blank();
        chart(
            &mut d,
            &short_title,
            subtitle.as_deref(),
            st,
            short_ref,
            ref_name.as_deref(),
            lo,
            hi,
            ch.bins,
            ch.bin,
        );
    }

    d.blank();
    let rows = [
        ("全碼加選重", Some(full), full_ref),
        (short_title.as_str(), short, short_ref),
    ];
    let mut table = Vec::new();
    for (name, st, r) in rows {
        let Some(st) = st else { continue };
        let st = Stat(st);
        let mut row = vec![Cell::new(name)];
        for k in [
            "平均數",
            "中位數",
            "九零分位數",
            "九零條件分位數",
            "標準差",
            "最小值",
            "最大值",
        ] {
            row.push(Cell::new(to_fixed(st.f(k), 3)));
        }
        row.push(Cell::new(match r {
            Some((mu, _)) => to_fixed(mu, 3),
            None => "-".into(),
        }));
        row.push(Cell::new(match r {
            Some((_, sg)) => to_fixed(sg, 3),
            None => "-".into(),
        }));
        table.push(row);
    }
    d.push(Block::Table(Table {
        columns: vec![
            left("口徑"),
            right("平均數"),
            right("中位數"),
            right("90% VaR"),
            right("90% CVaR"),
            right("σ"),
            right("最小值"),
            right("最大值"),
            right("參考 μ"),
            right("參考 σ"),
        ],
        rows: table,
    }));
    // 與參考方案逐項相減：兩條分佈疊着看的那個比較，在文字裏就是這幾個差。負的是比參考快。
    if let Some(name) = &ref_name {
        let pairs = [
            ("全碼加選重", Some(full), full_ref_stat),
            (short_title.as_str(), short, short_ref_stat),
        ];
        let rows: Vec<Vec<Cell>> = pairs
            .iter()
            .filter_map(|(label, cur, theirs)| {
                let (cur, theirs) = (Stat((*cur)?), Stat((*theirs)?));
                let mut row = vec![Cell::new(*label)];
                for k in ["平均數", "中位數", "九零分位數", "九零條件分位數", "標準差"]
                {
                    // 符號與顏色都看捨入後的那個數：顯示 0.000 的就不帶正負、不上色。
                    let shown = to_fixed((cur.f(k) - theirs.f(k)).abs(), 3);
                    let delta = cur.f(k) - theirs.f(k);
                    let zero = shown.bytes().all(|b| b == b'0' || b == b'.');
                    let (text, tone) = match (zero, delta > 0.0) {
                        (true, _) => (shown, Tone::Normal),
                        (false, true) => (format!("+{shown}"), Tone::Warn),
                        (false, false) => (format!("-{shown}"), Tone::Grade(Grade::Medium)),
                    };
                    row.push(Cell::toned(text, tone));
                }
                Some(row)
            })
            .collect();
        if !rows.is_empty() {
            d.blank();
            d.heading(format!("與{name}相比（本方案 − {name}，負的是更快）"));
            d.push(Block::Table(Table {
                columns: vec![
                    left("口徑"),
                    right("Δ平均數"),
                    right("Δ中位數"),
                    right("Δ90% VaR"),
                    right("Δ90% CVaR"),
                    right("Δσ"),
                ],
                rows,
            }));
        }
    }
    d.blank();
    let words = num(full.get("語料字數")).unwrap_or(0.0);
    let mut foot = format!(
        "語料：經典文學作品節選，清洗後共 {} 字。",
        grouped(words as i64)
    );
    if let Some(u) = num(full.get("未編碼字數")).filter(|u| *u > 0.0) {
        foot.push_str(&format!(
            "其中 {} 字不在碼表内，已跳過。",
            grouped(u as i64)
        ));
    }
    // 網站：任一口徑的碼對覆蓋率不到 99.99% 時寫出來。
    let coverage: Vec<f64> = ["全碼加選重", "全部簡碼加選重"]
        .iter()
        .filter_map(|k| num(get(cur, &["統計", k, "碼對覆蓋率"])))
        .collect();
    if coverage.iter().any(|c| *c < 0.9999) {
        let list: Vec<String> = coverage.iter().map(|c| percent(*c, 2)).collect();
        foot.push_str(&format!(
            " 碼對覆蓋率 {}，未覆蓋的碼對（多爲選重鍵數字）不計入平均。",
            list.join(" / ")
        ));
    }
    d.dim(foot);
    d.dim("90% VaR 是右側 90% 分位數：只有一成的文本比它更慢。90% CVaR 是這一成最慢文本的平均當量，圖中紅色區域即這批樣本。");
    d.dim("簡碼圖按所選字頻把有效簡碼排成 top N（字頻 × 節省的碼長）。選中的字走簡碼，其餘走全碼。數字檔只有在當前方案和參考方案都有不少於該檔的簡碼時才出現；選「全部」時兩邊各自用上自己的全部有效簡碼，個數可以不同。");
    d
}

#[allow(clippy::too_many_arguments)]
fn chart(
    d: &mut Doc,
    title: &str,
    subtitle: Option<&str>,
    stat: &Value,
    reference: Option<(f64, f64)>,
    ref_name: Option<&str>,
    lo: f64,
    hi: f64,
    bins: usize,
    cursor: Option<usize>,
) {
    let st = Stat(stat);
    d.heading(title);
    if let Some(s) = subtitle {
        d.dim(s);
    }
    d.dim(format!(
        "{} 個樣本 · 每樣本 {} 字 · 標準差 σ= {}",
        grouped(st.f("樣本數") as i64),
        crate::league::js_number(st.f("窗口長度")),
        to_fixed(st.f("標準差"), 3)
    ));
    if let Some((mu, sigma)) = reference {
        d.dim(format!(
            "灰點爲{}方案在同一設置下的正態化分佈（μ={} · σ={}）",
            ref_name.unwrap_or("參考方案"),
            to_fixed(mu, 3),
            to_fixed(sigma, 3)
        ));
    }
    let dist = stat
        .get("分佈")
        .map(unpack_distribution)
        .unwrap_or_default();
    let bins = bins.max(4);
    let (smooth, raw, total) = rebin(&dist, bins, lo, hi);
    let width = (hi - lo) / bins as f64;
    let var = st.f("九零分位數");
    let out = smooth
        .iter()
        .enumerate()
        .map(|(i, &c)| {
            let center = lo + (i as f64 + 0.5) * width;
            Bin {
                lower: lo + i as f64 * width,
                upper: lo + (i as f64 + 1.0) * width,
                center,
                share: if total > 0.0 { c / total } else { 0.0 },
                reference: reference.map(|(mu, sigma)| normal_pdf(center, mu, sigma) * width),
                tail: center >= var,
                count: raw[i],
            }
        })
        .collect::<Vec<_>>();
    let cursor = cursor.map(|c| c.min(bins - 1));
    let out_bins = out.clone();
    d.push(Block::Histogram(Histogram {
        bins: out,
        min: lo,
        max: hi,
        markers: vec![
            ("平均數".into(), st.f("平均數")),
            ("中位數".into(), st.f("中位數")),
            ("90% VaR".into(), var),
            ("90% CVaR".into(), st.f("九零條件分位數")),
        ],
        cursor,
    }));
    // 游標那一箱：網站懸停提示的兩行。
    if let Some(b) = cursor.and_then(|c| out_bins.get(c)) {
        let samples = st.f("樣本數");
        d.text(format!(
            "▲ 當量 {} – {}：{} 個樣本（{}）",
            to_fixed(b.lower, 3),
            to_fixed(b.upper, 3),
            grouped(b.count as i64),
            match samples > 0.0 {
                true => percent(b.count / samples, 2),
                false => "-".into(),
            }
        ));
    }
}
