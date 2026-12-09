//! Ctrl+Q (⌘Q) in the picture's own windows - the detached picture and the
//! display view: each a viewport with its own keyboard, which the main
//! window's logic never sees. The test gives those windows their own input
//! as eframe does (egui's immediate-viewport renderer, the viewports not
//! embedded), so the keys reach the windows' own code: the player quits -
//! asked first while an update is written (review of quit-menu, N3).

#[path = "support/player.rs"]
mod player;

use axross_amp::app::App;
use axross_amp::display::Monitor;
use egui::{Key, Modifiers};
use egui_kittest::Harness;
use player::*;
use std::cell::{Cell, RefCell};

thread_local! {
    /// Ctrl+Q for the next frame of a window of the picture's own.
    static CTRL_Q: Cell<bool> = const { Cell::new(false) };
    /// The viewports the renderer drew (the windows were there).
    static DRAWN: RefCell<Vec<egui::ViewportId>> = const { RefCell::new(Vec::new()) };
    /// A Close of the main window asked from one of them.
    static CLOSED: Cell<bool> = const { Cell::new(false) };
}

/// Each immediate viewport (the picture's windows) run as eframe runs it:
/// a pass of its own with its own input.
fn render_own_windows() {
    egui::Context::set_immediate_viewport_renderer(|ctx, mut viewport| {
        let id = viewport.ids.this;
        DRAWN.with(|d| d.borrow_mut().push(id));
        let mut input = egui::RawInput {
            viewport_id: id,
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(640.0, 360.0),
            )),
            ..Default::default()
        };
        input.viewports.insert(id, egui::ViewportInfo::default());
        if CTRL_Q.take() {
            input.events.push(egui::Event::Key {
                key: Key::Q,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::COMMAND,
            });
        }
        let mut out = ctx.run_ui(input, |ui| (viewport.viewport_ui_cb)(ui));
        out.textures_delta.clear();
        if out.viewport_output.values().any(|v| {
            v.commands
                .iter()
                .any(|c| matches!(c, egui::ViewportCommand::Close))
        }) {
            CLOSED.set(true);
        }
    });
}

/// Whether the main window's own frame asked it to close.
fn root_closed(h: &Harness<'static, App>) -> bool {
    h.output()
        .viewport_output
        .get(&egui::ViewportId::ROOT)
        .is_some_and(|v| {
            v.commands
                .iter()
                .any(|c| matches!(c, egui::ViewportCommand::Close))
        })
}

/// Ctrl+Q given to the picture's own window (`id`) in the next frame;
/// whether the main window was asked to close.
fn ctrl_q_there(h: &mut Harness<'static, App>, id: egui::ViewportId) -> bool {
    DRAWN.with(|d| d.borrow_mut().clear());
    CLOSED.set(false);
    CTRL_Q.set(true);
    let mut closed = false;
    for _ in 0..3 {
        h.step();
        closed |= root_closed(h) || CLOSED.get();
    }
    assert!(
        DRAWN.with(|d| d.borrow().contains(&id)),
        "the window {id:?} was not drawn"
    );
    assert!(!CTRL_Q.get(), "the window took no input");
    closed
}

fn monitors() -> Vec<Monitor> {
    vec![
        Monitor {
            connector: "eDP-1".into(),
            width: 1920,
            height: 1080,
            at: Some((0, 0)),
            primary: true,
            ..Default::default()
        },
        Monitor {
            connector: "HDMI-1".into(),
            name: "LG TV".into(),
            width: 1920,
            height: 1080,
            at: Some((1920, 0)),
            ..Default::default()
        },
    ]
}

/// The player with its picture in a window of its own (`display`: on the
/// display view, else the detached picture), its windows not embedded.
fn opened(name: &str, display: bool) -> (Scratch, Harness<'static, App>, egui::ViewportId) {
    render_own_windows();
    let dir = folder(name);
    let files = tracks(&dir, &["a.wav"], 3.0);
    let mut h = harness(&dir, files);
    h.ctx.set_embed_viewports(false);
    assert!(until(&mut h, 5.0, |a| a.is_loaded()));
    let id = if display {
        h.state_mut().set_monitors(monitors());
        settle(&mut h, 2);
        h.key_press(Key::D);
        assert!(
            until(&mut h, 3.0, |a| a.display_shown() == Some("HDMI-1")),
            "the display view did not open"
        );
        egui::ViewportId::from_hash_of("amp-display")
    } else {
        h.state_mut().set_detached(true);
        assert!(until(&mut h, 3.0, |a| a.detached()), "not detached");
        egui::ViewportId::from_hash_of("amp-detached")
    };
    settle(&mut h, 2);
    (dir, h, id)
}

#[test]
fn ctrl_q_in_the_detached_picture_quits_the_player() {
    let (_dir, mut h, id) = opened("quit-side-detached", false);
    assert!(
        ctrl_q_there(&mut h, id),
        "Ctrl+Q in the detached picture closed nothing"
    );
}

#[test]
fn ctrl_q_in_the_display_view_quits_the_player() {
    let (_dir, mut h, id) = opened("quit-side-display", true);
    assert!(
        ctrl_q_there(&mut h, id),
        "Ctrl+Q in the display view closed nothing"
    );
}

#[test]
fn ctrl_q_in_the_picture_s_window_asks_first_while_an_update_is_written() {
    for display in [false, true] {
        let (_dir, mut h, id) = opened(&format!("quit-side-ask-{display}"), display);
        h.state_mut().pretend_update_download();
        assert!(
            !ctrl_q_there(&mut h, id),
            "display {display}: closed during the download"
        );
        assert!(h.state().quit_asked(), "display {display}: no question");
    }
}
