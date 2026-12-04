//! *Keep connected* against axross's fake BlueZ on a private D-Bus (see
//! tests/bluetooth.rs): a kept speaker connected at the start, again after
//! a drop - and let be after a Disconnect here, a disconnect by another
//! program while nothing plays, with the adapter off, the device removed,
//! the switch off. Each test has a bus and a fake of its own; the waits are
//! short (`Timing`), the rules the player's. Without AMP_FAKE_BLUEZ (or
//! dbus-daemon) those pass, saying so; the tests without a bus always run.
#![cfg(target_os = "linux")]

#[path = "support/bluez.rs"]
mod bluez;
use bluez::Bus;

use axross_amp::bluetooth::{Action, Bluetooth, BluetoothView, Options, Status};
use axross_amp::bluetooth_keep::{Status as Keep, Timing, Why};
use serde_json::json;
use std::time::{Duration, Instant};

const A2DP: &str = "0000110b-0000-1000-8000-00805f9b34fb";
const SPEAKER: &str = "AA:BB:CC:DD:EE:01";
const HEADSET: &str = "AA:BB:CC:DD:EE:02";

fn timing() -> Timing {
    Timing {
        first: Duration::from_millis(150),
        most: Duration::from_millis(800),
        jitter: 0.0,
        stable: Duration::from_secs(2),
        settle: Duration::from_secs(1),
        reason_window: Duration::from_millis(500),
        fight_window: Duration::from_millis(300),
        check_every: Duration::from_millis(300),
        idle_retry: Duration::from_millis(600),
        idle_window: Duration::from_secs(3),
    }
}

fn wait_for(
    bt: &Bluetooth,
    what: &str,
    mut done: impl FnMut(&BluetoothView) -> bool,
) -> BluetoothView {
    let end = Instant::now() + Duration::from_secs(15);
    loop {
        let view = bt.view();
        if done(&view) {
            return view;
        }
        assert!(Instant::now() < end, "{what}: {view:#?}");
        std::thread::sleep(Duration::from_millis(15));
    }
}

/// `done` holds all along `secs` (nothing happens that should not).
fn stays(bt: &Bluetooth, what: &str, secs: f32, mut done: impl FnMut(&BluetoothView) -> bool) {
    let end = Instant::now() + Duration::from_secs_f32(secs);
    while Instant::now() < end {
        let view = bt.view();
        assert!(done(&view), "{what}: {view:#?}");
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// A powered adapter and a paired, trusted speaker, not connected.
fn world() -> Option<(Bus, String, String)> {
    let mut bus = Bus::start()?;
    let hci0 = bus.command(
        "add_adapter",
        json!({"name": "hci0", "props": {"Powered": true}}),
    );
    let speaker = add_speaker(&mut bus);
    Some((bus, hci0.as_str().unwrap().to_owned(), speaker))
}

fn add_speaker(bus: &mut Bus) -> String {
    bus.command(
        "add_device",
        json!({"address": SPEAKER,
               "props": {"Name": "Speaker", "Alias": "Speaker", "Icon": "audio-card",
                         "Class": 0x240414, "UUIDs": [A2DP], "Paired": true, "Bonded": true,
                         "Trusted": true}}),
    )
    .as_str()
    .unwrap()
    .to_owned()
}

fn client(bus: &Bus, keep: &[&str]) -> Bluetooth {
    Bluetooth::start_with(
        Options {
            bus: Some(bus.address.clone()),
            keep: keep.iter().map(|a| a.to_string()).collect(),
            timing: timing(),
            ..Options::default()
        },
        || {},
    )
}

/// The Connect calls BlueZ got for `path`.
fn connects(bus: &mut Bus, path: &str) -> usize {
    bus.command("calls", json!({}))
        .as_array()
        .unwrap()
        .iter()
        .filter(|c| c["member"] == "Connect" && c["path"] == path)
        .count()
}

fn connected(v: &BluetoothView, path: &str) -> bool {
    v.device(path).is_some_and(|d| d.connected)
}

fn keep(v: &BluetoothView) -> Option<Keep> {
    v.keep.get(SPEAKER).copied()
}

/// The link lost (out of range): BlueZ says Connected false.
fn drop_link(bus: &mut Bus, path: &str) {
    bus.command(
        "set",
        json!({"path": path, "iface": "org.bluez.Device1", "props": {"Connected": false}}),
    );
}

/// Wait until BlueZ got `n` Connect calls for `path`.
fn until_connects(bus: &mut Bus, path: &str, n: usize) {
    let end = Instant::now() + Duration::from_secs(15);
    while connects(bus, path) < n {
        assert!(
            Instant::now() < end,
            "{} Connect calls, not {n}",
            connects(bus, path)
        );
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// Another program on the bus (bluetoothctl, the desktop's settings).
fn other_program(bus: &mut Bus, path: &str, iface: &str, method: &str) {
    bus.control()
        .call_method(Some("org.bluez"), path, Some(iface), method, &())
        .unwrap();
}

fn power(bus: &mut Bus, adapter: &str, on: bool) {
    bus.control()
        .call_method(
            Some("org.bluez"),
            adapter,
            Some("org.freedesktop.DBus.Properties"),
            "Set",
            &(
                "org.bluez.Adapter1",
                "Powered",
                zbus::zvariant::Value::from(on),
            ),
        )
        .unwrap();
}

macro_rules! world_or_skip {
    () => {
        match world() {
            Some(w) => w,
            None => {
                eprintln!("AMP_FAKE_BLUEZ or dbus-daemon missing: skipped");
                return;
            }
        }
    };
}

#[test]
fn a_kept_speaker_is_connected_at_the_start_and_again_after_drops() {
    let (mut bus, _hci0, speaker) = world_or_skip!();
    let bt = client(&bus, &[&SPEAKER.to_lowercase()]);
    let view = wait_for(&bt, "connected at the start", |v| {
        connected(v, &speaker) && keep(v) == Some(Keep::Connected)
    });
    assert!(
        view.finished.is_empty(),
        "the keeper's connect is no result told"
    );
    assert_eq!(connects(&mut bus, &speaker), 1);
    assert_eq!(bt.keep_connected(), [SPEAKER]);
    // (the slow check asks BlueZ itself, and finds what the signals said)
    let end = Instant::now() + Duration::from_secs(10);
    loop {
        let calls = bus.command("calls", json!({}));
        let asked = calls.as_array().unwrap().iter().any(|c| {
            c["member"] == "Get" && c["path"] == speaker.as_str() && c["body"][1] == "Connected"
        });
        if asked {
            break;
        }
        assert!(Instant::now() < end, "never asked: {calls}");
        std::thread::sleep(Duration::from_millis(50));
    }
    assert_eq!(keep(&bt.view()), Some(Keep::Connected));

    // the link lost while music plays: connected again
    bt.keep_playing(true);
    std::thread::sleep(Duration::from_millis(400)); // (held past the fight window)
    drop_link(&mut bus, &speaker);
    until_connects(&mut bus, &speaker, 2);
    wait_for(&bt, "connected again", |v| {
        connected(v, &speaker) && keep(v) == Some(Keep::Connected)
    });
    assert_eq!(connects(&mut bus, &speaker), 2);

    // out of range: the tries fail, the waits grow, no limit; back: connected
    bus.command(
        "behave",
        json!({"path": speaker, "behaviour":
               {"connect": "error:org.bluez.Error.Failed:br-connection-page-timeout"}}),
    );
    std::thread::sleep(Duration::from_millis(400));
    let dropped = Instant::now();
    drop_link(&mut bus, &speaker);
    wait_for(
        &bt,
        "the fifth try waiting",
        |v| matches!(keep(v), Some(Keep::Waiting { attempt, .. }) if attempt >= 5),
    );
    // 150 + 300 + 600 + 800 ms at least before the fifth try
    assert!(
        dropped.elapsed() >= Duration::from_millis(1800),
        "{:?}",
        dropped.elapsed()
    );
    let tried = connects(&mut bus, &speaker);
    assert!(tried >= 2 + 4, "{tried}");
    // (the waits stay at most `most`: two more tries within ~2 s)
    let end = Instant::now() + Duration::from_secs(5);
    while connects(&mut bus, &speaker) < tried + 2 {
        assert!(Instant::now() < end, "no more tries");
        std::thread::sleep(Duration::from_millis(50));
    }
    bus.command(
        "behave",
        json!({"path": speaker, "behaviour": {"connect": "ok"}}),
    );
    wait_for(&bt, "back in range: connected", |v| {
        connected(v, &speaker) && keep(v) == Some(Keep::Connected)
    });
}

#[test]
fn disconnect_here_is_respected_until_connect_here() {
    let (mut bus, _hci0, speaker) = world_or_skip!();
    let bt = client(&bus, &[SPEAKER]);
    wait_for(&bt, "connected", |v| keep(v) == Some(Keep::Connected));
    bt.keep_playing(true);
    // Disconnect in the player (as its button does: the keeper told first)
    bt.keep_user_disconnect(SPEAKER);
    bt.act(Action::Disconnect {
        device: speaker.clone(),
    });
    wait_for(&bt, "paused by the user", |v| {
        !connected(v, &speaker) && keep(v) == Some(Keep::Stopped(Why::UserDisconnected))
    });
    let before = connects(&mut bus, &speaker);
    // not reconnected - also not by Play
    bt.keep_playing(false);
    bt.keep_playing(true);
    stays(&bt, "left disconnected", 1.5, |v| {
        !connected(v, &speaker) && keep(v) == Some(Keep::Stopped(Why::UserDisconnected))
    });
    assert_eq!(connects(&mut bus, &speaker), before);
    assert!(bt.keep_connected().is_empty());
    // Connect here: kept again - a drop afterwards is reconnected
    bt.keep_user_connect(SPEAKER);
    bt.act(Action::Connect {
        device: speaker.clone(),
    });
    wait_for(&bt, "connected by the user", |v| {
        connected(v, &speaker) && keep(v) == Some(Keep::Connected)
    });
    let before = connects(&mut bus, &speaker);
    std::thread::sleep(Duration::from_millis(400));
    drop_link(&mut bus, &speaker);
    until_connects(&mut bus, &speaker, before + 1);
    wait_for(&bt, "dropped and connected again", |v| {
        connected(v, &speaker) && keep(v) == Some(Keep::Connected)
    });
    assert_eq!(connects(&mut bus, &speaker), before + 1);
}

/// Another program disconnects it (bluetoothctl) while nothing plays, and
/// BlueZ (before 5.83, as the fake) says no reason: a speaker out of range
/// or switched off by its own timer looks the same - so it is tried once,
/// after a long wait (review M-3); disconnected again, it was the user:
/// respected. Play takes that back.
#[test]
fn older_bluez_a_paused_drop_is_tried_once_and_a_second_disconnect_respected() {
    let (mut bus, _hci0, speaker) = world_or_skip!();
    let bt = client(&bus, &[SPEAKER]);
    wait_for(&bt, "connected", |v| keep(v) == Some(Keep::Connected));
    std::thread::sleep(Duration::from_millis(400));
    let dropped = Instant::now();
    other_program(&mut bus, &speaker, "org.bluez.Device1", "Disconnect");
    wait_for(&bt, "the one try waiting", |v| {
        matches!(keep(v), Some(Keep::Waiting { guess: true, .. }))
    });
    until_connects(&mut bus, &speaker, 2);
    assert!(
        dropped.elapsed() >= Duration::from_millis(550),
        "tried before the long wait: {:?}",
        dropped.elapsed()
    );
    wait_for(&bt, "connected by the try", |v| {
        connected(v, &speaker) && keep(v) == Some(Keep::Connected)
    });
    // disconnected again while nothing plays: the user's - not fought over
    std::thread::sleep(Duration::from_millis(400));
    other_program(&mut bus, &speaker, "org.bluez.Device1", "Disconnect");
    wait_for(&bt, "paused: disconnected elsewhere", |v| {
        keep(v) == Some(Keep::Stopped(Why::DisconnectedElsewhere))
    });
    let before = connects(&mut bus, &speaker);
    stays(&bt, "not fought over", 1.5, |v| !connected(v, &speaker));
    assert_eq!(connects(&mut bus, &speaker), before);
    bt.keep_playing(true);
    wait_for(&bt, "connected when playback starts", |v| {
        connected(v, &speaker) && keep(v) == Some(Keep::Connected)
    });
}

/// BlueZ 5.83's Device1 `Disconnected` signal read end to end (the review's
/// patched fake, now tests/support/fake_bluez_ext.py): Remote while paused
/// is a drop - reconnected after the usual wait, not the long one; Local
/// while playing is another program's, respected.
#[test]
fn the_disconnected_signal_decides() {
    let (mut bus, _hci0, speaker) = world_or_skip!();
    let bt = client(&bus, &[SPEAKER]);
    wait_for(&bt, "connected", |v| keep(v) == Some(Keep::Connected));
    std::thread::sleep(Duration::from_millis(400));
    let dropped = Instant::now();
    bus.command(
        "disconnected",
        json!({"path": speaker, "reason": "org.bluez.Reason.Remote"}),
    );
    until_connects(&mut bus, &speaker, 2);
    assert!(
        dropped.elapsed() < Duration::from_millis(550),
        "Remote waited as a guess: {:?}",
        dropped.elapsed()
    );
    wait_for(&bt, "connected again", |v| keep(v) == Some(Keep::Connected));
    bt.keep_playing(true);
    // (past the settle time: a Local drop of a link just made is a failed try)
    std::thread::sleep(Duration::from_millis(1300));
    bus.command(
        "disconnected",
        json!({"path": speaker, "reason": "org.bluez.Reason.Local"}),
    );
    wait_for(&bt, "Local while playing respected", |v| {
        keep(v) == Some(Keep::Stopped(Why::DisconnectedElsewhere))
    });
    let before = connects(&mut bus, &speaker);
    stays(&bt, "not reconnected", 1.0, |v| !connected(v, &speaker));
    assert_eq!(connects(&mut bus, &speaker), before);
}

/// Review M-1 end to end: the speaker's power button puts it in standby
/// (it wakes on a page) - BlueZ says Remote each time, seconds after the
/// player reconnected it. Three times, and the player stops.
#[test]
fn a_speaker_switched_to_standby_again_and_again_is_let_be() {
    let (mut bus, _hci0, speaker) = world_or_skip!();
    let bt = client(&bus, &[SPEAKER]);
    wait_for(&bt, "connected", |v| keep(v) == Some(Keep::Connected));
    for round in 0..3 {
        wait_for(&bt, &format!("round {round}: connected"), |v| {
            connected(v, &speaker) && keep(v) == Some(Keep::Connected)
        });
        bus.command(
            "disconnected",
            json!({"path": speaker, "reason": "org.bluez.Reason.Remote"}),
        );
        wait_for(&bt, &format!("round {round}: seen"), |v| {
            !connected(v, &speaker)
        });
    }
    wait_for(&bt, "stopped", |v| {
        keep(v) == Some(Keep::Stopped(Why::Fought))
    });
    let before = connects(&mut bus, &speaker);
    stays(&bt, "left in standby", 1.5, |v| !connected(v, &speaker));
    assert_eq!(connects(&mut bus, &speaker), before);
}

/// Review L-7: a speaker that forgot this computer refuses its key - the
/// player says so and stops paging it.
#[test]
fn a_refused_key_stops_the_tries() {
    let (mut bus, _hci0, speaker) = world_or_skip!();
    bus.command(
        "behave",
        json!({"path": speaker, "behaviour":
               {"connect": "error:org.bluez.Error.AuthenticationFailed:Authentication Failed"}}),
    );
    let bt = client(&bus, &[SPEAKER]);
    wait_for(&bt, "stopped: the pairing lost", |v| {
        keep(v) == Some(Keep::Stopped(Why::PairingLost))
    });
    let before = connects(&mut bus, &speaker);
    assert_eq!(before, 1);
    stays(&bt, "not paged again", 1.5, |v| {
        keep(v) == Some(Keep::Stopped(Why::PairingLost))
    });
    assert_eq!(connects(&mut bus, &speaker), before);
}

/// Review L-6: "Try again" makes the client anew - a device disconnected
/// here stays disconnected (the stop is carried over).
#[test]
fn a_client_made_anew_keeps_a_disconnect_here() {
    let (mut bus, _hci0, speaker) = world_or_skip!();
    let bt = client(&bus, &[SPEAKER]);
    wait_for(&bt, "connected", |v| keep(v) == Some(Keep::Connected));
    bt.keep_user_disconnect(SPEAKER);
    bt.act(Action::Disconnect {
        device: speaker.clone(),
    });
    wait_for(&bt, "paused by the user", |v| {
        keep(v) == Some(Keep::Stopped(Why::UserDisconnected))
    });
    let held = bt.keep_held();
    assert_eq!(held, [(SPEAKER.to_owned(), Why::UserDisconnected)]);
    drop(bt);
    let before = connects(&mut bus, &speaker);
    let again = Bluetooth::start_with(
        Options {
            bus: Some(bus.address.clone()),
            keep: vec![SPEAKER.into()],
            timing: timing(),
            held,
        },
        || {},
    );
    wait_for(&again, "still paused", |v| {
        keep(v) == Some(Keep::Stopped(Why::UserDisconnected))
    });
    stays(&again, "not reconnected", 1.0, |v| !connected(v, &speaker));
    assert_eq!(connects(&mut bus, &speaker), before);
}

/// Review L-3: two adapters; the speaker paired on hci0, a scan on hci1
/// lists it there unpaired. Kept connected through hci0, not "not paired".
#[test]
fn a_speaker_also_seen_unpaired_on_a_second_adapter_stays_kept() {
    let (mut bus, _hci0, speaker) = world_or_skip!();
    bus.command(
        "add_adapter",
        json!({"name": "hci1", "props": {"Powered": true, "Address": "00:1A:7D:DA:71:14"}}),
    );
    let twin = bus
        .command(
            "add_device",
            json!({"adapter": "hci1", "address": SPEAKER,
                   "props": {"Name": "Speaker", "Icon": "audio-card", "UUIDs": [A2DP]}}),
        )
        .as_str()
        .unwrap()
        .to_owned();
    assert_ne!(twin, speaker);
    let bt = client(&bus, &[SPEAKER]);
    let end = Instant::now() + Duration::from_secs(10);
    loop {
        let v = bt.view();
        if keep(&v) == Some(Keep::Connected) {
            break;
        }
        assert_ne!(
            keep(&v),
            Some(Keep::Stopped(Why::NotPaired)),
            "the twin won"
        );
        assert!(Instant::now() < end, "never connected: {:?}", v.keep);
        std::thread::sleep(Duration::from_millis(20));
    }
    assert!(connected(&bt.view(), &speaker));
    assert_eq!(connects(&mut bus, &twin), 0);
}

/// Review L-4: a device no longer kept is no longer asked about by the
/// slow check (while another still is).
#[test]
fn a_device_no_longer_kept_is_no_longer_polled() {
    let (mut bus, _hci0, _speaker) = world_or_skip!();
    let headset = bus
        .command(
            "add_device",
            json!({"address": HEADSET,
                   "props": {"Name": "Headset", "Icon": "audio-headset", "UUIDs": [A2DP],
                             "Paired": true, "Trusted": true}}),
        )
        .as_str()
        .unwrap()
        .to_owned();
    let bt = client(&bus, &[SPEAKER, HEADSET]);
    wait_for(&bt, "both connected", |v| {
        v.keep.get(SPEAKER) == Some(&Keep::Connected)
            && v.keep.get(HEADSET) == Some(&Keep::Connected)
    });
    bt.set_kept(vec![SPEAKER.into()]);
    wait_for(&bt, "the headset not kept", |v| {
        !v.keep.contains_key(HEADSET)
    });
    std::thread::sleep(Duration::from_millis(400));
    bus.command("clear_calls", json!({}));
    std::thread::sleep(Duration::from_millis(1500)); // (five checks)
    let calls = bus.command("calls", json!({}));
    let asked = |path: &str| {
        calls
            .as_array()
            .unwrap()
            .iter()
            .filter(|c| c["member"] == "Get" && c["path"] == path)
            .count()
    };
    assert_eq!(asked(&headset), 0, "the un-kept headset was asked");
    assert!(asked(&_speaker) > 0, "the kept speaker was not asked");
}

/// The other program disconnects it again and again while music plays
/// (no reason from BlueZ: each looked like a drop) - after three quick
/// ones the player stops trying.
#[test]
fn no_tug_of_war_with_another_program() {
    let (mut bus, _hci0, speaker) = world_or_skip!();
    let bt = client(&bus, &[SPEAKER]);
    bt.keep_playing(true);
    wait_for(&bt, "connected", |v| keep(v) == Some(Keep::Connected));
    for round in 0..3 {
        wait_for(&bt, &format!("round {round}: connected"), |v| {
            connected(v, &speaker)
        });
        other_program(&mut bus, &speaker, "org.bluez.Device1", "Disconnect");
        wait_for(&bt, &format!("round {round}: seen"), |v| {
            !connected(v, &speaker)
        });
    }
    wait_for(&bt, "stopped", |v| {
        keep(v) == Some(Keep::Stopped(Why::Fought))
    });
    let before = connects(&mut bus, &speaker);
    stays(&bt, "left alone", 1.5, |v| !connected(v, &speaker));
    assert_eq!(connects(&mut bus, &speaker), before);
}

#[test]
fn the_adapter_off_pauses_and_on_again_resumes() {
    let (mut bus, hci0, speaker) = world_or_skip!();
    let bt = client(&bus, &[SPEAKER]);
    bt.keep_playing(true);
    wait_for(&bt, "connected", |v| keep(v) == Some(Keep::Connected));
    power(&mut bus, &hci0, false);
    wait_for(&bt, "paused: the adapter off", |v| {
        keep(v) == Some(Keep::Stopped(Why::AdapterOff))
    });
    let before = connects(&mut bus, &speaker);
    stays(&bt, "nothing tried", 1.5, |v| {
        keep(v) == Some(Keep::Stopped(Why::AdapterOff))
    });
    assert_eq!(connects(&mut bus, &speaker), before);
    power(&mut bus, &hci0, true);
    wait_for(&bt, "on again: connected", |v| {
        connected(v, &speaker) && keep(v) == Some(Keep::Connected)
    });
    assert_eq!(connects(&mut bus, &speaker), before + 1);
}

#[test]
fn the_switch_off_stops_everything() {
    let (mut bus, _hci0, speaker) = world_or_skip!();
    let bt = client(&bus, &[SPEAKER]);
    bt.keep_playing(true);
    wait_for(&bt, "connected", |v| keep(v) == Some(Keep::Connected));
    bt.set_kept(Vec::new());
    wait_for(&bt, "no status", |v| v.keep.is_empty());
    assert!(bt.keep_connected().is_empty());
    let before = connects(&mut bus, &speaker);
    drop_link(&mut bus, &speaker);
    wait_for(&bt, "the drop seen", |v| !connected(v, &speaker));
    stays(&bt, "not connected again", 1.5, |v| {
        !connected(v, &speaker) && v.keep.is_empty()
    });
    assert_eq!(connects(&mut bus, &speaker), before);
    // on again: connected at once
    bt.set_kept(vec![SPEAKER.into()]);
    wait_for(&bt, "on: connected", |v| {
        connected(v, &speaker) && keep(v) == Some(Keep::Connected)
    });
}

#[test]
fn a_removed_device_and_bluez_gone_pause_and_their_return_resumes() {
    let (mut bus, hci0, speaker) = world_or_skip!();
    let bt = client(&bus, &[SPEAKER]);
    wait_for(&bt, "connected", |v| keep(v) == Some(Keep::Connected));
    bus.command("remove", json!({"path": speaker}));
    wait_for(&bt, "paused: removed", |v| {
        keep(v) == Some(Keep::Stopped(Why::Removed))
    });
    stays(&bt, "nothing tried", 1.0, |v| {
        keep(v) == Some(Keep::Stopped(Why::Removed))
    });
    // paired again: connected
    assert_eq!(add_speaker(&mut bus), speaker);
    wait_for(&bt, "back: connected", |v| {
        connected(v, &speaker) && keep(v) == Some(Keep::Connected)
    });
    // unpaired: paused
    bus.command(
        "set",
        json!({"path": speaker, "iface": "org.bluez.Device1",
               "props": {"Paired": false, "Connected": false}}),
    );
    wait_for(&bt, "paused: not paired", |v| {
        keep(v) == Some(Keep::Stopped(Why::NotPaired))
    });
    // bluetoothd ends: paused; back with the device: connected
    bus.kill_fake();
    wait_for(&bt, "paused: no BlueZ", |v| {
        v.status == Status::NotRunning && keep(v) == Some(Keep::Stopped(Why::NoBluez))
    });
    bus.start_fake();
    let hci = bus.command(
        "add_adapter",
        json!({"name": "hci0", "props": {"Powered": true}}),
    );
    assert_eq!(hci.as_str().unwrap(), hci0);
    add_speaker(&mut bus);
    wait_for(&bt, "BlueZ back: connected", |v| {
        connected(v, &speaker) && keep(v) == Some(Keep::Connected)
    });
}

/// No bus at all, and a bus that takes the connection and never answers:
/// the client starts and ends at once, the keeper waits without a word to
/// the window's thread; the status says why.
#[test]
fn without_a_bus_nothing_waits() {
    let dir = std::env::temp_dir().join(format!("amp-keep-nobus-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    // nothing there
    let started = Instant::now();
    let bt = Bluetooth::start_with(
        Options {
            bus: Some(format!("unix:path={}", dir.join("none").display())),
            keep: vec![SPEAKER.into()],
            timing: timing(),
            ..Options::default()
        },
        || {},
    );
    bt.keep_playing(true);
    bt.keep_user_connect(SPEAKER);
    let _ = bt.view();
    assert!(
        started.elapsed() < Duration::from_millis(500),
        "{:?}",
        started.elapsed()
    );
    let view = wait_for(&bt, "unavailable", |v| {
        matches!(v.status, Status::Unavailable(_)) && keep(v) == Some(Keep::Stopped(Why::NoBluez))
    });
    assert!(bt.keep_connected().is_empty(), "{view:?}");
    let ended = Instant::now();
    drop(bt);
    assert!(ended.elapsed() < Duration::from_millis(500));

    // a bus that never says a word
    let socket = dir.join("silent");
    let listener = std::os::unix::net::UnixListener::bind(&socket).unwrap();
    listener.set_nonblocking(true).unwrap();
    let held = std::thread::spawn(move || {
        // (every connection held open, never answered, for 4 s)
        let mut kept = Vec::new();
        let end = Instant::now() + Duration::from_secs(4);
        while Instant::now() < end {
            if let Ok((conn, _)) = listener.accept() {
                kept.push(conn);
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        kept.len()
    });
    let started = Instant::now();
    let bt = Bluetooth::start_with(
        Options {
            bus: Some(format!("unix:path={}", socket.display())),
            keep: vec![SPEAKER.into()],
            timing: timing(),
            ..Options::default()
        },
        || {},
    );
    for _ in 0..50 {
        let view = bt.view();
        assert!(bt.keep_connected().is_empty());
        assert!(
            matches!(view.status, Status::Starting | Status::Unavailable(_)),
            "{view:?}"
        );
        bt.keep_playing(true);
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(
        started.elapsed() < Duration::from_secs(2),
        "{:?}",
        started.elapsed()
    );
    let ended = Instant::now();
    drop(bt);
    assert!(ended.elapsed() < Duration::from_millis(500));
    assert!(held.join().unwrap() >= 1, "the client never knocked");
    let _ = std::fs::remove_dir_all(&dir);
}
