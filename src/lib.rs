//! axross-amp as a library: the parts of the player (the binary is
//! `src/main.rs`; tests drive the window through [`app::App`]).

/// A line on stderr (the log, in the background): lost, never a panic,
/// when it cannot be written - a full disk under the log, a closed
/// terminal or pipe. (`eprintln!` panics then; in alsa-lib's handler, a C
/// callback, that aborted the player at alsa-lib's first line - review 2
/// of 0.17.1, N1.)
#[macro_export]
macro_rules! say {
    ($($arg:tt)*) => {{
        use ::std::io::Write as _;
        let _ = ::std::writeln!(::std::io::stderr().lock(), $($arg)*);
    }};
}

// (the texts of the window and the command line in de, en, pl and es:
// axross-shared's i18n/i18n.rs, copied - kit.lock; the catalogs are i18n/*.tsv)
#[macro_use]
#[allow(unsafe_code, clippy::all)]
#[rustfmt::skip]
pub mod i18n;

/// The texts of the four languages (`i18n/*.tsv`), compiled in.
pub const CATALOGS: i18n::Catalogs = i18n_catalogs!("../i18n");

/// The language the user asked for: `--lang` first, then the setting
/// (`auto`: the system's), then `AXROSS_LANG` and the locale - and German
/// where none of them names one of the four. Loads the catalogs.
pub fn start_language(cli: Option<i18n::Lang>, setting: &str) -> i18n::Lang {
    let over = cli
        .map(|l| l.code().to_string())
        .or_else(|| (setting != "auto").then(|| setting.to_string()));
    let lang = i18n::init(CATALOGS, over.as_deref());
    LANGUAGE_READY.store(true, std::sync::atomic::Ordering::SeqCst);
    lang
}

/// Whether the catalogs are loaded (the player's main loads them at its start).
static LANGUAGE_READY: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// The catalogs loaded with `lang` chosen (a window made by a test or by a
/// program that chooses its language itself).
pub fn load_language(lang: i18n::Lang) {
    i18n::load(CATALOGS, lang);
    LANGUAGE_READY.store(true, std::sync::atomic::Ordering::SeqCst);
}

/// The catalogs loaded in the system's language (German where it is none of
/// the four), unless a language was chosen already: for a program that makes
/// the window without the player's `main` (the Android app).
pub fn ensure_language() {
    if !LANGUAGE_READY.load(std::sync::atomic::Ordering::SeqCst) {
        start_language(None, "auto");
    }
}

/// A language chosen in the settings (`auto`: the system's, else German)
/// takes effect at once: every text is looked up per frame.
pub fn apply_language(setting: &str) {
    let over = (setting != "auto").then_some(setting);
    let (lang, _) = i18n::detect(over);
    i18n::set_lang(lang);
}

/// The catalogs loaded with English chosen (tests assert the English
/// texts; the language is process-wide, so it is set once, never swapped).
pub fn english_for_tests() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| load_language(i18n::Lang::En));
}

pub mod analyzer;
pub mod app;
pub mod bidi;
#[cfg(target_os = "linux")]
pub mod bluetooth;
#[cfg(target_os = "linux")]
pub mod bluetooth_keep;
#[cfg(target_os = "linux")]
pub mod bluetooth_ui;
pub mod cover;
pub mod covers;
pub mod design;
pub mod desktop_theme;
pub mod detach;
/// The log file, crash.log, thread dumps on `kill -USR1`, the GUI-stall
/// watchdog: axross-shared's diag/diag.rs, copied (kit.lock; not reformatted).
#[rustfmt::skip]
pub mod diag;
pub mod display;
pub mod engine;
pub mod eq;
pub mod fonts;
pub mod fspath;
pub mod graphics;
pub mod icon;
pub mod limiter;
pub mod macos_menu;
pub mod marquee;
pub mod meters;
pub mod mixer;
pub mod mixer_ui;
pub mod mp4edit;
#[cfg(target_os = "linux")]
pub mod mpris;
pub mod net;
pub mod offload;
pub mod playlist;
pub mod private_dir;
pub mod ring;
pub mod saver;
pub mod seektable;
pub mod state;
#[cfg(test)]
pub(crate) mod testdir;
pub mod theme;
#[cfg(not(target_os = "android"))]
pub mod tls;
pub mod update;
pub mod update_ui;
pub mod viz;
