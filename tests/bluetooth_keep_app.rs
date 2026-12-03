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
    let dir = folder("keep-app-fake");
    keep_in_config(&dir);
    let mut h = harness(&dir, vec![]);
    assert!(
        until(&mut h, 15.0, |app| app.keep_holding()),
        "not connected and held"
    );
    let connected = bus.command("objects", json!({}))[&speaker]["org.bluez.Device1"]["Connected"]
        .as_bool()
        .unwrap();
    assert!(connected);
    // nothing plays: held past the time the output is let go otherwise
    let suspended =
        |h: &harness_type::H| h.state().engine().shared.suspended.load(Ordering::Relaxed);
    let end = Instant::now() + axross_amp::engine::SUSPEND_AFTER + Duration::from_secs(2);
    while Instant::now() < end {
        settle(&mut h, 1);
        assert!(!suspended(&h), "let go while a kept device is connected");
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
    assert!(
        bus.command("objects", json!({}))[&speaker]["org.bluez.Device1"]["Connected"]
            .as_bool()
            .unwrap()
    );
}

mod harness_type {
    pub type H = egui_kittest::Harness<'static, axross_amp::app::App>;
}
