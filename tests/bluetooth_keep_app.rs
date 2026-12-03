//! *Keep connected* in the window: a kept device makes the player start
//! its Bluetooth client at once - and that never holds the window up, not
//! with a bus that takes the connection and never answers (opening must
//! never freeze the window: a time budget, end to end). With axross's fake
//! BlueZ: the kept speaker connected, the player's output held open while
//! paused (silence, never let go) - and only while the switch is on: off in
//! the tab, the output is let go as before and the setting is written.
#![cfg(target_os = "linux")]

#[path = "support/bluez.rs"]
mod bluez;

#[path = "support/player.rs"]
mod player;

use axross_amp::app::Tab;
use egui_kittest::kittest::Queryable;
use player::*;
use serde_json::json;
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

const SPEAKER: &str = "AA:BB:CC:DD:EE:01";

fn keep_in_config(dir: &std::path::Path) {
    std::fs::create_dir_all(dir.join("config")).unwrap();
    std::fs::write(
        dir.join("config/axross-amp.json"),
        json!({"bluetooth_keep_connected": [SPEAKER]}).to_string(),
    )
    .unwrap();
}

#[test]
fn a_kept_device_never_holds_up_the_window_and_holds_the_output_only_while_kept() {
    // -- a bus that never answers: the window starts and draws on
    let dir = folder("keep-app-silent");
    keep_in_config(&dir);
    let socket = dir.join("silent-bus");
    let listener = std::os::unix::net::UnixListener::bind(&socket).unwrap();
    listener.set_nonblocking(true).unwrap();
    let stop = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let stopped = stop.clone();
    let silent = std::thread::spawn(move || {
        let mut held = Vec::new();
        let end = Instant::now() + Duration::from_secs(40);
        while Instant::now() < end && !stopped.load(Ordering::Relaxed) {
            if let Ok((conn, _)) = listener.accept() {
                held.push(conn);
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        held.len()
    });
    // SAFETY: the only test of this binary; set before the window starts
    unsafe {
        std::env::set_var(
            "AXROSS_AMP_BLUEZ_BUS",
            format!("unix:path={}", socket.display()),
        )
    };
    let started = Instant::now();
    let mut h = harness(&dir, vec![]);
    let made = started.elapsed();
    let mut slowest = Duration::ZERO;
    for i in 0..40 {
        if i == 20 {
            h.state_mut().set_tab(Tab::Bluetooth);
        }
        let frame = Instant::now();
        settle(&mut h, 1);
        slowest = slowest.max(frame.elapsed());
    }
    let total = started.elapsed();
    // (a window that waited for the bus would wait 40 s here)
    assert!(
        total < Duration::from_secs(20) && slowest < Duration::from_secs(3),
        "made in {made:?}, 40 frames in {total:?}, the slowest {slowest:?}"
    );
    assert!(!h.state().keep_holding(), "held for a device not connected");
    let page = h.state().bluetooth_page();
    let client = page.client.as_ref().expect("started for the kept device");
    assert!(
        matches!(
            client.view().status,
            axross_amp::bluetooth::Status::Starting | axross_amp::bluetooth::Status::Unavailable(_)
        ),
        "{:?}",
        client.view().status
    );
    let quit = Instant::now();
    drop(h);
    assert!(
        quit.elapsed() < Duration::from_secs(5),
        "{:?}",
        quit.elapsed()
    );
    stop.store(true, Ordering::Relaxed);
    assert!(silent.join().unwrap() >= 1, "the client never knocked");

    // -- axross's fake BlueZ: the speaker kept connected, the output held
    let Some(mut bus) = bluez::Bus::start() else {
        eprintln!("AMP_FAKE_BLUEZ or dbus-daemon missing: the rest skipped");
        return;
    };
    bus.command(
        "add_adapter",
        json!({"name": "hci0", "props": {"Powered": true}}),
    );
    let speaker = bus.command(
        "add_device",
        json!({"address": SPEAKER,
               "props": {"Name": "Speaker", "Alias": "Speaker", "Icon": "audio-card",
                         "UUIDs": ["0000110b-0000-1000-8000-00805f9b34fb"],
                         "Paired": true, "Trusted": true}}),
    );
    let speaker = speaker.as_str().unwrap().to_owned();
    // SAFETY: as above
    unsafe { std::env::set_var("AXROSS_AMP_BLUEZ_BUS", &bus.address) };
    let suspended =
        |h: &harness_type::H| h.state().engine().shared.suspended.load(Ordering::Relaxed);
    let connected = |bus: &mut bluez::Bus| {
        bus.command("objects", json!({}))[&speaker]["org.bluez.Device1"]["Connected"]
            .as_bool()
            .unwrap()
    };

    // -- no sound server to ask which output the device is: nothing held on
    // a guess (review M-2), and the tab says why
    let dir = folder("keep-app-nopactl");
    keep_in_config(&dir);
    // SAFETY: as above
    unsafe { std::env::set_var("AXROSS_AMP_PACTL", dir.join("no-pactl")) };
    let mut h = harness(&dir, vec![]);
    assert!(
        until(&mut h, 15.0, |app| app
            .bluetooth_page()
            .hold_note
            .as_deref()
            .is_some_and(|n| n.contains("cannot be asked"))),
        "no word why nothing is held"
    );
    assert!(connected(&mut bus));
    assert!(!h.state().keep_holding(), "held on a guess");
    drop(h);

    // -- axross's fake pactl: the default sink the laptop's, then the speaker's
    let sound = folder("keep-app-pactl");
    let Some((state, _log)) = install_pactl(&sound) else {
        eprintln!("AMP_FAKE_PACTL missing: the rest skipped");
        return;
    };
    let pactl = sound.join("bin/pactl");
    // SAFETY: as above
    unsafe {
        std::env::set_var("AXROSS_AMP_PACTL", &pactl);
        std::env::set_var("FAKE_PACTL_STATE", &state);
    }
    let dir = folder("keep-app-fake");
    keep_in_config(&dir);
    let mut h = harness(&dir, vec![]);
    // the default output is the laptop's: the kept speaker connected, the
    // laptop's output not kept awake for it - let go as ever
    assert!(
        until(&mut h, 15.0, |app| app
            .bluetooth_page()
            .hold_note
            .as_deref()
            .is_some_and(|n| n.contains("alsa_output"))),
        "no word that the default output is another"
    );
    assert!(connected(&mut bus));
    let end = Instant::now() + axross_amp::engine::SUSPEND_AFTER + Duration::from_secs(4);
    while !suspended(&h) && Instant::now() < end {
        assert!(!h.state().keep_holding(), "the laptop's output held");
        settle(&mut h, 1);
        std::thread::sleep(Duration::from_millis(50));
    }
    assert!(
        suspended(&h),
        "the laptop's output kept open for the speaker"
    );
    // the speaker made the default output: held (opened again), paused past
    // the time it is let go otherwise
    let set = std::process::Command::new(&pactl)
        .args(["set-default-sink", "bluez_output.AA_BB_CC_DD_EE_01.1"])
        .status()
        .unwrap();
    assert!(set.success());
    assert!(
        until(&mut h, 15.0, |app| app.keep_holding()),
        "not held on the speaker's own output"
    );
    assert!(h.state().bluetooth_page().hold_note.is_none());
    assert!(until(&mut h, 5.0, |app| !app
        .engine()
        .shared
        .suspended
        .load(Ordering::Relaxed)));
    let end = Instant::now() + axross_amp::engine::SUSPEND_AFTER + Duration::from_secs(2);
    while Instant::now() < end {
        settle(&mut h, 1);
        assert!(
            !suspended(&h),
            "let go while the kept speaker is the output"
        );
        std::thread::sleep(Duration::from_millis(50));
    }
    // the switch off in the tab: not held, let go as before, written
    h.state_mut().set_tab(Tab::Bluetooth);
    settle(&mut h, 5);
    h.get_by_label("Speaker").click();
    settle(&mut h, 3);
    h.get_by_label("Keep connected").click();
    settle(&mut h, 3);
    assert!(!h.state().keep_holding(), "still held with the switch off");
    let end = Instant::now() + axross_amp::engine::SUSPEND_AFTER + Duration::from_secs(4);
    while !suspended(&h) && Instant::now() < end {
        settle(&mut h, 1);
        std::thread::sleep(Duration::from_millis(50));
    }
    assert!(suspended(&h), "the output not let go with the switch off");
    let written = until(&mut h, 15.0, |_| {
        std::fs::read_to_string(dir.join("config/axross-amp.json"))
            .ok()
            .and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok())
            .is_some_and(|v| v.get("bluetooth_keep_connected").is_none())
    });
    assert!(written, "the switch off not written");
    // (the device itself is left as it is: connected)
    assert!(connected(&mut bus));
}

/// axross's fake pactl in `dir` (AMP_FAKE_PACTL; AMP_PYTHON with it): the
/// state file and the log, or None without it.
fn install_pactl(dir: &std::path::Path) -> Option<(std::path::PathBuf, std::path::PathBuf)> {
    let script = std::path::PathBuf::from(std::env::var_os("AMP_FAKE_PACTL")?);
    let python = std::env::var("AMP_PYTHON").unwrap_or_else(|_| "python3".into());
    let code = format!(
        "import sys; sys.path.insert(0, {:?}); import fake_pactl; from pathlib import Path; \
         fake_pactl.install(Path({:?}))",
        script.parent().unwrap(),
        dir
    );
    let status = std::process::Command::new(&python)
        .args(["-c", &code])
        .status()
        .ok()?;
    assert!(status.success());
    Some((dir.join("pactl-state.json"), dir.join("pactl-calls.jsonl")))
}

mod harness_type {
    pub type H = egui_kittest::Harness<'static, axross_amp::app::App>;
}
