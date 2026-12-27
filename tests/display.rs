//! "Show on display": the pictures on a monitor of their own - chosen from
//! the menu or with D, the flash guard sized for that screen, the sound
//! moved to its HDMI output and back (against axross's fake pactl, with an
//! HDMI sink added to its state), the view closed and said when its
//! display is unplugged, and opened there again on the next start.
//!
//! The second window itself cannot be shown headless: egui_kittest runs
//! the display view's viewport embedded in the main one; what is checked
//! is everything around it (see the README).

#[path = "support/player.rs"]
mod player;

#[path = "support/fakes.rs"]
mod fakes;

use axross_amp::app::{App, Setup};
use axross_amp::display::Monitor;
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use player::{Scratch, settle, until, write_chord};
use std::path::Path;
#[cfg(unix)]
use std::path::PathBuf;

fn window(dir: &Path, args: Vec<String>) -> Harness<'static, App> {
    let setup = Setup {
        config_dir: dir.join("config"),
        desktop: false,
        desktop_bus: None,
        headless_audio: true,
        stand_in_covers: false,
        language: Some(axross_amp::i18n::Lang::En),
    };
    Harness::builder()
        .with_size(egui::vec2(620.0, 860.0))
        .with_step_dt(0.05)
        .wgpu()
        .build_eframe(move |cc| App::with_setup(cc, args.clone(), setup.clone()))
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
            width: 3840,
            height: 2160,
            at: Some((1920, 0)),
            ..Default::default()
        },
        Monitor {
            connector: "VGA-1".into(),
            width: 1024,
            height: 768,
            at: Some((5760, 0)),
            ..Default::default()
        },
    ]
}

fn track(home: &Path) -> Vec<String> {
    let a = home.join("Chord.wav");
    write_chord(&a, 20);
    vec![a.to_string_lossy().into_owned()]
}

#[test]
fn the_pictures_go_to_a_display_and_come_back() {
    let home = Scratch::new("display-menu");
    let mut h = window(&home, track(&home));
    h.state_mut().set_monitors(monitors());
    assert!(until(&mut h, 5.0, |a| a.is_loaded()));
    settle(&mut h, 2);
    // the menu lists them
    h.get_by_label("⚙").click();
    settle(&mut h, 2);
    let item = h
        .get_by_role_and_label(egui::accesskit::Role::Button, "Show on display")
        .rect();
    h.hover_at(item.center());
    settle(&mut h, 4);
    for name in ["HDMI-1 (LG TV) 3840 x 2160", "VGA-1 1024 x 768"] {
        assert!(h.query_by_label(name).is_some(), "{name} not offered");
    }
    h.get_by_label("HDMI-1 (LG TV) 3840 x 2160").click();
    settle(&mut h, 3);
    assert_eq!(h.state().display_shown(), Some("HDMI-1"));
    // its flash guard is sized for that screen
    assert_eq!(h.state().guard_screen(), Some(egui::vec2(3840.0, 2160.0)));
    // here: where they are, not the face drawn twice
    assert!(
        h.query_by_label_contains("Showing on HDMI-1").is_some(),
        "no word of where the pictures are"
    );
    // Escape (in the view: headless, egui runs it inside the main
    // window, and the menu's Escape reaches it too) brings them back
    h.key_press(egui::Key::Escape);
    settle(&mut h, 2);
    assert_eq!(h.state().display_shown(), None);
    assert_eq!(h.state().guard_screen(), None);
    // D shows them there again (the display remembered), D back - each
    // pressed at once after the change before: taken at its turn (the
    // layout changes at most twice a second; review 15: a key pressed
    // within the half second was dropped)
    h.key_press(egui::Key::D);
    assert!(
        in_turn(&mut h, |a| a.display_shown() == Some("HDMI-1")),
        "D: not shown"
    );
    h.key_press(egui::Key::D);
    assert!(
        in_turn(&mut h, |a| a.display_shown().is_none()),
        "D: not back"
    );
}

#[test]
fn an_unplugged_display_closes_its_view_and_says_so() {
    let home = Scratch::new("display-unplug");
    let mut h = window(&home, track(&home));
    h.state_mut().set_monitors(monitors());
    assert!(until(&mut h, 5.0, |a| a.is_loaded()));
    h.state_mut().show_on("HDMI-1", false).unwrap();
    settle(&mut h, 2);
    assert_eq!(h.state().display_shown(), Some("HDMI-1"));
    // unplugged
    let mut left = monitors();
    left.retain(|m| m.connector != "HDMI-1");
    h.state_mut().set_monitors(left);
    settle(&mut h, 2);
    assert_eq!(h.state().display_shown(), None);
    assert!(
        h.state().notice().contains("HDMI-1 was disconnected"),
        "{}",
        h.state().notice()
    );
    // plugged in again: offered again
    h.state_mut().set_monitors(monitors());
    settle(&mut h, 1);
    assert!(h.state().monitors().iter().any(|m| m.connector == "HDMI-1"));
}

#[test]
fn the_display_view_opens_again_where_it_was() {
    let home = Scratch::new("display-again");
    {
        let mut h = window(&home, vec![]);
        h.state_mut().set_monitors(monitors());
        settle(&mut h, 2);
        h.state_mut().show_on("HDMI-1", false).unwrap();
        // (written to its own file a little later)
        for _ in 0..200 {
            settle(&mut h, 1);
            let own =
                std::fs::read_to_string(home.join("config/axross-amp.json")).unwrap_or_default();
            if own.contains("\"display_open\": true") {
                break;
            }
        }
    }
    let own = std::fs::read_to_string(home.join("config/axross-amp.json")).unwrap();
    assert!(own.contains("\"display_connector\": \"HDMI-1\""), "{own}");
    let mut h = window(&home, vec![]);
    h.state_mut().set_monitors(monitors());
    settle(&mut h, 3);
    assert_eq!(h.state().display_shown(), Some("HDMI-1"));
    // a VGA display: the pictures, never the sound
    h.state_mut().show_on("VGA-1", true).unwrap();
    settle(&mut h, 1);
    assert!(
        h.state().notice().contains("the sound stays here"),
        "{}",
        h.state().notice()
    );
}

/// The sound to the display's HDMI output and back, against axross's fake
/// pactl with an HDMI sink added (without the fake: skipped).
#[test]
fn the_sound_goes_to_the_display_and_comes_back() {
    let _one = PACTL.lock().unwrap_or_else(|e| e.into_inner());
    let Some(script) = fakes::pactl() else {
        eprintln!("AMP_FAKE_PACTL not set: skipped");
        return;
    };
    let dir = Scratch::new("display-sound");
    let python = std::env::var("AMP_PYTHON").unwrap_or_else(|_| "python3".into());
    let code = format!(
        "import sys, json; sys.path.insert(0, {:?}); import fake_pactl; from pathlib import Path\n\
         p = fake_pactl.install(Path({:?}))\n\
         def add(s):\n\
         \x20   hdmi = dict(s['sinks'][0]); hdmi['index'] = 70\n\
         \x20   hdmi['name'] = 'alsa_output.pci-0000_00_1f.3.hdmi-stereo'\n\
         \x20   hdmi['description'] = 'Built-in Audio Digital Stereo (HDMI)'\n\
         \x20   s['sinks'].append(hdmi)\n\
         fake_pactl.update_state(p['state'], add)",
        script.parent().unwrap(),
        &*dir
    );
    assert!(
        std::process::Command::new(&python)
            .args(["-c", &code])
            .status()
            .unwrap()
            .success()
    );
    // SAFETY: the only test of this file that sets them; set before the window
    unsafe {
        std::env::set_var("AXROSS_AMP_PACTL", dir.join("bin/pactl"));
        std::env::set_var("FAKE_PACTL_STATE", dir.join("pactl-state.json"));
        std::env::set_var("FAKE_PACTL_LOG", dir.join("pactl-calls.jsonl"));
    }
    let mut h = window(&dir, vec![]);
    h.state_mut().set_monitors(monitors());
    settle(&mut h, 2);
    let before = h.state().output_choice().to_owned();
    h.state_mut().show_on("HDMI-1", true).unwrap();
    wait_for(&mut h, |a| a.output_choice().ends_with("hdmi-stereo"));
    assert_eq!(
        h.state().output_choice(),
        "alsa_output.pci-0000_00_1f.3.hdmi-stereo",
        "{}",
        h.state().notice()
    );
    h.state_mut().close_display(None);
    wait_for(&mut h, |a| a.output_choice() == before);
    assert_eq!(
        h.state().output_choice(),
        before,
        "the sound did not come back"
    );
}

/// The window was not held for pactl: back within 100 ms, or - on a busy
/// machine, where any call takes longer - within half of what a Python
/// takes to start now (the fake pactl is one: a call waited for takes at
/// least that).
#[cfg(unix)]
fn not_held(held: std::time::Duration) -> bool {
    if held.as_millis() < 100 {
        return true;
    }
    let python = std::env::var("AMP_PYTHON").unwrap_or_else(|_| "python3".into());
    let started = std::time::Instant::now();
    let _ = std::process::Command::new(&python)
        .args(["-c", "pass"])
        .output();
    held < started.elapsed() / 2
}

#[cfg(unix)]
/// axross's fake pactl in `dir`, as Intel HDA has it: one card, analog OR
/// HDMI - its HDMI profile available, no HDMI sink until the card is
/// switched to it (`swaps`: the switch makes the HDMI sink, as on a real
/// card; else no sink ever comes). The environment set for it.
fn hda_card(dir: &Path, swaps: bool) -> Option<PathBuf> {
    let script = fakes::pactl()?;
    let python = std::env::var("AMP_PYTHON").unwrap_or_else(|_| "python3".into());
    let fake_dir = script.parent().unwrap().to_owned();
    let code = format!(
        "import sys, json; sys.path.insert(0, {fake_dir:?}); import fake_pactl; from pathlib import Path\n\
         p = fake_pactl.install(Path({dir:?}))\n\
         def ch(s):\n\
         \x20   s['cards'][0]['profiles']['output:hdmi-stereo']['available'] = True\n\
         fake_pactl.update_state(p['state'], ch)\n\
         print(p['state'])",
        dir = dir
    );
    let out = std::process::Command::new(&python)
        .args(["-c", &code])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let state = String::from_utf8_lossy(&out.stdout).trim().to_owned();
    let swap = dir.join("swap.py");
    std::fs::write(
        &swap,
        format!(
            "import sys\nsys.path.insert(0, {fake_dir:?}); import fake_pactl\nfrom pathlib import Path\n\
             def ch(s):\n\
             \x20   a = [x for x in s['sinks'] if 'analog' in x['name'] or 'hdmi' in x['name']]\n\
             \x20   if not a: return\n\
             \x20   x = dict(a[0])\n\
             \x20   s['sinks'] = [y for y in s['sinks'] if y not in a]\n\
             \x20   if sys.argv[1] == 'output:hdmi-stereo':\n\
             \x20       x['name'] = 'alsa_output.pci-0000_00_1f.3.hdmi-stereo'; x['description'] = 'Built-in Audio Digital Stereo (HDMI)'; x['index'] = 70\n\
             \x20   else:\n\
             \x20       x['name'] = 'alsa_output.pci-0000_00_1f.3.analog-stereo'; x['description'] = 'Built-in Audio Analog Stereo'; x['index'] = 56\n\
             \x20   s['sinks'].append(x)\n\
             fake_pactl.update_state(Path({state:?}), ch)\n"
        ),
    )
    .unwrap();
    let pactl = dir.join("pactl-hda");
    let swap_line = if swaps {
        format!(
            "case \"$*\" in *set-card-profile*) for a in \"$@\"; do last=\"$a\"; done; \"{python}\" \"{}\" \"$last\";; esac\n",
            swap.display()
        )
    } else {
        String::new()
    };
    std::fs::write(
        &pactl,
        format!(
            "#!/bin/sh\n\"{}\" \"$@\"; rc=$?\n{swap_line}exit $rc\n",
            dir.join("bin/pactl").display()
        ),
    )
    .unwrap();
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(&pactl, std::fs::Permissions::from_mode(0o755)).unwrap();
    // SAFETY: set before the window, read by the pactl it runs
    unsafe {
        std::env::set_var("AXROSS_AMP_PACTL", &pactl);
        std::env::set_var("FAKE_PACTL_STATE", &state);
        std::env::set_var("FAKE_PACTL_LOG", dir.join("pactl-calls.jsonl"));
    }
    Some(PathBuf::from(state))
}

/// The card's profile now, as the fake has it.
#[cfg(unix)]
fn card_profile(state: &Path) -> String {
    let text = std::fs::read_to_string(state).unwrap();
    let v: serde_json::Value = serde_json::from_str(&text).unwrap();
    v["cards"][0]["active_profile"].as_str().unwrap().to_owned()
}

#[cfg(unix)]
fn hdmi_only() -> Vec<Monitor> {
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
            width: 1920,
            height: 1080,
            at: Some((1920, 0)),
            ..Default::default()
        },
    ]
}

/// Waits (the sound is moved on a thread of its own) until `done`.
#[allow(dead_code)]
fn wait_for(h: &mut Harness<'static, App>, done: impl Fn(&App) -> bool) -> bool {
    // (a card switched and its output waited for: 3 s and the fake
    // pactl's own time, longer on a busy machine)
    for _ in 0..800 {
        settle(h, 1);
        if done(h.state()) {
            return true;
        }
        std::thread::sleep(std::time::Duration::from_millis(25));
    }
    false
}

// (the tests that set AXROSS_AMP_PACTL run one at a time: the variable is
// the process's)
static PACTL: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// One card, analog or HDMI: the sound to the display switches the card
/// to its HDMI profile; closing the view puts the profile back as well as
/// the output - else the analog output is gone for every program. And the
/// window is never held while pactl works.
#[test]
#[cfg(unix)]
fn the_cards_profile_comes_back_with_the_sound() {
    let _one = PACTL.lock().unwrap_or_else(|e| e.into_inner());
    let dir = Scratch::new("display-profile");
    let Some(state) = hda_card(&dir, true) else {
        eprintln!("AMP_FAKE_PACTL not set: skipped");
        return;
    };
    let mut h = window(&dir, vec![]);
    h.state_mut().set_monitors(hdmi_only());
    settle(&mut h, 2);
    let before = h.state().output_choice().to_owned();
    let started = std::time::Instant::now();
    h.state_mut().show_on("HDMI-1", true).unwrap();
    let held = started.elapsed();
    assert!(not_held(held), "the window was held {held:?}");
    assert!(
        wait_for(&mut h, |a| a.output_choice().ends_with("hdmi-stereo")),
        "{}",
        h.state().notice()
    );
    assert_eq!(card_profile(&state), "output:hdmi-stereo");
    h.state_mut().close_display(None);
    assert!(wait_for(&mut h, |a| a.output_choice() == before));
    assert!(
        wait_for(&mut h, |_| card_profile(&state)
            == "output:analog-stereo+input:analog-stereo"),
        "the card stayed on {}",
        card_profile(&state)
    );
}

/// The card switched, but no HDMI output came: the profile is put back at
/// once (not left on HDMI with no sound anywhere), and it is said.
#[test]
#[cfg(unix)]
fn a_failed_switch_puts_the_profile_back() {
    let _one = PACTL.lock().unwrap_or_else(|e| e.into_inner());
    let dir = Scratch::new("display-profile-fail");
    let Some(state) = hda_card(&dir, false) else {
        eprintln!("AMP_FAKE_PACTL not set: skipped");
        return;
    };
    let mut h = window(&dir, vec![]);
    h.state_mut().set_monitors(hdmi_only());
    settle(&mut h, 2);
    let started = std::time::Instant::now();
    h.state_mut().show_on("HDMI-1", true).unwrap();
    let held = started.elapsed();
    assert!(not_held(held), "the window was held {held:?}");
    assert!(wait_for(&mut h, |a| a
        .notice()
        .contains("the sound stays here")));
    assert!(
        wait_for(&mut h, |_| card_profile(&state)
            == "output:analog-stereo+input:analog-stereo"),
        "the card stayed on {}",
        card_profile(&state)
    );
}

/// The view open with the sound when the program ends; opened again on the
/// next start - and closed, the sound and the card are back where they were
/// before the view, not on HDMI for good.
#[test]
#[cfg(unix)]
fn the_sound_comes_back_after_a_restart() {
    let _one = PACTL.lock().unwrap_or_else(|e| e.into_inner());
    let dir = Scratch::new("display-restart");
    let Some(state) = hda_card(&dir, true) else {
        eprintln!("AMP_FAKE_PACTL not set: skipped");
        return;
    };
    let before;
    {
        let mut h = window(&dir, vec![]);
        h.state_mut().set_monitors(hdmi_only());
        settle(&mut h, 2);
        before = h.state().output_choice().to_owned();
        h.state_mut().show_on("HDMI-1", true).unwrap();
        assert!(wait_for(&mut h, |a| a
            .output_choice()
            .ends_with("hdmi-stereo")));
        for _ in 0..200 {
            settle(&mut h, 1);
            let own =
                std::fs::read_to_string(dir.join("config/axross-amp.json")).unwrap_or_default();
            if own.contains("\"display_open\": true") && own.contains("display_restore") {
                break;
            }
        }
    }
    let mut h = window(&dir, vec![]);
    h.state_mut().set_monitors(hdmi_only());
    assert!(wait_for(&mut h, |a| a.display_shown() == Some("HDMI-1")));
    assert!(wait_for(&mut h, |a| a
        .output_choice()
        .ends_with("hdmi-stereo")));
    h.state_mut().close_display(None);
    assert!(
        wait_for(&mut h, |a| a.output_choice() == before),
        "the sound stayed on {:?}",
        h.state().output_choice()
    );
    assert!(
        wait_for(&mut h, |_| card_profile(&state)
            == "output:analog-stereo+input:analog-stereo"),
        "the card stayed on {}",
        card_profile(&state)
    );
}

/// Quit with the view open and the sound on the display: the card's
/// profile and the output are put back as the program ends (not left on
/// HDMI - the analog output gone for every program - until the next
/// start); the next start opens the view again and switches once more.
#[test]
#[cfg(unix)]
fn quitting_with_the_view_open_puts_the_card_back() {
    let _one = PACTL.lock().unwrap_or_else(|e| e.into_inner());
    let dir = Scratch::new("display-quit");
    let Some(state) = hda_card(&dir, true) else {
        eprintln!("AMP_FAKE_PACTL not set: skipped");
        return;
    };
    let analog = "output:analog-stereo+input:analog-stereo";
    let before;
    {
        let mut h = window(&dir, vec![]);
        h.state_mut().set_monitors(hdmi_only());
        settle(&mut h, 2);
        before = h.state().output_choice().to_owned();
        h.state_mut().show_on("HDMI-1", true).unwrap();
        assert!(wait_for(&mut h, |a| a
            .output_choice()
            .ends_with("hdmi-stereo")));
        assert_eq!(card_profile(&state), "output:hdmi-stereo");
        // quit: eframe calls on_exit, then drops the app
        eframe::App::on_exit(h.state_mut());
        // (at once: nothing of the program is left to do it later)
        assert_eq!(card_profile(&state), analog, "the card was left on HDMI");
        assert_eq!(h.state().output_choice(), before);
    }
    let mut h = window(&dir, vec![]);
    h.state_mut().set_monitors(hdmi_only());
    assert!(wait_for(&mut h, |a| a.display_shown() == Some("HDMI-1")));
    assert!(
        wait_for(&mut h, |a| a.output_choice().ends_with("hdmi-stereo")),
        "the view opened again without its sound: {}",
        h.state().notice()
    );
    assert_eq!(card_profile(&state), "output:hdmi-stereo");
    h.state_mut().close_display(None);
    assert!(wait_for(&mut h, |a| a.output_choice() == before));
    assert!(wait_for(&mut h, |_| card_profile(&state) == analog));
}

/// On a desktop scaled 2 x, the display's flash guard is given that screen
/// in points - as the faces are drawn - not in pixels (four times too
/// large a screen: a field four times too large, the guard four times too
/// lenient).
#[test]
fn the_guard_is_given_the_display_in_points() {
    let home = Scratch::new("display-scale");
    let setup = Setup {
        config_dir: home.join("config"),
        desktop: false,
        desktop_bus: None,
        headless_audio: true,
        stand_in_covers: false,
        language: Some(axross_amp::i18n::Lang::En),
    };
    let mut h = Harness::builder()
        .with_size(egui::vec2(620.0, 860.0))
        .with_pixels_per_point(2.0)
        .with_step_dt(0.05)
        .wgpu()
        .build_eframe(move |cc| App::with_setup(cc, vec![], setup.clone()));
    h.state_mut().set_monitors(monitors());
    settle(&mut h, 2);
    h.state_mut().show_on("HDMI-1", false).unwrap();
    settle(&mut h, 2);
    assert_eq!(h.state().guard_screen(), Some(egui::vec2(1920.0, 1080.0)));
}

/// Closed at once, while the sound is still being moved (the card's switch
/// under way on its thread): the switch, when it comes, is undone - the card
/// back on its profile, the sound where it was.
#[test]
#[cfg(unix)]
fn closed_while_the_sound_moves_the_switch_is_undone() {
    let _one = PACTL.lock().unwrap_or_else(|e| e.into_inner());
    let dir = Scratch::new("display-early-close");
    let Some(state) = hda_card(&dir, true) else {
        eprintln!("AMP_FAKE_PACTL not set: skipped");
        return;
    };
    let mut h = window(&dir, vec![]);
    h.state_mut().set_monitors(hdmi_only());
    settle(&mut h, 2);
    let before = h.state().output_choice().to_owned();
    h.state_mut().show_on("HDMI-1", true).unwrap();
    h.state_mut().close_display(None);
    // (long enough for the switch and its undoing)
    for _ in 0..60 {
        settle(&mut h, 1);
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    assert!(
        wait_for(&mut h, |_| card_profile(&state)
            == "output:analog-stereo+input:analog-stereo"),
        "the card stayed on {}",
        card_profile(&state)
    );
    assert_eq!(h.state().output_choice(), before);
}

/// The program gone while the sound was being moved (a crash, a quit):
/// what the card was on is kept before it is switched, and the next start
/// puts it back.
#[test]
#[cfg(unix)]
fn gone_while_the_sound_moves_the_next_start_puts_it_back() {
    let _one = PACTL.lock().unwrap_or_else(|e| e.into_inner());
    let dir = Scratch::new("display-gone");
    let Some(state) = hda_card(&dir, true) else {
        eprintln!("AMP_FAKE_PACTL not set: skipped");
        return;
    };
    {
        let mut h = window(&dir, vec![]);
        h.state_mut().set_monitors(hdmi_only());
        settle(&mut h, 2);
        h.state_mut().show_on("HDMI-1", true).unwrap();
        // (gone before the switch's result is taken in, before its settings
        // are written: as a crash)
        h.state_mut().forget_on_drop();
    }
    // the switch finishes on its own thread meanwhile
    for _ in 0..40 {
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    let mut h = window(&dir, vec![]);
    // (no displays this time: the view does not open again)
    assert!(
        wait_for(&mut h, |_| card_profile(&state)
            == "output:analog-stereo+input:analog-stereo"),
        "the card stayed on {}",
        card_profile(&state)
    );
}

/// The picture in a window of its own (as the Python player's Detach): from
/// ⚙, a window of the face alone; in the main window, a word of where it
/// is, a click on which brings it back; closed (Escape there), it is back.
#[test]
fn the_picture_goes_to_a_window_of_its_own_and_comes_back() {
    let home = Scratch::new("detached");
    let mut h = window(&home, track(&home));
    assert!(until(&mut h, 5.0, |a| a.is_loaded()));
    settle(&mut h, 2);
    h.get_by_label("⚙").click();
    settle(&mut h, 2);
    h.get_by_label("The picture in a window of its own").click();
    settle(&mut h, 3);
    assert!(h.state().detached(), "not detached");
    assert!(
        h.query_by_label_contains("in a window of its own")
            .is_some(),
        "no word of where the picture is"
    );
    // the face is drawn once, in its window (headless: inside this one)
    assert_eq!(h.query_all_by_label_contains("Visualization: ").count(), 1);
    // (Escape soon after the window opened: taken at its turn - the layout
    // changes at most twice a second)
    h.key_press(egui::Key::Escape);
    assert!(
        in_turn(&mut h, |a| !a.detached()),
        "Escape left it detached"
    );
    assert!(
        h.query_by_label_contains("in a window of its own")
            .is_none()
    );
    // and back by a click on the word of where it is
    h.state_mut().set_detached(true);
    settle(&mut h, 2);
    h.get_by_label_contains("in a window of its own").click();
    assert!(in_turn(&mut h, |a| !a.detached()));
}

/// The picture's own window takes what the picture in the main window
/// takes, as the Python player's Detach (it moves the same widget there):
/// a click the next face, the right button the face menu, a double click
/// (or F11) full screen and back, Escape out of full screen first, then
/// back into the main window (review 12: it only knew hover).
#[test]
fn the_picture_in_its_own_window_takes_clicks_and_keys() {
    let home = Scratch::new("detached-input");
    let mut h = window(&home, track(&home));
    assert!(until(&mut h, 5.0, |a| a.is_loaded()));
    h.state_mut().set_detached(true);
    settle(&mut h, 3);
    // a click: the next face (after the double click's wait)
    let before = h.state().mode().to_owned();
    h.get_by_label_contains("Visualization: ").click();
    settle(&mut h, 10);
    assert_eq!(
        h.state().mode(),
        axross_amp::viz::next(&before),
        "a click left the face"
    );
    // the right button: the face menu
    h.get_by_label_contains("Visualization: ").click_secondary();
    settle(&mut h, 3);
    assert!(
        h.query_by_label("Generative").is_some(),
        "no face menu on the right button"
    );
    h.key_press(egui::Key::Escape);
    settle(&mut h, 3);
    // a double click: full screen, and again: back (the face stays)
    let face = h.state().mode().to_owned();
    h.get_by_label_contains("Visualization: ").click();
    h.run_steps(1);
    h.get_by_label_contains("Visualization: ").click();
    settle(&mut h, 10);
    assert!(
        h.state().detached_fullscreen(),
        "a double click: no full screen"
    );
    assert_eq!(h.state().mode(), face, "a double click changed the face");
    // Escape: out of full screen first, the window stays (each key at
    // once after the change before: taken at its turn)
    h.key_press(egui::Key::Escape);
    assert!(
        in_turn(&mut h, |a| !a.detached_fullscreen()),
        "Escape: still full screen"
    );
    assert!(
        h.state().detached(),
        "Escape left full screen and the window"
    );
    // F11: full screen; Escape twice: out of it, then back in the main window
    h.key_press(egui::Key::F11);
    assert!(
        in_turn(&mut h, |a| a.detached_fullscreen()),
        "F11: no full screen"
    );
    h.key_press(egui::Key::Escape);
    settle(&mut h, 3);
    h.key_press(egui::Key::Escape);
    assert!(
        in_turn(&mut h, |a| !a.detached() && !a.detached_fullscreen()),
        "Escape twice: still detached"
    );
}

/// Frames until `done` holds, for as long as a change of the layout may
/// wait its turn (half a second, and a little): whether it did.
fn in_turn(h: &mut Harness<'static, App>, done: impl Fn(&App) -> bool) -> bool {
    for _ in 0..16 {
        if done(h.state()) {
            return true;
        }
        settle(h, 1);
    }
    done(h.state())
}
