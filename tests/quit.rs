//! Quit: the last entry of ⚙'s menu, and Ctrl+Q (⌘Q on macOS) on every
//! tab - the window closes as by its close button (on_exit puts back what
//! a display view took and keeps the state). While a download asked for in
//! the Updates window runs, the question comes first and nothing closes
//! until "Quit now" - also for the window's close button, and while the
//! new version's start is watched after *Restart now*; an ask whose update
//! ends while it is open goes on to quit. Q alone typed in a field is a
//! letter, never a quit; Ctrl+Shift+Q and Ctrl+Alt+Q ("@" on a German
//! keyboard under Windows) are not Quit either. The Mixer and Bluetooth
//! tabs have Quit in the tab row.

#[path = "support/player.rs"]
mod player;

use egui::{Key, Modifiers};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use player::*;

use axross_amp::app::{App, Tab};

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
    q_with(h, Modifiers::COMMAND)
}

/// Q pressed and let go with `modifiers`; whether a frame closed.
fn q_with(h: &mut Harness<'static, App>, modifiers: Modifiers) -> bool {
    let key = |pressed| egui::Event::Key {
        key: Key::Q,
        physical_key: None,
        pressed,
        repeat: false,
        modifiers,
    };
    send(h, key(true)) | send(h, key(false)) | closes_within(h, 2)
}

/// Whether the last frame held the window's close (the question instead).
fn close_held(h: &Harness<'static, App>) -> bool {
    h.output().viewport_output.values().any(|v| {
        v.commands
            .iter()
            .any(|c| matches!(c, egui::ViewportCommand::CancelClose))
    })
}

/// The window's close button (or the desktop, or MPRIS) asks the window to
/// close: the frame that sees it.
fn close_button(h: &mut Harness<'static, App>) {
    h.input_mut()
        .viewports
        .entry(egui::ViewportId::ROOT)
        .or_default()
        .events
        .push(egui::ViewportEvent::Close);
    h.step();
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

#[test]
fn ctrl_shift_q_and_ctrl_alt_q_are_not_quit() {
    let dir = folder("quit-exact");
    let mut h = harness(&dir, Vec::new());
    settle(&mut h, 3);
    for (what, m) in [
        ("Ctrl+Shift+Q", Modifiers::COMMAND | Modifiers::SHIFT),
        ("Ctrl+Alt+Q", Modifiers::COMMAND | Modifiers::ALT),
    ] {
        assert!(!q_with(&mut h, m), "{what} closed the window");
        assert!(!h.state().quit_asked(), "{what} asked");
    }
    assert!(ctrl_q(&mut h), "Ctrl+Q itself closed nothing");
}

#[test]
fn the_close_button_is_held_while_an_update_is_written_or_its_start_watched() {
    for watched in [false, true] {
        let dir = folder(&format!("quit-close-{watched}"));
        let mut h = harness(&dir, Vec::new());
        settle(&mut h, 3);
        // (nothing under way: the close goes as it is)
        close_button(&mut h);
        assert!(!close_held(&h), "a close held with nothing under way");
        settle(&mut h, 2);
        if watched {
            h.state_mut().pretend_restart_watch();
        } else {
            h.state_mut().pretend_update_download();
        }
        close_button(&mut h);
        assert!(close_held(&h), "watched {watched}: the close was not held");
        assert!(h.state().quit_asked(), "watched {watched}: no question");
        // Quit now: the close goes, and is not held again
        settle(&mut h, 2);
        let at = h.get_by_label("Quit now").rect();
        assert!(
            click(&mut h, at),
            "watched {watched}: Quit now closed nothing"
        );
        close_button(&mut h);
        assert!(!close_held(&h), "watched {watched}: held after Quit now");
    }
}

#[test]
fn ctrl_q_while_the_new_version_s_start_is_watched_asks_first() {
    let dir = folder("quit-restart");
    let mut h = harness(&dir, Vec::new());
    settle(&mut h, 3);
    h.state_mut().pretend_restart_watch();
    assert!(!ctrl_q(&mut h), "closed while the start is watched");
    assert!(h.state().quit_asked());
    assert!(
        h.query_by_label_contains("The new version is starting")
            .is_some()
    );
}

#[test]
fn a_quit_asked_goes_on_when_the_update_ends_meanwhile() {
    let dir = folder("quit-goes-on");
    let mut h = harness(&dir, Vec::new());
    settle(&mut h, 3);
    h.state_mut().pretend_update_download();
    assert!(!ctrl_q(&mut h));
    assert!(h.state().quit_asked());
    // the download over (done or failed) with the question still open
    h.state_mut().pretend_update_over();
    assert!(closes_within(&mut h, 4), "the quit asked for was dropped");
    assert!(!h.state().quit_asked());
}

#[test]
fn the_mixer_and_bluetooth_tabs_have_quit_in_the_tab_row() {
    for tab in ["Mixer", "Bluetooth"] {
        let dir = folder(&format!("quit-tab-{tab}"));
        let mut h = harness(&dir, Vec::new());
        settle(&mut h, 3);
        let row = h.get_by_label("Player").rect();
        h.get_by_label(tab).click();
        settle(&mut h, 4);
        let quit = h
            .query_all_by_role(egui::accesskit::Role::Button)
            .find(|n| n.accesskit_node().label().unwrap_or_default() == "Quit")
            .unwrap_or_else(|| panic!("{tab}: no Quit"))
            .rect();
        // (in the tab row, no taller than the tabs: the bar's height the
        // same on every tab)
        assert!(
            quit.top() >= row.top() - 0.5 && quit.bottom() <= row.bottom() + 0.5,
            "{tab}: Quit {quit:?} beside the tabs {row:?}"
        );
        assert_eq!(
            h.get_by_label("Player").rect(),
            row,
            "{tab}: the tab row moved"
        );
        assert!(click(&mut h, quit), "{tab}: Quit closed nothing");
    }
}

/// The least window (420 x 420) in every design: the Mixer and Bluetooth
/// tabs' Quit lies within the window and over no tab - where the name,
/// the tabs and Quit do not fit, the name goes (review of quit-menu, N1).
#[test]
fn the_tab_row_s_quit_lies_within_the_least_window_in_every_design() {
    let size = egui::vec2(420.0, 420.0);
    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, size);
    let mut bad = Vec::new();
    for d in &axross_amp::design::DESIGNS {
        let dir = folder(&format!("quit-least-{}", d.key));
        let mut h = harness_sized(&dir, Vec::new(), size);
        h.state_mut().set_design(d.key);
        settle(&mut h, 3);
        for tab in ["Mixer", "Bluetooth"] {
            let what = format!("{} {tab}", d.key);
            h.query_all_by_label(tab)
                .min_by(|a, b| a.rect().top().total_cmp(&b.rect().top()))
                .unwrap()
                .click();
            // (the tab at its turn: the design just set took the last)
            let want = if tab == "Mixer" {
                Tab::Mixer
            } else {
                Tab::Bluetooth
            };
            assert!(until(&mut h, 3.0, |a| a.tab() == want), "{what}: not shown");
            settle(&mut h, 2);
            let tabs: Vec<egui::Rect> = ["Player", "Mixer", "Bluetooth"]
                .iter()
                .filter_map(|t| {
                    h.query_all_by_label(t)
                        .map(|n| n.rect())
                        .min_by(|a, b| a.top().total_cmp(&b.top()))
                })
                .collect();
            let quit = h
                .query_all_by_role(egui::accesskit::Role::Button)
                .find(|n| n.accesskit_node().label().unwrap_or_default() == "Quit")
                .map(|n| n.rect());
            match quit {
                None => bad.push(format!("{what}: no Quit")),
                Some(q) => {
                    if !screen.contains_rect(q.shrink(0.5)) {
                        bad.push(format!("{what}: Quit off the window at {q:?}"));
                    }
                    if tabs.iter().any(|t| t.shrink(1.0).intersects(q.shrink(1.0))) {
                        bad.push(format!("{what}: Quit {q:?} over a tab"));
                    }
                }
            }
            for t in &tabs {
                if !screen.contains_rect(t.shrink(0.5)) {
                    bad.push(format!("{what}: a tab off the window at {t:?}"));
                }
            }
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}
