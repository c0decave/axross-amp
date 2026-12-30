//! What the program says in another language is in that language as a whole:
//! no English words inside a translated sentence, and counts and sentences
//! that are right. One test: the language and the environment are the
//! process's.

use axross_amp::i18n::{Lang, tr};
use axross_amp::saver::{Job, Saver};
use axross_amp::t;
use std::time::Duration;

#[test]
fn sentences_are_whole_in_their_language() {
    // -- what cannot be saved (the folder is a file)
    axross_amp::load_language(Lang::De);
    let dir = std::env::temp_dir().join(format!("amp-translated-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let blocked = dir.join("blocked");
    std::fs::write(&blocked, b"a file").unwrap();
    let saver = Saver::start(blocked, Default::default());
    saver.save(Job::State(Default::default(), 0));
    saver.save(Job::Eq(Default::default()));
    saver.save(Job::Amp(Default::default()));
    saver.save(Job::Output("x".into()));
    saver.flush(Duration::from_secs(20));
    let said = saver.errors();
    for start in [
        "Der Zustand des Players kann nicht gespeichert werden: ",
        "Der Equalizer kann nicht gespeichert werden: ",
        "Die Ausgabe kann nicht gespeichert werden: ",
        "Die Einstellungen können nicht gespeichert werden: ",
    ] {
        assert!(said.iter().any(|s| s.starts_with(start)), "{start}{said:?}");
    }

    // -- what the updater refuses
    use axross_amp::update::{allowed_url, parse_release, parse_sums, verify_signature};
    for (got, words) in [
        (
            parse_release(b"nope").unwrap_err(),
            "GitHubs Antwort ist kein JSON",
        ),
        (
            parse_release(b"{}").unwrap_err(),
            "das Release hat keinen Tag",
        ),
        (allowed_url("http://x").unwrap_err(), "keine https-Adresse"),
        (
            verify_signature(b"", b"x", &[]).unwrap_err(),
            "keine Ed25519-Signatur",
        ),
        (parse_sums("x").unwrap_err(), "eine Zeile ohne Namen"),
    ] {
        assert!(got.contains(words), "{got}");
    }

    // -- what the mixer was doing when pactl failed
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let pactl = dir.join("pactl");
        std::fs::write(&pactl, "#!/bin/sh\necho broken >&2\nexit 1\n").unwrap();
        std::fs::set_permissions(&pactl, std::fs::Permissions::from_mode(0o700)).unwrap();
        // SAFETY: the only test of this binary; no thread reads the
        // environment meanwhile but the pactl started below.
        unsafe { std::env::set_var("AXROSS_AMP_PACTL", &pactl) };
        let got = axross_amp::mixer::refresh().unwrap_err();
        assert!(got.contains("die Ausgänge lesen"), "{got}");
        assert!(!got.contains("sinks"), "{got}");
        // (a sentence starts with a capital letter)
        assert!(got.starts_with("Nicht möglich: "), "{got}");
    }

    // -- the sound server is asked, it does not ask
    let got = t!("bluetooth.hold.no_server", why = "x");
    assert!(got.contains("kann nicht gefragt werden"), "{got}");

    // -- one and many
    axross_amp::load_language(Lang::Es);
    assert_eq!(t!("status.added", count = 1usize), "1 añadida");
    assert_eq!(t!("status.added", count = 2usize), "2 añadidas");
    assert_eq!(
        t!("status.skipped", count = 1usize),
        "1 omitida (no es audio)"
    );
    assert!(
        tr("status.already_in_playlist", &[("count", 1usize.into())]).starts_with("1 ya está ")
    );
    axross_amp::load_language(Lang::Pl);
    assert_eq!(t!("format.bit", bits = 16), "16 bit");
    let _ = std::fs::remove_dir_all(&dir);
}
