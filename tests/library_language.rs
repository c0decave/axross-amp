//! The crate used as a library without the window's `App` (the Android app,
//! any other program): what it says are sentences, never catalog keys - in
//! the system's language, else German (src/language.rs).
//!
//! The language is process-wide and chosen once, so every case is a process
//! of its own: this test run again, with the environment of the case.

use axross_amp::engine::{Command, Engine, Event};
use axross_amp::i18n::{self, Lang};
use std::time::{Duration, Instant};

const CASE: &str = "AMP_TEST_LIBRARY_CASE";

/// What the engine says about a file that is not there.
fn engine_says() -> String {
    let engine = Engine::start_headless(|| {});
    engine.send(Command::Load {
        path: "/nonexistent/axross-amp-library-test.wav".into(),
        start_ms: 0,
        play: false,
        generation: 1,
    });
    let end = Instant::now() + Duration::from_secs(20);
    while Instant::now() < end {
        if let Ok(Event::Failed { message, .. }) =
            engine.events.recv_timeout(Duration::from_millis(100))
        {
            return message;
        }
    }
    panic!("the engine said nothing");
}

/// The child: says what the engine and a face's lookup say.
#[test]
fn child() {
    let Ok(case) = std::env::var(CASE) else {
        return;
    };
    // (a program that says its language before the first text keeps it)
    if case == "told" {
        axross_amp::load_language(Lang::Es);
    }
    let said = engine_says();
    println!("\nENGINE {said}");
    println!("FACE {}", i18n::tr("viz.integrated", &[]));
}

fn run(case: &str, env: &[(&str, &str)]) -> (String, String) {
    let mut c = std::process::Command::new(std::env::current_exe().unwrap());
    c.args(["--exact", "child", "--nocapture", "--test-threads=1"])
        .env(CASE, case)
        .env_remove("AXROSS_LANG")
        .env_remove("LC_ALL")
        .env_remove("LC_MESSAGES")
        .env_remove("LANG");
    for (k, v) in env {
        c.env(k, v);
    }
    let out = c.output().unwrap();
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    let line = |p: &str| {
        text.lines()
            .find_map(|l| l.strip_prefix(p))
            .unwrap_or_else(|| panic!("{case}: no {p} in {text}"))
            .to_owned()
    };
    (line("ENGINE "), line("FACE "))
}

#[test]
fn a_program_without_the_window_gets_sentences_not_keys() {
    let text = |lang: Lang, key: &str| {
        let (_, catalog) = axross_amp::CATALOGS
            .iter()
            .find(|(l, _)| *l == lang)
            .unwrap();
        catalog
            .lines()
            .find_map(|l| l.strip_prefix(key)?.strip_prefix('\t'))
            .unwrap()
            .to_owned()
    };
    // (macOS and Windows ask the system's own list where no variable
    // decides: German is what Linux and Android fall back to)
    let nothing = if cfg!(any(target_os = "macos", windows)) {
        i18n::detect_with(None, &|_| None, &i18n::system_languages).0
    } else {
        Lang::De
    };
    for (case, env, lang) in [
        ("plain", vec![], nothing),
        ("locale", vec![("LANG", "pl_PL.UTF-8")], Lang::Pl),
        (
            "variable",
            vec![("AXROSS_LANG", "en"), ("LANG", "de_DE")],
            Lang::En,
        ),
        ("told", vec![("AXROSS_LANG", "en")], Lang::Es),
    ] {
        let (engine, face) = run(case, &env);
        assert_eq!(engine, text(lang, "engine.err.no_file"), "{case}");
        assert_eq!(face, text(lang, "viz.integrated"), "{case}");
    }
}

/// The order of the choice: `--lang`, `AXROSS_LANG`, the setting, the
/// system's, German - at the start and when the setting is changed.
#[test]
fn order_child() {
    let Ok(case) = std::env::var(CASE) else {
        return;
    };
    let cli = (case == "command line").then_some(Lang::Pl);
    let start = axross_amp::start_language(cli, "de");
    axross_amp::apply_language("es");
    println!(
        "\nORDER {} {} {}",
        start.code(),
        i18n::lang().code(),
        axross_amp::language_forced_by().unwrap_or("-")
    );
}

#[test]
fn the_command_line_and_the_variable_come_before_the_setting() {
    for (case, env, said) in [
        ("setting", vec![("LANG", "pl_PL")], "de es -"),
        (
            "not one of the four",
            vec![("AXROSS_LANG", "fr")],
            "de es -",
        ),
        ("variable", vec![("AXROSS_LANG", "en")], "en en AXROSS_LANG"),
        ("command line", vec![("AXROSS_LANG", "en")], "pl pl --lang"),
    ] {
        let mut c = std::process::Command::new(std::env::current_exe().unwrap());
        c.args(["--exact", "order_child", "--nocapture", "--test-threads=1"])
            .env(CASE, case)
            .env_remove("AXROSS_LANG");
        for (k, v) in env {
            c.env(k, v);
        }
        let out = c.output().unwrap();
        let text = String::from_utf8_lossy(&out.stdout).into_owned();
        assert!(
            text.lines().any(|l| l == format!("ORDER {said}")),
            "{case}: {text}"
        );
    }
}
