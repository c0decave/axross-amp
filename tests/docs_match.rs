//! The documentation says what the code does (review 10 found six places
//! where it did not): checked where it can be.

use std::path::Path;
use std::process::Command;

const ROOT: &str = env!("CARGO_MANIFEST_DIR");

fn read(file: &str) -> String {
    std::fs::read_to_string(Path::new(ROOT).join(file)).unwrap()
}

/// The words as written, line breaks and quotes set aside.
fn flat(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// `--help` and the keys page give macOS's log path, and say a start still
/// going after two seconds exits 0 (not "exits 1" alone).
#[test]
fn the_background_start_is_described_as_it_is() {
    let help = Command::new(env!("CARGO_BIN_EXE_axross-amp"))
        .env("AXROSS_LANG", "en")
        .arg("--help")
        .output()
        .unwrap();
    let help = flat(&String::from_utf8_lossy(&help.stdout));
    let readme = flat(&read("docs/KEYS.md"));
    for (what, text) in [("--help", &help), ("KEYS", &readme)] {
        assert!(
            text.contains("~/Library/Caches/axross-amp/detached.log"),
            "{what}: no macOS log path"
        );
        assert!(
            text.contains("~/.cache/axross-amp/detached.log"),
            "{what}: no Linux log path"
        );
    }
    assert!(help.contains("(exit status 0)") && help.contains("(exit status 1)"));
    assert!(readme.contains("the exit status is 0"));
    // (the AppImage from a terminal goes to the background too)
    assert!(!readme.contains("or the AppImage it just runs"));
    assert!(readme.contains("the AppImage started from a terminal goes to the background"));
    // (the log path the code uses: on macOS dirs' cache dir, ~/Library/Caches)
    let path = axross_amp::detach::log_path();
    assert!(path.ends_with("axross-amp/detached.log"));
    #[cfg(target_os = "macos")]
    assert!(path.to_string_lossy().contains("Library/Caches"));
}

/// The scheme's reds are turned toward a warm grey as light as they are
/// (unred_level), not toward a warm white, as the docs said.
#[test]
fn the_reds_are_said_to_go_toward_a_warm_grey() {
    for file in ["CHANGELOG.md", "docs/FACES.md", "src/viz/mod.rs"] {
        let text = flat(&read(file));
        assert!(
            !text.contains("a custom one are taken toward a warm white")
                && !text.contains("a custom one: each is taken toward a warm white")
                && !text.contains("a custom one: every colour taken toward a warm white"),
            "{file} says the scheme's reds go toward a warm white"
        );
        assert!(text.contains("warm grey"), "{file} does not say warm grey");
    }
}

/// No page says Glass and Soft are Modern's arrangement any more (they
/// have their own), and the designs page describes theirs.
#[test]
fn glass_and_soft_are_described_as_their_own() {
    for file in ["CHANGELOG.md", "docs/LIMITATIONS.md", "docs/DESIGNS.md"] {
        let text = flat(&read(file));
        assert!(
            !text.contains("Glass, Soft and Zen share the Modern design's arrangement")
                && !text.contains("The designs Glass, Soft and Zen share"),
            "{file} says Glass and Soft are Modern's arrangement"
        );
    }
    let designs = flat(&read("docs/DESIGNS.md"));
    assert!(designs.contains("in two columns") && designs.contains("a large play key"));
}

/// The photosensitivity page agrees with itself: four readings, one count
/// of the cases at six, and the 100 ms reading's results.
#[test]
fn the_photosensitivity_page_agrees_with_itself() {
    let text = flat(&read("docs/FLASH_SAFETY.md"));
    assert!(text.contains("Four readings; all are enforced."));
    assert!(!text.contains("Three readings; all are enforced."));
    assert!(!text.contains("all three count at most six"));
    assert!(!text.contains("Twelve cases sit at six"));
    assert!(text.contains("14 cases at the limit") && text.contains("14 cases sit at six"));
    assert!(text.contains("By a 100 ms reading of motion."));
}

/// The README opens with the screenshots, then the ten punchlines under
/// "Why axross-amp", then the quickstart; the photosensitivity warning after
/// it (2026-12-10: the user's shape for every README - screenshots, a
/// ten-point pitch, a quickstart, short safety notes).
#[test]
fn the_readme_opens_with_screenshots_then_punchlines_then_quickstart() {
    let text = read("README.md");
    let at = |what: &str| {
        text.find(what)
            .unwrap_or_else(|| panic!("no {what:?} in the README"))
    };
    let screenshots = at("![The window](docs/window.png)");
    let gallery = at("docs/designs.png");
    let why = at("## Why axross-amp");
    let punchlines = at("- **Plays almost anything**");
    let quickstart = at("## Quickstart");
    let warning = at("**Photosensitivity warning.**");
    assert!(screenshots < gallery, "the gallery before the hero");
    assert!(gallery < why, "the pitch before the screenshots");
    assert!(
        why < punchlines && punchlines < quickstart,
        "the punchlines out of place"
    );
    assert!(quickstart < warning, "the warning before the quickstart");
    // (macOS 15 no longer opens an app it has not checked by right-click →
    // Open: System Settings → Privacy & Security → Open Anyway)
    for doc in ["README.md", "docs/README-extended.md", "docs/INSTALL.md"] {
        let text = read(doc);
        assert!(
            !text.contains("right-click → Open"),
            "{doc}: right-click → Open"
        );
        assert!(text.contains("Open Anyway"), "{doc}: no Open Anyway");
    }
    // (ten punchlines, one line each)
    let count = text[why..quickstart]
        .lines()
        .filter(|l| l.starts_with("- **"))
        .count();
    assert_eq!(count, 10);
    // (short: the details are in the extended README)
    assert!(
        text.lines().count() <= 90,
        "the README is longer than 90 lines"
    );
}

/// `--help` names --version and the keys F11, Esc and Ctrl+F (review 11).
#[test]
fn the_help_names_every_option_and_key() {
    let help = Command::new(env!("CARGO_BIN_EXE_axross-amp"))
        .env("AXROSS_LANG", "en")
        .arg("--help")
        .output()
        .unwrap();
    let help = flat(&String::from_utf8_lossy(&help.stdout));
    for what in [
        "--version",
        "--foreground",
        "--new-instance",
        "F11",
        "Esc",
        "Ctrl+F",
    ] {
        assert!(help.contains(what), "--help does not name {what}");
    }
}

/// The player's own update (0.15.0) is in the README, the extended README
/// and the CHANGELOG, by the menu's words.
#[test]
fn the_update_is_described() {
    let readme = flat(&read("README.md"));
    assert!(readme.contains("Options › Check for updates…"));
    assert!(readme.contains("(docs/README-extended.md#updates)"));
    let extended = read("docs/README-extended.md");
    assert!(extended.contains("\n## Updates\n"));
    assert!(flat(&extended).contains("*Options › Check for updates…*"));
    let changelog = read("CHANGELOG.md");
    let notes = changelog
        .split("\n## 0.15.0 ")
        .nth(1)
        .and_then(|rest| rest.split("\n## ").next())
        .expect("0.15.0 in the CHANGELOG");
    assert!(notes.contains("Updates from the GitHub releases"));
}
