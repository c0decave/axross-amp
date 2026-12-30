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
// axross-shared's i18n/i18n.rs, copied - kit.lock; the catalogs are
// i18n/*.tsv. Without a language said by the program - `load_language`,
// `start_language` - the first text takes the system's, else German.)
#[macro_use]
#[path = "i18n.rs"]
#[allow(unsafe_code, clippy::all)]
#[rustfmt::skip]
mod i18n_kit;

/// The i18n runtime; `tr`, `load`, `init`, `lang` and `set_lang` are this
/// crate's own (src/language.rs): no text is looked up without catalogs.
pub mod i18n {
    pub use crate::i18n_kit::*;
    pub use crate::language::{init, lang, load, set_lang, tr};
}

mod language;
pub use language::{
    CATALOGS, apply_language, english_for_tests, ensure_language, language_forced_by,
    load_language, start_language,
};

pub mod analyzer;
pub mod app;
pub mod background;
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
