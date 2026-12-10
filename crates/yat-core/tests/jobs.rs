//! 抓碼表、重算、打開檔：用假的下載函數走完整條路（CI 不聯網）。

use std::path::PathBuf;
use std::sync::{Arc, OnceLock};

use yat_core::app::{App, PromptKind, Typed};
use yat_core::archive::{Archive, Origin, Scheme};
use yat_core::jobs::{Env, Outcome, Request};
use yuhao_metrics_core::continuous::SamplingOptions;

const TOY: &str = "的\td\n的\tdeee\n一\ty\n一\tyyyy\n是\ts\n是\tsfgh\n不\tb\n不\tbiii\n了\tl\n了\tlkjh\n人\tr\n人\trwww\n我\tw\n我\twqrt\n在\tz\n在\tzaaa\n有\ty\n有\tyfff\n他\tt\n他\ttbbb\n";
const URL: &str = "https://example.test/toy.txt";

fn data() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data")
}

fn inputs() -> Arc<yat_core::inputs::Inputs> {
    static I: OnceLock<Arc<yat_core::inputs::Inputs>> = OnceLock::new();
    I.get_or_init(|| {
        let d = data();
        Arc::new(yat_core::inputs::load(|n| std::fs::read(d.join(n)).ok()).unwrap())
    })
    .clone()
}

fn small() -> SamplingOptions {
    SamplingOptions {
        window: 10,
        samples: 200,
        ..Default::default()
    }
}

/// 下載函數：`URL` 給 `body`，別的網址都失敗。
fn env(body: &'static str) -> Env {
    let d = data();
    Env::new(
        Box::new(move |n| std::fs::read(d.join(n)).ok()),
        Box::new(move |url| match url {
            URL => Ok(body.as_bytes().to_vec()),
            _ => Err("連不上".into()),
        }),
    )
    .with_inputs(inputs())
}

/// 一個像內置方案的存檔：玩具碼表算出來的，帶碼表下載鏈接。
fn toy_scheme() -> Scheme {
    let mut config = yat_core::jsonc::parse(yat_core::load::SCHEME_TEMPLATE).unwrap();
    config["元數據"]["方案名"] = "玩具".into();
    config["元數據"]["碼表下載鏈接"] = URL.into();
    let done = yat_core::compute::assess(
        TOY.as_bytes(),
        &config,
        &inputs(),
        Some(small()),
        &mut |_| {},
    )
    .unwrap();
    Scheme {
        key: "toy".into(),
        name: "玩具".into(),
        group: "測試".into(),
        origin: Origin::Builtin,
        archive: Archive { raw: done.archive },
        details: None,
        source: Default::default(),
    }
}

fn recompute(env: &Env, s: Scheme, sampling: SamplingOptions) -> Outcome {
    env.run(
        Request::Recompute {
            index: 3,
            scheme: Box::new(s),
            sampling,
        },
        &mut |_| {},
    )
}

#[test]
fn the_same_table_only_adds_details_and_keeps_every_number() {
    let s = toy_scheme();
    let before = s.archive.raw.clone();
    match recompute(&env(TOY), s, small()) {
        Outcome::Replace {
            index,
            scheme,
            note,
        } => {
            assert_eq!(index, 3);
            assert!(scheme.details.is_some());
            assert!(scheme.source.table.is_some(), "抓過的碼表留着");
            assert_eq!(scheme.origin, Origin::Builtin);
            assert_eq!(scheme.archive.raw, before, "存檔一個數都不動");
            assert!(note.contains("相同"), "{note}");
        }
        o => panic!("{o:?}"),
    }
}

#[test]
fn other_sampling_reruns_only_the_continuous_section() {
    let s = toy_scheme();
    let before = s.archive.raw.clone();
    let other = SamplingOptions {
        window: 20,
        ..small()
    };
    let Outcome::Replace { scheme, .. } = recompute(&env(TOY), s, other) else {
        panic!()
    };
    let got = &scheme.archive.raw["測評結果"];
    assert_eq!(got["連續文本當量"]["窗口長度"], 20);
    assert_eq!(got["靜態重碼分析"], before["測評結果"]["靜態重碼分析"]);
    // 再按一次：碼表從記憶體拿，不再下載（下載函數這回只會失敗）。
    let again = recompute(&env("x"), *scheme, small());
    assert!(matches!(again, Outcome::Replace { .. }), "{again:?}");
}

#[test]
fn a_changed_table_becomes_a_second_row() {
    const NEW: &str = "的\td\n的\tdeee\n一\ty\n一\tyyyy\n是\ts\n是\tsfgh\n";
    match recompute(&env(NEW), toy_scheme(), small()) {
        Outcome::Add { scheme, note, .. } => {
            assert_eq!(scheme.name, "玩具");
            assert!(scheme.key.starts_with("toy@"));
            assert_eq!(scheme.origin, Origin::Computed(URL.into()));
            assert_eq!(scheme.archive.raw["碼表元數據"]["總字符數"], 3);
            assert!(note.contains("不是同一張"), "{note}");
        }
        o => panic!("{o:?}"),
    }
}

#[test]
fn download_errors_and_missing_links_are_reported() {
    let mut s = toy_scheme();
    s.archive.raw["元數據"]["碼表下載鏈接"] = "https://example.test/elsewhere.txt".into();
    match recompute(&env(TOY), s.clone(), small()) {
        Outcome::Failed(e) => assert!(e.contains("連不上") && e.contains("elsewhere"), "{e}"),
        o => panic!("{o:?}"),
    }
    s.archive.raw["元數據"]["碼表下載鏈接"] = "".into();
    assert!(!yat_core::jobs::can_recompute(&s));
    // 界面上按 c：不交活，說一聲。
    let mut app = App::new(vec![s]);
    app.apply(yat_core::action::Action::Recompute);
    assert!(app.request.is_none() && app.busy.is_none());
    assert!(app.message.as_ref().is_some_and(|m| m.error));
}

#[test]
fn the_app_hands_out_one_job_and_takes_the_outcome_back() {
    let mut app = App::new(vec![toy_scheme()]);
    app.sampling = small();
    app.apply(yat_core::action::Action::Recompute);
    let request = app.request.take().expect("交出一件活");
    assert!(app.busy.is_some());
    // 跑着的時候再按：不再交。
    app.apply(yat_core::action::Action::Recompute);
    assert!(app.request.is_none());
    app.progress("連續文本當量");
    assert!(app.busy.as_ref().unwrap().contains("連續文本當量"));
    let outcome = env(TOY).run(request, &mut |_| {});
    app.finish(outcome);
    assert!(app.busy.is_none());
    assert!(app.schemes[0].details.is_some());
    assert!(!app.message.as_ref().unwrap().error);
}

#[test]
fn open_reads_tables_and_archives_from_the_prompt() {
    let dir = std::env::temp_dir().join(format!("yat-jobs-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let table = dir.join("toy.txt");
    std::fs::write(&table, TOY).unwrap();
    std::fs::write(dir.join("toy.jsonc"), yat_core::load::SCHEME_TEMPLATE).unwrap();

    let mut app = App::new(vec![toy_scheme()]);
    app.sampling = small();
    app.apply(yat_core::action::Action::Open);
    assert_eq!(app.prompt.as_ref().unwrap().kind, PromptKind::Open);
    for c in format!("{}x", table.display()).chars() {
        app.type_key(Typed::Char(c));
    }
    app.type_key(Typed::Backspace);
    app.type_key(Typed::Enter);
    assert!(app.prompt.is_none());
    let request = app.request.take().expect("打開");
    app.finish(env(TOY).run(request, &mut |_| {}));
    assert_eq!(app.schemes.len(), 2);
    assert_eq!(app.scheme, 1, "選中新打開的");
    assert_eq!(
        app.schemes[1].origin,
        Origin::Computed(table.display().to_string())
    );
    assert!(app.schemes[1].details.is_some());

    // 不存在的檔：說一聲，清單不變。
    let missing = env(TOY).run(
        Request::Open {
            path: dir.join("nope.txt"),
            sampling: small(),
        },
        &mut |_| {},
    );
    app.finish(missing);
    assert_eq!(app.schemes.len(), 2);
    assert!(app.message.as_ref().unwrap().error);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn search_filters_as_you_type_and_escape_clears_it() {
    let mut app = App::new(vec![toy_scheme()]);
    // 不在可搜索的地方：不開輸入框。
    app.apply(yat_core::action::Action::Search);
    assert!(app.prompt.is_none());
    // 碼表解析那一頁：可以搜。
    let row = yat_core::app::view_rows()
        .iter()
        .position(|r| {
            *r == yat_core::app::ViewRow::Item(yat_core::app::View::Single(
                yat_core::app::Analysis::Table,
            ))
        })
        .unwrap();
    app.select_view_row(row);
    app.apply(yat_core::action::Action::Search);
    for c in "yy".chars() {
        app.type_key(Typed::Char(c));
    }
    assert_eq!(app.query, "yy");
    app.type_key(Typed::Enter);
    assert_eq!(app.query, "yy", "Enter 留着搜索詞");
    app.apply(yat_core::action::Action::Search);
    app.type_key(Typed::Esc);
    assert_eq!(app.query, "", "Esc 清掉");
}

#[test]
fn settings_fields_read_and_write_like_the_website_form() {
    use yat_core::views::{field_text, set_field, toggle_field, FIELDS};
    let at = |k: &str| FIELDS.iter().position(|f| f.1 == k).unwrap();
    let mut raw = toy_scheme().archive.raw;
    assert_eq!(field_text(&raw, at("最大碼長")), "4");
    assert!(set_field(&mut raw, at("最大碼長"), "11").is_err());
    set_field(&mut raw, at("最大碼長"), " 5 ").unwrap();
    assert_eq!(raw["方案參數"]["最大碼長"], 5);
    set_field(&mut raw, at("編碼終止指示符列表"), "a, o、e  _").unwrap();
    assert_eq!(
        raw["方案參數"]["編碼終止指示符列表"],
        serde_json::json!(["a", "o", "e", "_"])
    );
    // 選重鍵：清空第 3 選就刪掉那一位，第 2 選留着。
    set_field(&mut raw, at("選重鍵表.3"), "").unwrap();
    assert_eq!(raw["方案參數"]["選重鍵表"], serde_json::json!({ "2": ";" }));
    assert!(set_field(&mut raw, at("選重鍵表.2"), ";;").is_err());
    toggle_field(&mut raw, at("出簡不出全")).unwrap();
    assert_eq!(raw["方案參數"]["出簡不出全"], true);
    toggle_field(&mut raw, at("分隔符")).unwrap();
    assert_eq!(field_text(&raw, at("分隔符")), "空格");
}

#[test]
fn editing_a_builtin_copies_it_and_recomputes_the_copy_with_the_new_parameters() {
    let mut app = App::new(vec![toy_scheme()]);
    app.sampling = small();
    let row = yat_core::app::view_rows()
        .iter()
        .position(|r| {
            *r == yat_core::app::ViewRow::Item(yat_core::app::View::Single(
                yat_core::app::Analysis::Settings,
            ))
        })
        .unwrap();
    app.select_view_row(row);
    app.focus = yat_core::action::Panel::Main;
    let field = yat_core::views::FIELDS
        .iter()
        .position(|f| f.1 == "最大碼長")
        .unwrap();
    app.cursor = (field, 0);
    app.apply(yat_core::action::Action::Enter);
    assert_eq!(app.schemes.len(), 2, "複製了一份");
    assert_eq!(app.scheme, 1);
    assert_eq!(
        app.schemes[0].archive.raw["方案參數"]["最大碼長"], 4,
        "原來那一份不動"
    );
    app.type_key(Typed::Backspace);
    app.type_key(Typed::Char('3'));
    app.type_key(Typed::Enter);
    let copy = &app.schemes[1];
    assert!(copy.source.edited);
    assert_eq!(copy.archive.raw["方案參數"]["最大碼長"], 3);
    assert_eq!(copy.origin, Origin::Computed(URL.into()));
    // 再改一次：改的還是這一份，不再複製。
    app.cursor = (field, 0);
    app.apply(yat_core::action::Action::Enter);
    app.type_key(Typed::Enter);
    assert_eq!(app.schemes.len(), 2);
    // 重算：碼表雖與存檔同一張，參數改過了，整份重算、換掉這一份。
    app.apply(yat_core::action::Action::Recompute);
    let request = app.request.take().unwrap();
    app.finish(env(TOY).run(request, &mut |_| {}));
    let copy = &app.schemes[1];
    assert!(!copy.source.edited);
    assert_eq!(copy.archive.raw["方案參數"]["最大碼長"], 3);
    assert_eq!(copy.origin, Origin::Computed(URL.into()));
    assert!(
        app.message.as_ref().is_some_and(|m| !m.error),
        "{:?}",
        app.message
    );
    assert!(copy.details.is_some());
}

#[test]
fn lines_that_are_not_single_characters_are_counted_and_the_source_is_previewable() {
    let mut config = yat_core::jsonc::parse(yat_core::load::SCHEME_TEMPLATE).unwrap();
    config["元數據"]["方案名"] = "玩具".into();
    let table = format!("# 註釋\n{TOY}詞語\tcy\nab\tx\n");
    let done =
        yat_core::compute::assess(table.as_bytes(), &config, &inputs(), None, &mut |_| {}).unwrap();
    assert_eq!(done.details.skipped_lines, 2, "詞語一行、非漢字一行");
    let scheme = Scheme {
        key: "toy".into(),
        name: "玩具".into(),
        group: String::new(),
        origin: Origin::Computed("toy.txt".into()),
        archive: Archive { raw: done.archive },
        details: Some(Arc::new(done.details)),
        source: Default::default(),
    };
    let rows = |d: &yat_core::doc::Doc| -> Vec<Vec<String>> {
        d.blocks
            .iter()
            .filter_map(|b| match b {
                yat_core::doc::Block::Table(t) => Some(
                    t.rows
                        .iter()
                        .map(|r| r.iter().map(|c| c.text.clone()).collect())
                        .collect::<Vec<_>>(),
                ),
                _ => None,
            })
            .flatten()
            .collect()
    };
    let raw = yat_core::views::code_table(&scheme, "詞語", true);
    assert_eq!(
        rows(&raw),
        vec![vec!["22".to_string(), "詞語\tcy".to_string()]]
    );
}

#[test]
fn only_schemes_added_this_session_can_be_removed() {
    let mut extra = toy_scheme();
    extra.origin = Origin::Computed("x.txt".into());
    let mut app = App::new(vec![toy_scheme(), extra, toy_scheme()]);
    app.reference = Some(2);
    app.focus = yat_core::action::Panel::Schemes;
    app.apply(yat_core::action::Action::Remove);
    assert_eq!(app.schemes.len(), 3, "內置的拿不掉");
    app.scheme = 1;
    app.apply(yat_core::action::Action::Remove);
    assert_eq!(app.schemes.len(), 2);
    assert_eq!(app.shown.len(), 2);
    assert_eq!(app.reference, Some(1), "參考方案的下標跟着挪");
}

#[test]
fn the_reference_can_be_picked_by_name() {
    let mut other = toy_scheme();
    other.name = "另一個".into();
    other.key = "other".into();
    let mut app = App::new(vec![toy_scheme(), other]);
    let row = yat_core::app::view_rows()
        .iter()
        .position(|r| {
            *r == yat_core::app::ViewRow::Item(yat_core::app::View::Single(
                yat_core::app::Analysis::Continuous,
            ))
        })
        .unwrap();
    app.select_view_row(row);
    app.apply(yat_core::action::Action::Search);
    assert_eq!(app.prompt.as_ref().unwrap().kind, PromptKind::Reference);
    for c in "另".chars() {
        app.type_key(Typed::Char(c));
    }
    app.type_key(Typed::Enter);
    assert_eq!(app.reference, Some(1));
    app.apply(yat_core::action::Action::Search);
    app.type_key(Typed::Enter);
    assert_eq!(app.reference, None, "空的是不顯示");
}

fn view_row(a: yat_core::app::Analysis) -> usize {
    yat_core::app::view_rows()
        .iter()
        .position(|r| *r == yat_core::app::ViewRow::Item(yat_core::app::View::Single(a)))
        .unwrap()
}

#[test]
fn an_open_edit_prompt_keeps_its_scheme_and_edits_wait_for_running_jobs() {
    let mut app = App::new(vec![toy_scheme(), toy_scheme()]);
    app.select_view_row(view_row(yat_core::app::Analysis::Settings));
    app.focus = yat_core::action::Panel::Main;
    let name = yat_core::views::FIELDS
        .iter()
        .position(|f| f.1 == "方案名")
        .unwrap();
    app.cursor = (name, 0);
    app.apply(yat_core::action::Action::Enter);
    let copy = app.scheme;
    // 輸入框開着時選中的方案換了（像背景的活加了一行）：改的仍是那一份複製。
    app.select_scheme(0);
    for c in "新".chars() {
        app.type_key(Typed::Char(c));
    }
    app.type_key(Typed::Enter);
    assert!(app.schemes[copy].name.ends_with('新'));
    assert_eq!(app.schemes[0].name, "玩具");
    // 跑着重算時不讓改。
    app.select_scheme(copy);
    app.apply(yat_core::action::Action::Recompute);
    assert!(app.busy.is_some());
    app.cursor = (name, 0);
    app.apply(yat_core::action::Action::Enter);
    assert!(app.prompt.is_none() && app.message.as_ref().unwrap().error);
    // 同一個內置方案再改一次：改的是已有的那一份，不多一行。
    app.finish(Outcome::Failed("x".into()));
    let rows = app.schemes.len();
    app.select_scheme(0);
    app.apply(yat_core::action::Action::Enter);
    app.type_key(Typed::Esc);
    assert_eq!(app.schemes.len(), rows);
    assert_eq!(app.scheme, copy);
}

#[test]
fn recomputing_the_same_new_table_twice_keeps_one_row() {
    const NEW: &str = "的\td\n的\tdeee\n一\ty\n一\tyyyy\n是\ts\n是\tsfgh\n";
    let mut app = App::new(vec![toy_scheme()]);
    for _ in 0..2 {
        app.select_scheme(0);
        app.finish(recompute(&env(NEW), toy_scheme(), small()));
    }
    assert_eq!(app.schemes.len(), 2);
    assert_eq!(app.scheme, 1);
}

#[test]
fn a_drill_closes_when_the_next_scheme_has_no_such_cell_and_the_bin_resets() {
    let mut bare = toy_scheme();
    bare.archive.raw["測評結果"]
        .as_object_mut()
        .unwrap()
        .remove("簡碼效率分析");
    let mut app = App::new(vec![toy_scheme(), bare]);
    app.select_view_row(view_row(yat_core::app::Analysis::ShortCode));
    app.focus = yat_core::action::Panel::Main;
    app.cursor = (1, 0);
    app.apply(yat_core::action::Action::Enter);
    assert!(app.drill.is_some());
    app.select_scheme(1);
    assert!(app.drill.is_none(), "沒有簡碼效率的方案：詳情關掉");
    app.select_view_row(view_row(yat_core::app::Analysis::Continuous));
    app.apply(yat_core::action::Action::Right);
    assert!(app.bin.is_some());
    app.select_view_row(view_row(yat_core::app::Analysis::Static));
    assert!(app.bin.is_none());
}

#[test]
fn export_writes_the_website_file_and_never_overwrites() {
    let dir = std::env::temp_dir().join(format!("yat-export-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let s = toy_scheme();
    let run = || {
        env(TOY).run(
            Request::Export {
                scheme: Box::new(s.clone()),
                dir: dir.clone(),
            },
            &mut |_| {},
        )
    };
    let first = run();
    let second = run();
    let name = yat_core::export::file_name(&s.archive);
    let text = std::fs::read_to_string(dir.join(&name)).unwrap();
    assert_eq!(text, yat_core::export::scheme_json(&s.archive) + "\n");
    assert!(
        matches!(first, Outcome::Done(ref m) if m.contains(&name)),
        "{first:?}"
    );
    let again = name.replace(".json", " (1).json");
    assert!(
        dir.join(&again).is_file(),
        "第二次加 (1)，不蓋第一份：{second:?}"
    );
    // 參數改過還沒重算：不讓匯出。
    let mut edited = s.clone();
    edited.source.edited = true;
    let mut app = App::new(vec![edited]);
    app.apply(yat_core::action::Action::Export);
    assert!(app.request.is_none() && app.message.as_ref().unwrap().error);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_state_file_round_trips_and_removing_a_scheme_forgets_it() {
    let dir = std::env::temp_dir().join(format!("yat-state-{}", std::process::id()));
    let path = dir.join("sub").join("state.json");
    let mut extra = toy_scheme();
    extra.key = "extra".into();
    extra.origin = Origin::Computed("/x/t.txt".into());
    let mut app = App::new(vec![toy_scheme(), extra]);
    app.shown[0] = false;
    app.opened = vec![PathBuf::from("/x/t.txt"), PathBuf::from("/x/u.json")];
    yat_core::state::save(&path, &app.state()).unwrap();
    let back = yat_core::state::load(&path);
    assert_eq!(back.hidden, ["toy"]);
    assert_eq!(back.opened.len(), 2);
    let mut fresh = App::new(vec![toy_scheme(), toy_scheme()]);
    fresh.restore(&back);
    assert_eq!(fresh.shown, [false, false], "同標識符的都移出");
    // 拿掉打開的那一個：不再記得它。
    app.focus = yat_core::action::Panel::Schemes;
    app.scheme = 1;
    app.apply(yat_core::action::Action::Remove);
    assert_eq!(app.opened, [PathBuf::from("/x/u.json")]);
    // 壞掉的檔當沒有。
    std::fs::write(&path, "{").unwrap();
    assert_eq!(yat_core::state::load(&path), Default::default());
    let _ = std::fs::remove_dir_all(&dir);
}
