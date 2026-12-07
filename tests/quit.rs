//! Quit: the last entry of ⚙'s menu, and Ctrl+Q (⌘Q on macOS) on every
//! tab - the window closes as by its close button (on_exit puts back what
//! a display view took and keeps the state). While a download asked for in
//! the Updates window runs, the question comes first and nothing closes
//! until "Quit now". Q alone typed in a field is a letter, never a quit.

#[path = "support/player.rs"]
mod player;

use egui::{Key, Modifiers};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use player::*;

use axross_amp::app::App;

/// Whether the last frame asked the main window to close.
fn closed(h: &Harness<'static, App>) -> bool {
    h.output().viewport_output.values().any(|v| {
        v.commands
            .iter()
            .any(|c| matches!(c, egui::ViewportCommand::Close))
    })
}

/// Whether the main window was asked to close within `steps` frames.
fn closes_within(h: &mut Harness<'static, App>, steps: usize) -> bool {
    for _ in 0..steps {
        h.step();
        if closed(h) {
            return true;
        }
        std::thread::sleep(std::time::Duration::from_millis(15));
    }
    false
}

/// One event, one frame (the harness runs a frame per event queued and
/// keeps the last one's output only): whether that frame closed.
fn send(h: &mut Harness<'static, App>, event: egui::Event) -> bool {
    h.event(event);
    h.step();
    closed(h)
}

/// Ctrl+Q (⌘Q on macOS) as the desktop sends it: the key with its
/// modifiers; whether its frame closed.
fn ctrl_q(h: &mut Harness<'static, App>) -> bool {
    let key = |pressed| egui::Event::Key {
        key: Key::Q,
        physical_key: None,
        pressed,
        repeat: false,
        modifiers: Modifiers::COMMAND,
    };
    send(h, key(true)) | send(h, key(false)) | closes_within(h, 2)
}

/// A click on the middle of `rect`, a frame per event; whether one of
/// them (or the two after) closed.
fn click(h: &mut Harness<'static, App>, rect: egui::Rect) -> bool {
    let pos = rect.center();
    let button = |pressed| egui::Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    send(h, egui::Event::PointerMoved(pos))
        | send(h, button(true))
        | send(h, button(false))
        | closes_within(h, 2)
}

fn open_gear(h: &mut Harness<'static, App>) {
    h.get_by_label("⚙").click();
    settle(h, 3);
}

#[test]
fn quit_in_the_gears_menu_closes_the_window() {
    let dir = folder("quit-menu");
    let mut h = harness(&dir, Vec::new());
    settle(&mut h, 3);
    assert!(!closes_within(&mut h, 2), "closed by itself");
    open_gear(&mut h);
    // (its keys shown beside it)
    let quit = h.get_by_label_contains("Quit");
    let label = quit.accesskit_node().label().unwrap_or_default();
    assert!(
        label.contains("Ctrl+Q") || label.contains("⌘Q") || label.contains("Cmd+Q"),
        "Quit shows no keys: {label}"
    );
    let at = quit.rect();
    assert!(click(&mut h, at), "Quit closed nothing");
    assert!(!h.state().quit_asked());
}

#[test]
fn ctrl_q_closes_the_window_on_every_tab() {
    for tab in ["Player", "Mixer", "Bluetooth"] {
        let dir = folder(&format!("quit-keys-{tab}"));
        let mut h = harness(&dir, Vec::new());
        settle(&mut h, 3);
        h.get_by_label(tab).click();
        settle(&mut h, 3);
        assert!(!closes_within(&mut h, 2), "{tab}: closed by itself");
        assert!(ctrl_q(&mut h), "{tab}: Ctrl+Q closed nothing");
        assert!(!h.state().quit_asked());
    }
}

#[test]
fn q_typed_in_a_field_is_a_letter_and_ctrl_q_still_quits() {
    let dir = folder("quit-typing");
    let mut h = harness(&dir, Vec::new());
    settle(&mut h, 3);
    h.get_by_label("URL").click();
    settle(&mut h, 2);
    let edit = h.get_by_role_and_label(egui::accesskit::Role::TextInput, "Stream URL");
    edit.type_text("qq");
    assert!(
        !send(
            &mut h,
            egui::Event::Key {
                key: Key::Q,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::NONE,
            }
        ) && !closes_within(&mut h, 3),
        "Q typed in the URL field quit"
    );
    assert!(
        h.query_all_by_value("qq").next().is_some(),
        "the letters typed are not in the field"
    );
    // (no text field takes Ctrl+Q: it quits from there too, as in the
    // desktop's other programs)
    assert!(ctrl_q(&mut h), "Ctrl+Q in the URL field closed nothing");
}

#[test]
fn quitting_during_an_update_download_asks_first() {
    let dir = folder("quit-update");
    let mut h = harness(&dir, Vec::new());
    settle(&mut h, 3);
    h.state_mut().pretend_update_download();
    // Ctrl+Q: the question, nothing closed
    assert!(!ctrl_q(&mut h), "closed during the download");
    assert!(h.state().quit_asked(), "no question");
    assert!(h.query_by_label("An update is under way").is_some());
    // Keep waiting: the question gone, the window stays
    let at = h.get_by_label("Keep waiting").rect();
    assert!(!click(&mut h, at));
    assert!(!h.state().quit_asked());
    // ⚙ › Quit: asked again; Quit now closes
    open_gear(&mut h);
    let at = h.get_by_label_contains("Quit").rect();
    assert!(!click(&mut h, at), "Quit closed during the download");
    assert!(h.state().quit_asked());
    let at = h.get_by_label("Quit now").rect();
    assert!(click(&mut h, at), "Quit now closed nothing");
}
