//! Which language the texts are in: the order of the choice, and the one
//! door every lookup goes through. The runtime is axross-shared's
//! `src/i18n.rs` (copied, kit.lock); `crate::i18n` is that runtime with the
//! functions below in place of its own, so that no entry point - the
//! player, a program using this crate without its window (the Android app),
//! a test - gets a bare key.

use crate::i18n_kit as kit;
use kit::{Catalogs, Lang, Value};
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};

/// The texts of the four languages (`i18n/*.tsv`), compiled in.
pub const CATALOGS: Catalogs = i18n_catalogs!("../i18n");

/// Whether catalogs are loaded. Read at every lookup: one atomic load.
static LOADED: AtomicBool = AtomicBool::new(false);
/// Held while catalogs are loaded, so that the default never comes over a
/// language chosen meanwhile.
static LOADING: Mutex<()> = Mutex::new(());
/// `--lang` of this run: 0 none, else the place in `Lang::ALL` plus one.
static COMMAND_LINE: AtomicU8 = AtomicU8::new(0);

fn loading() -> MutexGuard<'static, ()> {
    LOADING.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The catalogs loaded when the program did not say a language: the
/// system's (`AXROSS_LANG`, the locale, the system's list), else German.
pub fn ensure_language() {
    if !LOADED.load(Ordering::Acquire) {
        let _guard = loading();
        if !LOADED.load(Ordering::Acquire) {
            kit::load(CATALOGS, kit::detect(None).0);
            LOADED.store(true, Ordering::Release);
        }
    }
}

/// `kit::load`, noted: nothing loads the default over it.
pub fn load(catalogs: Catalogs, lang: Lang) {
    let _guard = loading();
    kit::load(catalogs, lang);
    LOADED.store(true, Ordering::Release);
}

/// `kit::init`, noted as [`load`] is.
pub fn init(catalogs: Catalogs, over: Option<&str>) -> Lang {
    let _guard = loading();
    let lang = kit::init(catalogs, over);
    LOADED.store(true, Ordering::Release);
    lang
}

/// `kit::tr` (what `t!` calls), with the catalogs there.
pub fn tr(key: &str, args: &[(&str, Value)]) -> String {
    ensure_language();
    kit::tr(key, args)
}

/// The language in use.
pub fn lang() -> Lang {
    ensure_language();
    kit::lang()
}

/// Another language, at once.
pub fn set_lang(lang: Lang) {
    ensure_language();
    kit::set_lang(lang);
}

/// `AXROSS_LANG` names one of the four.
fn variable_decides() -> bool {
    std::env::var("AXROSS_LANG")
        .ok()
        .and_then(|v| Lang::from_tag(&v))
        .is_some()
}

/// What goes before the system's language: `--lang` of this run, then
/// `AXROSS_LANG` (`None`: the kit's detection reads it itself), then the
/// setting (`auto`: none).
fn over(setting: &str) -> Option<String> {
    let cli = COMMAND_LINE.load(Ordering::Relaxed);
    if let Some(l) = usize::from(cli).checked_sub(1) {
        return Some(Lang::ALL[l].code().to_owned());
    }
    (!variable_decides() && setting != "auto").then(|| setting.to_owned())
}

/// The language the user asked for: `--lang` first, then `AXROSS_LANG`,
/// then the setting, then the system's - and German where none of them
/// names one of the four. Loads the catalogs.
pub fn start_language(cli: Option<Lang>, setting: &str) -> Lang {
    let cli = cli.and_then(|c| Lang::ALL.iter().position(|l| *l == c));
    COMMAND_LINE.store(cli.map_or(0, |i| i as u8 + 1), Ordering::Relaxed);
    init(CATALOGS, over(setting).as_deref())
}

/// The catalogs loaded with `lang` chosen (a window made by a test or by a
/// program that chooses its language itself).
pub fn load_language(lang: Lang) {
    load(CATALOGS, lang);
}

/// A language chosen in the settings takes effect at once (every text is
/// looked up per frame) - unless `--lang` or `AXROSS_LANG` decide this run.
pub fn apply_language(setting: &str) {
    set_lang(kit::detect(over(setting).as_deref()).0);
}

/// What decides this run before the setting does: `--lang` or
/// `AXROSS_LANG` (None: the setting counts).
pub fn language_forced_by() -> Option<&'static str> {
    if COMMAND_LINE.load(Ordering::Relaxed) != 0 {
        Some("--lang")
    } else {
        variable_decides().then_some("AXROSS_LANG")
    }
}

/// The catalogs loaded with English chosen (tests assert the English
/// texts; the language is process-wide, so it is set once, never swapped).
pub fn english_for_tests() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| load_language(Lang::En));
}
