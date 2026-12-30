//! The four languages (de, en, pl, es): the catalogs are complete, every
//! character has a glyph in the window's own fonts, no key is unused, no text
//! of the window is written in the code, the window fits at its default size
//! in every language, the language switches live, and the command line
//! speaks the language asked for.
//!
//! The language is process-wide: the tests of this file that change it hold
//! `LANGUAGE` while they do.

#[path = "support/player.rs"]
mod player;

use axross_amp::app::{App, Setup, Tab};
use axross_amp::i18n::testing::{check, missing_glyphs, parse_allow, unused_keys};
use axross_amp::i18n::{Lang, tr};
use axross_amp::{CATALOGS, t};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use player::{Scratch, settle};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

static LANGUAGE: Mutex<()> = Mutex::new(());

const ALLOW: &str = include_str!("../i18n/allow.txt");

fn pairs() -> Vec<(Lang, &'static str)> {
    CATALOGS.to_vec()
}

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

// ------------------------------------------------------------ the catalogs

/// The start of a call of the translation macro (written in two pieces: this file is scanned too).
const CALL: &str = concat!("t", "!(");

/// The keys of the calls of the macro and of `tr(` in the code (the call may break after its bracket, as
/// rustfmt does).
fn keys_in_code(dir: &Path) -> std::collections::BTreeSet<String> {
    let mut out = std::collections::BTreeSet::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        for e in std::fs::read_dir(&d).unwrap().flatten() {
            let p = e.path();
            if p.is_dir() {
                stack.push(p);
                continue;
            }
            if p.extension().is_none_or(|x| x != "rs")
                || p.file_name().is_some_and(|n| n == "i18n.rs")
            {
                continue;
            }
            let text = std::fs::read_to_string(&p).unwrap();
            for pat in [CALL, "tr("] {
                let mut rest = text.as_str();
                while let Some(i) = rest.find(pat) {
                    let before = rest[..i].chars().next_back();
                    rest = &rest[i + pat.len()..];
                    if before.is_some_and(|c| c.is_alphanumeric() || c == '_') {
                        continue;
                    }
                    if let Some(q) = rest.trim_start().strip_prefix('"')
                        && let Some(end) = q.find('"')
                    {
                        out.insert(q[..end].to_string());
                    }
                }
            }
        }
    }
    out
}

#[test]
fn the_catalogs_are_complete_in_all_four_languages() {
    let allow = parse_allow(ALLOW);
    let rep = check(&pairs(), &allow);
    assert!(rep.errors.is_empty(), "{:#?}", rep.errors);
    assert!(rep.warnings.is_empty(), "{:#?}", rep.warnings);
    for l in Lang::ALL {
        assert!(
            CATALOGS
                .iter()
                .any(|(c, t)| *c == l && t.lines().count() > 700),
            "{} is short",
            l.code()
        );
    }
}

#[test]
fn every_key_is_used_and_every_used_key_exists() {
    let allow = parse_allow(ALLOW);
    let used = keys_in_code(&root().join("src"));
    let unused = unused_keys(&pairs(), &used, &allow);
    assert!(unused.is_empty(), "keys no code uses: {unused:?}");
    // (a key the code names must be in every catalog: the lookup would
    // fall back to German or show the key itself)
    let _guard = LANGUAGE.lock().unwrap_or_else(|e| e.into_inner());
    for lang in Lang::ALL {
        axross_amp::i18n::load(CATALOGS, lang);
        for key in &used {
            if key.contains('{') || key.ends_with('.') {
                continue;
            }
            let found = tr(key, &[("count", 2.into())]);
            assert_ne!(&found, key, "{}: no text for {key}", lang.code());
        }
    }
    axross_amp::i18n::load(CATALOGS, Lang::En);
}

/// The window's own fonts (no system fonts: a gap would be hidden on the
/// machine that has them) draw every character of every catalog.
#[test]
fn the_bundled_fonts_have_every_glyph_of_the_catalogs() {
    let ctx = egui::Context::default();
    // (the fonts the player installs, without the system's extra faces: egui's own and Hack)
    ctx.set_fonts(axross_amp::fonts::Faces::default().definitions(false));
    let mut out = ctx.run_ui(Default::default(), |_| {});
    out.textures_delta.clear();
    let has = |c: char| ctx.fonts_mut(|f| f.has_glyph(&egui::FontId::proportional(14.0), c));
    let missing = missing_glyphs(&pairs(), &has);
    assert!(missing.is_empty(), "no glyph for: {missing:?}");
}

// ------------------------------------------------- no text written in the code

/// Calls that put a text on the screen: a string literal as one of their
/// arguments is a text of the window that no catalog translates.
const UI_CALLS: &[&str] = &[
    ".label(",
    ".button(",
    ".small_button(",
    ".menu_button(",
    "Button::new(",
    "Checkbox::new(",
    "RadioButton::new(",
    ".on_hover_text(",
    ".on_disabled_hover_text(",
    ".hint_text(",
    ".checkbox(",
    ".radio(",
    ".radio_value(",
    ".selectable_label(",
    ".selectable_value(",
    "Window::new(",
    "RichText::new(",
    "Label::new(",
    ".colored_label(",
    ".heading(",
    ".text(",
    ".accessible_name(",
    ".with_title(",
    ".selected_text(",
    ".hyperlink_to(",
    "ProgressBar::new(",
    ".submenu(",
    ".say(",
];

/// Literals that are no words of a language: names, symbols, key names.
const NOT_TEXT: &[&str] = &["axross-amp", "Bluetooth", "URL", "dB"];

fn is_words(lit: &str) -> bool {
    // (a placeholder or a symbol only is no text; a name or an address is none)
    let mut bare = String::new();
    let mut inside = false;
    for c in lit.chars() {
        match c {
            '{' => inside = true,
            '}' => inside = false,
            _ if !inside => bare.push(c),
            _ => {}
        }
    }
    let letters = bare.chars().filter(|c| c.is_alphabetic()).count();
    letters >= 2
        && !NOT_TEXT
            .iter()
            .any(|n| lit.trim() == *n || bare.trim() == *n)
        && !lit.starts_with("http")
        && !lit.starts_with("🎵")
}

/// The code of the window, up to its tests.
fn sources() -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut stack = vec![root().join("src")];
    while let Some(dir) = stack.pop() {
        for e in std::fs::read_dir(&dir).unwrap().flatten() {
            let p = e.path();
            if p.is_dir() {
                stack.push(p);
            } else if p.extension().is_some_and(|x| x == "rs") {
                let name = p.file_name().unwrap().to_string_lossy().into_owned();
                // (the shared kit's files, the tests' own modules)
                if !["i18n.rs", "diag.rs", "tests.rs", "testdir.rs"].contains(&name.as_str()) {
                    out.push(p);
                }
            }
        }
    }
    out.sort();
    out
}

/// The string literal that starts `after` (`"..."` or `&"..."` or
/// `format!("...")`), if there is one.
fn literal_at(after: &str) -> Option<&str> {
    let mut s = after.trim_start();
    s = s.strip_prefix('&').unwrap_or(s).trim_start();
    if let Some(r) = s.strip_prefix("format!(") {
        s = r.trim_start();
    }
    let s = s.strip_prefix('"')?;
    let mut end = 0;
    let bytes = s.as_bytes();
    while end < bytes.len() {
        match bytes[end] {
            b'\\' => end += 2,
            b'"' => return Some(&s[..end]),
            _ => end += 1,
        }
    }
    None
}

#[test]
fn no_text_of_the_window_is_written_in_the_code() {
    let mut bad = Vec::new();
    for path in sources() {
        let text = std::fs::read_to_string(&path).unwrap();
        let text = text
            .split("#[cfg(test)]")
            .next()
            .unwrap_or_default()
            .to_owned();
        for call in UI_CALLS {
            let mut from = 0;
            while let Some(i) = text[from..].find(call) {
                let at = from + i + call.len();
                from = at;
                if let Some(lit) = literal_at(&text[at..])
                    && is_words(lit)
                {
                    let line = text[..at].matches('\n').count() + 1;
                    bad.push(format!(
                        "{}:{line}: {call}\"{lit}\"",
                        path.strip_prefix(root()).unwrap().display()
                    ));
                }
            }
        }
    }
    assert!(
        bad.is_empty(),
        "texts written in the code (they belong in i18n/*.tsv, through t!): {bad:#?}"
    );
}

// ------------------------------------------------------------ the window

const WINDOW: egui::Vec2 = egui::vec2(620.0, 860.0);

/// The smallest window (main.rs: `with_min_inner_size`).
const SMALLEST: egui::Vec2 = egui::vec2(420.0, 420.0);

fn window(dir: &Path, args: Vec<String>, lang: Lang) -> Harness<'static, App> {
    window_of(dir, args, lang, WINDOW)
}

fn window_of(dir: &Path, args: Vec<String>, lang: Lang, size: egui::Vec2) -> Harness<'static, App> {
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
    settle(&mut h, 3);
    h
}

/// Every widget that reaches past the right edge of the window (the
/// accessibility tree has every widget, clipped or not).
fn overflow(h: &Harness<'_, App>) -> Vec<String> {
    past(h, WINDOW.x)
}

fn past(h: &Harness<'_, App>, width: f32) -> Vec<String> {
    let mut out = vec![];
    for n in h.root().children_recursive() {
        let Some(r) = n.accesskit_node().bounding_box() else {
            continue;
        };
        if r.x1 > width as f64 + 0.5 || r.x0 < -0.5 {
            out.push(format!(
                "{:?} {:?} reaches ({:.0}..{:.0}, {:.0})",
                n.accesskit_node().role(),
                n.accesskit_node().label(),
                r.x0,
                r.x1,
                r.y1
            ));
        }
    }
    out
}

fn shots() -> Option<PathBuf> {
    let dir = std::env::var_os("AMP_SCREENSHOTS").map(PathBuf::from)?;
    std::fs::create_dir_all(&dir).ok()?;
    Some(dir)
}

#[test]
fn the_window_fits_at_its_default_size_in_every_language() {
    let _guard = LANGUAGE.lock().unwrap_or_else(|e| e.into_inner());
    let home = Scratch::new("i18n-fit");
    let music = home.join("music");
    std::fs::create_dir_all(&music).unwrap();
    let files = player::tracks(&music, &["one.wav", "two.wav", "three.wav"], 1.0);
    let mut bad = Vec::new();
    for lang in Lang::ALL {
        let code = lang.code();
        // -- nothing to play
        let mut h = window(&home.join(code), vec![], lang);
        settle(&mut h, 3);
        for o in overflow(&h) {
            bad.push(format!("{code}, empty: {o}"));
        }
        if let Some(dir) = shots() {
            let image = h.render().unwrap();
            image.save(dir.join(format!("empty-{code}.png"))).unwrap();
        }
        // -- the add-a-stream window
        h.get_by_label(&t!("button.url")).click();
        settle(&mut h, 4);
        for o in overflow(&h) {
            bad.push(format!("{code}, add a stream: {o}"));
        }
        h.key_press(egui::Key::Escape);
        settle(&mut h, 3);
        drop(h);
        // -- tracks in the list
        let mut h = window(&home.join(format!("{code}-2")), files.clone(), lang);
        settle(&mut h, 10);
        for o in overflow(&h) {
            bad.push(format!("{code}, player: {o}"));
        }
        if let Some(dir) = shots() {
            let image = h.render().unwrap();
            image.save(dir.join(format!("window-{code}.png"))).unwrap();
        }
        // -- the equalizer
        h.get_by_label(&t!("lower.equalizer")).click();
        settle(&mut h, 4);
        for o in overflow(&h) {
            bad.push(format!("{code}, equalizer: {o}"));
        }
        h.get_by_label_contains(&t!("lower.playlist_short", n = 3).replace("  3", ""))
            .click();
        settle(&mut h, 3);
        // -- the gear's menu and its submenus
        h.get_by_label("⚙").click();
        settle(&mut h, 4);
        for o in overflow(&h) {
            bad.push(format!("{code}, gear menu: {o}"));
        }
        for sub in [
            "menu.gear.options",
            "menu.gear.theme",
            "menu.gear.colours",
            "menu.gear.design",
            "menu.gear.display",
        ] {
            let name = tr(sub, &[]);
            if let Some(b) = h.query_by_label(&name) {
                b.click();
                settle(&mut h, 4);
                for o in overflow(&h) {
                    bad.push(format!("{code}, {name}: {o}"));
                }
                if sub == "menu.gear.options"
                    && let Some(shots) = shots()
                {
                    let image = h.render().unwrap();
                    image
                        .save(shots.join(format!("options-{code}.png")))
                        .unwrap();
                }
            } else {
                bad.push(format!("{code}: the menu has no {name}"));
            }
        }
        h.key_press(egui::Key::Escape);
        settle(&mut h, 3);
        // -- the mixer and Bluetooth tabs
        for (tab, key) in [(Tab::Mixer, "tab.mixer"), (Tab::Bluetooth, "")] {
            let name = if key.is_empty() {
                "Bluetooth".to_owned()
            } else {
                tr(key, &[])
            };
            h.get_by_label(&name).click();
            settle(&mut h, 8);
            assert_eq!(h.state().tab(), tab, "{code}");
            for o in overflow(&h) {
                bad.push(format!("{code}, {name} tab: {o}"));
            }
            if tab == Tab::Mixer
                && let Some(dir) = shots()
            {
                let image = h.render().unwrap();
                image.save(dir.join(format!("mixer-{code}.png"))).unwrap();
            }
        }
    }
    axross_amp::i18n::load(CATALOGS, Lang::En);
    assert!(bad.is_empty(), "drawn beyond the window: {bad:#?}");
}

#[test]
fn the_menus_and_the_file_dialog_fit_the_smallest_window_in_every_language() {
    let _guard = LANGUAGE.lock().unwrap_or_else(|e| e.into_inner());
    // (the file dialog opens in the current folder, and its path bar shows
    // the end of a long path: the rest is scrolled out on the left, unseen.
    // In "/" there is nothing to scroll, wherever the tests run)
    #[cfg(unix)]
    std::env::set_current_dir("/").unwrap();
    let home = Scratch::new("i18n-small");
    let mut bad = Vec::new();
    for lang in Lang::ALL {
        let code = lang.code();
        let shot = |h: &mut Harness<'_, App>, name: &str| {
            if let Some(dir) = shots() {
                let image = h.render().unwrap();
                image
                    .save(dir.join(format!("small-{name}-{code}.png")))
                    .unwrap();
            }
        };
        let mut h = window_of(&home.join(code), vec![], lang, SMALLEST);
        h.get_by_label("⚙").click();
        settle(&mut h, 4);
        for o in past(&h, SMALLEST.x) {
            bad.push(format!("{code}, gear menu: {o}"));
        }
        shot(&mut h, "gear");
        h.get_by_label(&tr("menu.gear.options", &[])).click();
        settle(&mut h, 8);
        for o in past(&h, SMALLEST.x) {
            bad.push(format!("{code}, options: {o}"));
        }
        shot(&mut h, "options");
        h.key_press(egui::Key::Escape);
        settle(&mut h, 3);
        h.key_press(egui::Key::Escape);
        settle(&mut h, 3);
        drop(h);
        let mut h = window_of(&home.join(code), vec![], lang, SMALLEST);
        h.get_by_label(&t!("button.files")).click();
        settle(&mut h, 8);
        // (its window's resize handles lie on the edge, unseen)
        for o in past(&h, SMALLEST.x) {
            if !o.starts_with("Splitter") {
                bad.push(format!("{code}, file dialog: {o}"));
            }
        }
        // the Cancel button whole, inside the dialog's frame
        let words = t!("filedialog.cancel_button");
        let cancel = h.get_by_label_contains(&words);
        let left = cancel.accesskit_node().bounding_box().unwrap().x0;
        if left < 6.0 {
            bad.push(format!("{code}, file dialog: Cancel starts at {left}"));
        }
        // (and the places, beside which it was cut, are not there)
        if h.query_by_label(&t!("filedialog.heading_places")).is_some() {
            bad.push(format!(
                "{code}, file dialog: the places beside the buttons"
            ));
        }
        shot(&mut h, "files");
    }
    axross_amp::i18n::load(CATALOGS, Lang::En);
    assert!(bad.is_empty(), "drawn beyond the window: {bad:#?}");
}

#[test]
fn polish_counts_use_the_four_forms() {
    let _guard = LANGUAGE.lock().unwrap_or_else(|e| e.into_inner());
    axross_amp::i18n::load(CATALOGS, Lang::Pl);
    let n = |c: usize| t!("playlist.album_tracks", count = c);
    assert_eq!(n(1), "1 utwór");
    assert_eq!(n(2), "2 utwory");
    assert_eq!(n(5), "5 utworów");
    assert_eq!(n(12), "12 utworów");
    assert_eq!(n(22), "22 utwory");
    assert_eq!(n(0), "0 utworów");
    assert_eq!(t!("playlist.album_tracks", count = 1.5f64), "1.5 utworu");
    axross_amp::i18n::load(CATALOGS, Lang::En);
}

#[test]
fn the_language_switches_live_and_back() {
    let _guard = LANGUAGE.lock().unwrap_or_else(|e| e.into_inner());
    axross_amp::i18n::load(CATALOGS, Lang::De);
    assert_eq!(t!("tab.mixer"), "Mixer");
    assert_eq!(t!("menu.quit"), "Beenden");
    axross_amp::i18n::set_lang(Lang::Pl);
    assert_eq!(t!("menu.quit"), "Zakończ");
    axross_amp::apply_language("es");
    assert_eq!(t!("menu.quit"), "Salir");
    axross_amp::apply_language("en");
    assert_eq!(t!("menu.quit"), "Quit");
    axross_amp::i18n::load(CATALOGS, Lang::En);
}

/// A language chosen in Options changes the open window's texts at once and
/// is kept in the settings.
#[test]
fn the_options_menu_switches_the_window_live() {
    let _guard = LANGUAGE.lock().unwrap_or_else(|e| e.into_inner());
    let home = Scratch::new("i18n-live");
    std::fs::create_dir_all(home.join("music")).unwrap();
    let files = player::tracks(&home.join("music"), &["a.wav"], 1.0);
    let mut h = window(&home, files, Lang::En);
    settle(&mut h, 5);
    h.get_by_label("⚙").click();
    settle(&mut h, 3);
    h.get_by_label("Options").click();
    settle(&mut h, 3);
    h.get_by_label(Lang::Pl.native_name()).click();
    settle(&mut h, 4);
    assert_eq!(axross_amp::i18n::lang(), Lang::Pl);
    // (the tab row says it in Polish now)
    h.key_press(egui::Key::Escape);
    settle(&mut h, 4);
    assert!(
        h.query_by_label(&t!("tab.player")).is_some(),
        "the tab is not in Polish"
    );
    assert_eq!(t!("tab.player"), "Odtwarzacz");
    // (written to the settings, to come back at the next start)
    let mut saved = false;
    for _ in 0..100 {
        settle(&mut h, 2);
        let text = std::fs::read_to_string(home.join("config/media_player.json"))
            .or_else(|_| std::fs::read_to_string(home.join("config/amp.json")))
            .unwrap_or_default();
        let any = std::fs::read_dir(home.join("config"))
            .map(|d| {
                d.flatten().any(|e| {
                    std::fs::read_to_string(e.path())
                        .map(|t| {
                            t.contains("\"language\": \"pl\"") || t.contains("\"language\":\"pl\"")
                        })
                        .unwrap_or(false)
                })
            })
            .unwrap_or(false);
        if any || text.contains("\"pl\"") {
            saved = true;
            break;
        }
    }
    assert!(saved, "the language is not in the settings");
    // (`--lang` decides the run: the menu says so, and a choice there
    // waits for a run without it)
    axross_amp::start_language(Some(Lang::En), "auto");
    let by = t!("options.language_forced", by = "--lang");
    settle(&mut h, 3);
    h.get_by_label("⚙").click();
    settle(&mut h, 3);
    h.get_by_label("Options").click();
    settle(&mut h, 3);
    assert!(h.query_by_label(&by).is_some(), "the menu does not say it");
    h.get_by_label(Lang::Es.native_name()).click();
    settle(&mut h, 4);
    let lang = axross_amp::i18n::lang();
    axross_amp::start_language(None, "auto");
    axross_amp::i18n::load(CATALOGS, Lang::En);
    assert_eq!(lang, Lang::En);
}

#[test]
fn the_variable_comes_before_the_saved_setting() {
    let home = Scratch::new("i18n-order");
    let config = home.join(".config/axross");
    std::fs::create_dir_all(&config).unwrap();
    std::fs::write(config.join("axross-amp.json"), r#"{"language":"de"}"#).unwrap();
    let dir = home.join("").to_string_lossy().into_owned();
    let says = |args: &[&str], env: &[(&str, &str)], word: &str| {
        let mut env = env.to_vec();
        env.push(("HOME", &dir));
        env.push(("USERPROFILE", &dir));
        let out = run(args, &env);
        let text = String::from_utf8_lossy(&out.stdout).into_owned();
        assert!(text.contains(word), "{args:?} {env:?}: {text}");
    };
    // (Windows finds the home folder without these variables)
    if cfg!(not(windows)) {
        says(
            &["--help"],
            &[("LANG", "es_ES")],
            "Spielt lokale Audiodateien",
        );
    }
    says(&["--help"], &[("AXROSS_LANG", "en")], "Play local audio");
    says(
        &["--help", "--lang=pl"],
        &[("AXROSS_LANG", "en")],
        "Odtwarza",
    );
}

// ------------------------------------------------------- the command line

fn run(args: &[&str], env: &[(&str, &str)]) -> std::process::Output {
    let mut c = std::process::Command::new(env!("CARGO_BIN_EXE_axross-amp"));
    c.args(args)
        .env_remove("AXROSS_LANG")
        .env_remove("LC_ALL")
        .env_remove("LC_MESSAGES")
        .env_remove("LANG");
    for (k, v) in env {
        c.env(k, v);
    }
    c.output().unwrap()
}

#[test]
fn help_speaks_the_language_asked_for() {
    for (flag, word) in [
        ("de", "Spielt lokale Audiodateien"),
        ("en", "Play local audio"),
        ("pl", "Odtwarza lokalne pliki audio"),
        ("es", "Reproduce audio local"),
    ] {
        let out = run(&["--help", "--lang", flag], &[]);
        let text = String::from_utf8_lossy(&out.stdout).into_owned();
        assert!(text.contains(word), "--lang {flag}: {text}");
        assert!(text.contains("--lang"), "{text}");
        // the environment's variable says it too (and --lang wins)
        let out = run(&["--help"], &[("AXROSS_LANG", flag)]);
        let text = String::from_utf8_lossy(&out.stdout).into_owned();
        assert!(text.contains(word), "AXROSS_LANG={flag}: {text}");
    }
    let out = run(&["--help", "--lang=pl"], &[("AXROSS_LANG", "es")]);
    assert!(String::from_utf8_lossy(&out.stdout).contains("Odtwarza"));
}

#[test]
fn without_a_choice_the_system_language_decides_and_german_is_the_rest() {
    let de = |out: std::process::Output| {
        String::from_utf8_lossy(&out.stdout).contains("Spielt lokale Audiodateien")
    };
    assert!(de(run(&["--help"], &[])), "no variable: German");
    assert!(
        de(run(&["--help"], &[("LANG", "fr_FR.UTF-8")])),
        "French: German"
    );
    let pl = run(&["--help"], &[("LANG", "pl_PL.UTF-8")]);
    assert!(String::from_utf8_lossy(&pl.stdout).contains("Odtwarza"));
    let es = run(&["--help"], &[("LC_ALL", "es_MX.UTF-8"), ("LANG", "de_DE")]);
    assert!(String::from_utf8_lossy(&es.stdout).contains("Reproduce"));
    let en = run(&["--help"], &[("LANG", "en_GB")]);
    assert!(String::from_utf8_lossy(&en.stdout).contains("Play local audio"));
}

#[test]
fn a_language_that_is_none_of_the_four_is_refused() {
    let out = run(&["--lang", "fr", "--help"], &[("AXROSS_LANG", "en")]);
    assert_eq!(out.status.code(), Some(2));
    let said = String::from_utf8_lossy(&out.stderr).into_owned();
    assert!(said.contains("fr"), "{said}");
}

#[test]
fn one_file_added_twice_is_counted_in_the_singular() {
    let _guard = LANGUAGE.lock().unwrap_or_else(|e| e.into_inner());
    let home = Scratch::new("i18n-count");
    std::fs::create_dir_all(home.join("music")).unwrap();
    let mut files = player::tracks(&home.join("music"), &["a.wav"], 1.0);
    files.push(files[0].clone());
    let mut h = window(&home, files, Lang::Es);
    for _ in 0..100 {
        settle(&mut h, 2);
        if !h.state().status().is_empty() {
            break;
        }
    }
    let status = h.state().status().to_owned();
    axross_amp::i18n::load(CATALOGS, Lang::En);
    assert!(status.starts_with("1 añadida; 1 ya está "), "{status}");
}
