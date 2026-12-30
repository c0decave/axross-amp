//! No connection nobody ordered without asking: before the first automatic
//! update check the player asks, and nothing is sent before the answer. The
//! server is a counting fake; no real host is reached.

#[path = "support/player.rs"]
mod player;

use axross_amp::app::{App, Setup};
use axross_amp::update::{Fetch, Network, Reply, UpdateMode, Version, detect};
use axross_amp::update_ui::{Source, Updater};
use axross_amp::{i18n::Lang, t};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use player::{Scratch, settle};
use std::io::Cursor;
use std::path::Path;
use std::sync::{Arc, Mutex};

#[derive(Default)]
struct Counting(Mutex<Vec<String>>);

impl Fetch for Counting {
    fn get(&self, url: &str) -> Result<Reply, String> {
        self.0.lock().unwrap().push(url.to_owned());
        let body = br#"{"tag_name":"v99.0.0","assets":[]}"#.to_vec();
        Ok(Reply {
            status: 200,
            location: None,
            length: Some(body.len() as u64),
            body: Box::new(Cursor::new(body)),
        })
    }
}

fn usable() -> Network {
    Network::default()
}
fn metered() -> Network {
    Network {
        offline: None,
        metered: Some(true),
    }
}

/// A release binary's updater in `dir`, asking `server`.
fn updater(dir: &Path, server: &Arc<Counting>, network: fn() -> Network) -> Updater {
    let program = dir.join("axross-amp");
    std::fs::write(&program, b"old").unwrap();
    let install = detect("linux", "x86_64", &program, None, None);
    assert!(install.can_update());
    Updater::with_source(
        install,
        Source {
            web: server.clone(),
            keys: Vec::new(),
            cache: dir.join("cache"),
            self_test: |_, _| Ok(()),
            network,
            current: Version(0, 18, 0),
        },
    )
}

const SIZE: egui::Vec2 = egui::vec2(620.0, 860.0);

/// A start of the player with the settings in `dir`.
fn start(
    dir: &Path,
    server: &Arc<Counting>,
    network: fn() -> Network,
    size: egui::Vec2,
    lang: Lang,
) -> Harness<'static, App> {
    start_with(dir, server, network, size, lang, Vec::new())
}

fn start_with(
    dir: &Path,
    server: &Arc<Counting>,
    network: fn() -> Network,
    size: egui::Vec2,
    lang: Lang,
    args: Vec<String>,
) -> Harness<'static, App> {
    let setup = Setup {
        config_dir: dir.join("config"),
        desktop: false,
        desktop_bus: None,
        headless_audio: true,
        stand_in_covers: false,
        language: Some(lang),
    };
    let mut h = Harness::builder()
        .with_size(size)
        .with_step_dt(0.05)
        .build_eframe(move |cc| App::with_setup(cc, args.clone(), setup.clone()));
    let u = updater(dir, server, network);
    h.state_mut().set_updater(u);
    wait(&mut h);
    h
}

/// Frames, with time for the updater's threads.
fn wait(h: &mut Harness<'static, App>) {
    for _ in 0..15 {
        settle(h, 1);
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
}

fn asked(h: &Harness<'_, App>) -> bool {
    h.query_by_label(&t!("update.ask_text")).is_some()
}

fn count(server: &Counting) -> usize {
    server.0.lock().unwrap().len()
}

fn saved(dir: &Path) -> UpdateMode {
    axross_amp::state::read_amp(&dir.join("config/axross-amp.json")).update_mode
}

#[test]
fn nothing_is_sent_before_the_answer_and_each_answer_holds() {
    axross_amp::english_for_tests();
    // (the button, the requests in this run, the setting kept, asked again)
    for (button, sent, kept, again) in [
        ("update.ask_always", 1, UpdateMode::Notify, false),
        ("update.ask_once", 1, UpdateMode::Ask, true),
        ("update.ask_no", 0, UpdateMode::Ask, true),
    ] {
        let dir = Scratch::new("ask");
        let server = Arc::new(Counting::default());
        let mut h = start(&dir, &server, usable, SIZE, Lang::En);
        assert!(asked(&h), "{button}: no question");
        assert!(h.ctx.memory(|m| m.focused()).is_none(), "focus taken");
        assert_eq!(count(&server), 0, "{button}: sent before the answer");
        h.get_by_label(&axross_amp::i18n::tr(button, &[])).click();
        wait(&mut h);
        assert_eq!(count(&server), sent, "{button}");
        assert!(!asked(&h), "{button}: the question stays");
        drop(h);
        assert_eq!(saved(&dir), kept, "{button}");
        // the next start
        let server = Arc::new(Counting::default());
        let h = start(&dir, &server, usable, SIZE, Lang::En);
        assert_eq!(asked(&h), again, "{button}: after a restart");
        assert_eq!(
            count(&server),
            usize::from(!again),
            "{button}: after a restart"
        );
    }
}

#[test]
fn closing_without_an_answer_is_no() {
    axross_amp::english_for_tests();
    let dir = Scratch::new("ask-closed");
    let server = Arc::new(Counting::default());
    let h = start(&dir, &server, usable, SIZE, Lang::En);
    assert!(asked(&h));
    drop(h);
    assert_eq!(count(&server), 0);
    assert_eq!(saved(&dir), UpdateMode::Ask);
}

/// What 0.17 wrote: its default "notify" is no choice (asked once); what
/// only a user can have set stays.
#[test]
fn an_old_settings_file() {
    axross_amp::english_for_tests();
    for (file, mode, question, sent) in [
        (
            r#"{"update_mode":"notify","update_check":true}"#,
            UpdateMode::Ask,
            true,
            0,
        ),
        (
            r#"{"update_mode":"off","update_check":false}"#,
            UpdateMode::Off,
            false,
            0,
        ),
        (
            r#"{"update_mode":"install","update_check":true}"#,
            UpdateMode::Install,
            false,
            1,
        ),
        (r#"{"update_check":true}"#, UpdateMode::Notify, false, 1),
        (r#"{"update_check":false}"#, UpdateMode::Off, false, 0),
        (
            r#"{"update_mode":"notify","update_chosen":true}"#,
            UpdateMode::Notify,
            false,
            1,
        ),
        ("{}", UpdateMode::Ask, true, 0),
    ] {
        let dir = Scratch::new("ask-old");
        std::fs::create_dir_all(dir.join("config")).unwrap();
        std::fs::write(dir.join("config/axross-amp.json"), file).unwrap();
        assert_eq!(saved(&dir), mode, "{file}");
        let server = Arc::new(Counting::default());
        let h = start(&dir, &server, usable, SIZE, Lang::En);
        assert_eq!(asked(&h), question, "{file}");
        assert_eq!(count(&server), sent, "{file}");
        // (and what is written back reads the same)
        let path = dir.join("config/axross-amp.json");
        let settings = axross_amp::state::read_amp(&path);
        axross_amp::state::write_amp(&path, &settings).unwrap();
        assert_eq!(saved(&dir), mode, "{file}: written back");
        // an older version, which does not know "ask", looks for nothing
        if mode == UpdateMode::Ask {
            let text = std::fs::read_to_string(&path).unwrap();
            let v: serde_json::Value = serde_json::from_str(&text).unwrap();
            assert_eq!(v["update_check"], false, "{text}");
        }
    }
}

#[test]
fn a_metered_network_gets_no_question() {
    axross_amp::english_for_tests();
    let dir = Scratch::new("ask-metered");
    let server = Arc::new(Counting::default());
    let h = start(&dir, &server, metered, SIZE, Lang::En);
    assert!(!asked(&h));
    assert_eq!(count(&server), 0);
}

#[test]
fn a_platform_without_releases_has_nothing_to_ask() {
    let android = detect("android", "aarch64", Path::new("/data/app/x"), None, None);
    assert!(!android.can_update());
}

/// The question whole in the smallest window, in every language.
#[test]
fn the_question_fits_the_smallest_window() {
    static LOCK: Mutex<()> = Mutex::new(());
    let _lock = LOCK.lock();
    axross_amp::english_for_tests();
    // (a process of its own would be needed to change the language beside
    // the other tests: the child below)
    for lang in Lang::ALL {
        let out = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "fit_child", "--nocapture"])
            .env("AMP_TEST_ASK_LANG", lang.code())
            .output()
            .unwrap();
        let said = String::from_utf8_lossy(&out.stdout).into_owned();
        assert!(out.status.success(), "{}: {said}", lang.code());
    }
}

#[test]
fn fit_child() {
    let Ok(code) = std::env::var("AMP_TEST_ASK_LANG") else {
        return;
    };
    let lang = Lang::from_tag(&code).unwrap();
    axross_amp::load_language(lang);
    let dir = Scratch::new("ask-fit");
    let server = Arc::new(Counting::default());
    let size = egui::vec2(420.0, 420.0);
    let mut h = start(&dir, &server, usable, size, lang);
    for key in [
        "update.ask_text",
        "update.ask_off",
        "update.ask_always",
        "update.ask_once",
        "update.ask_no",
    ] {
        let words = axross_amp::i18n::tr(key, &[]);
        let r = h
            .get_by_label(&words)
            .accesskit_node()
            .bounding_box()
            .unwrap();
        assert!(
            r.x0 >= 0.0 && r.x1 <= 420.5 && r.y0 >= 0.0 && r.y1 <= 420.5,
            "{key}: {r:?}"
        );
    }
    if let Some(shots) = std::env::var_os("AMP_SCREENSHOTS") {
        h.render()
            .unwrap()
            .save(Path::new(&shots).join(format!("ask-{code}.png")))
            .unwrap();
    }
    drop(h);
    // what plays stays in sight: the transport is above the question
    let dir = Scratch::new("ask-fit-playing");
    let tracks = player::tracks(&dir, &["a.wav", "b.wav"], 20.0);
    let mut h = start_with(&dir, &server, usable, size, lang, tracks);
    if let Some(shots) = std::env::var_os("AMP_SCREENSHOTS") {
        h.render()
            .unwrap()
            .save(Path::new(&shots).join(format!("ask-playing-{code}.png")))
            .unwrap();
    }
    let top = h
        .get_by_label(&t!("update.ask_text"))
        .accesskit_node()
        .bounding_box()
        .unwrap()
        .y0;
    let pause = h
        .get_by_label(&t!("transport.pause"))
        .accesskit_node()
        .bounding_box()
        .unwrap();
    assert!(
        pause.y1 <= top,
        "{code}: {pause:?} under the question at {top}"
    );
}

/// A radio station that was the current track: not connected to at the
/// start, only when played.
#[test]
fn a_restored_radio_is_not_connected_to_until_played() {
    axross_amp::english_for_tests();
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let url = format!("http://{}/live", listener.local_addr().unwrap());
    let dir = Scratch::new("ask-radio");
    std::fs::create_dir_all(dir.join("config")).unwrap();
    std::fs::write(
        dir.join("config/media_player.json"),
        serde_json::json!({"tracks": [{"path": url, "title": "R"}], "current": 0}).to_string(),
    )
    .unwrap();
    let server = Arc::new(Counting::default());
    let mut h = start(&dir, &server, metered, SIZE, Lang::En);
    wait(&mut h);
    assert!(listener.accept().is_err(), "connected at the start");
    h.key_press(egui::Key::Space);
    let end = std::time::Instant::now() + std::time::Duration::from_secs(10);
    while listener.accept().is_err() {
        assert!(std::time::Instant::now() < end, "never connected");
        wait(&mut h);
    }
}
