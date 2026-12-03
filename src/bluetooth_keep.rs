//! *Keep connected*: a Bluetooth speaker or headset the user ticked stays
//! connected - connected at the start and when playback starts, connected
//! again after a drop nobody here asked for (with a growing wait between
//! tries: 1 s, 2 s, 4 s ... at most 60 s, a little jitter, no limit while
//! the switch is on), and let be where the user wants it apart:
//!
//! * **Disconnect in this player** stops it until the device is connected
//!   again (by anyone), Connect is pressed here, the switch is turned off
//!   and on, or the player starts anew;
//! * **a disconnect by another program** (bluetoothctl, the desktop's
//!   settings): where BlueZ says why a link went down (its Device1
//!   `Disconnected` signal - "org.bluez.Reason.Local" is this computer's
//!   own doing) that decides; where it does not (older BlueZ), a disconnect
//!   while nothing plays counts as the user's, one while music plays as a
//!   drop. Play takes such a stop back. A link of ours that goes down three
//!   times within seconds of being made, unexplained, is someone else's
//!   doing too: no tug of war;
//! * **the adapter off** (switched off, rfkill), **the device gone or
//!   unpaired**, **BlueZ not running**: nothing is tried - and once the
//!   adapter is on again (the device back, BlueZ back) it is connected again;
//! * **the switch off**: nothing at all.
//!
//! This module is the decision alone - no D-Bus, no threads, no clock of its
//! own: every step is given the time ([`Keeper::observe`], [`Keeper::tick`]),
//! so the tests drive it through hours in microseconds. `src/bluetooth.rs`
//! feeds it BlueZ's signals and carries out what it asks.

use std::collections::BTreeMap;
use std::time::{Duration, Instant};

/// How the keeper waits: the first wait, the longest, how much of a wait is
/// left to chance, how long a link has to hold before the waits start from
/// the first again, how long a Connect that BlueZ answered may take to show
/// as connected, how long a disconnect's reason may come after it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Timing {
    pub first: Duration,
    pub most: Duration,
    /// 0..1: a wait is shortened by up to this part of it, at random (two
    /// players, or a player and the device, do not knock in step).
    pub jitter: f64,
    pub stable: Duration,
    pub settle: Duration,
    pub reason_window: Duration,
    /// A link of ours that went down sooner than this after it was made,
    /// unexplained, counts toward [`FIGHTS`].
    pub fight_window: Duration,
    /// How often BlueZ itself is asked whether a kept device is connected,
    /// beside its signals (one lost on the bus): rarely.
    pub check_every: Duration,
}

impl Default for Timing {
    fn default() -> Self {
        Timing {
            first: Duration::from_secs(1),
            most: Duration::from_secs(60),
            jitter: 0.25,
            stable: Duration::from_secs(30),
            settle: Duration::from_secs(5),
            reason_window: Duration::from_secs(2),
            fight_window: Duration::from_secs(15),
            check_every: Duration::from_secs(60),
        }
    }
}

/// Unexplained quick drops of links this player made, in a row, before it
/// stops: someone else is disconnecting the device.
pub const FIGHTS: u32 = 3;

/// How long a Disconnect pressed here waits to be seen done (BlueZ's
/// answer can take a while); a link that goes down later is judged anew.
pub const USER_DISCONNECT_WINDOW: Duration = Duration::from_secs(30);

/// The wait before try `level` (0: the first after a drop): `first`
/// doubled each time, at most `most`, shortened by up to `jitter` of it
/// (`chance` in 0..1).
pub fn backoff(timing: &Timing, level: u32, chance: f64) -> Duration {
    let full = timing
        .first
        .saturating_mul(1u32.checked_shl(level.min(31)).unwrap_or(u32::MAX))
        .min(timing.most);
    let cut = timing.jitter.clamp(0.0, 1.0) * chance.clamp(0.0, 1.0);
    full.mul_f64(1.0 - cut)
}

/// Why a device the switch is on for is not connected and not tried.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Why {
    /// Disconnect was pressed in this player.
    UserDisconnected,
    /// Disconnected on this computer by another program (or, without a
    /// reason from BlueZ, while nothing played).
    DisconnectedElsewhere,
    /// Disconnected again and again right after being connected.
    Fought,
    AdapterOff,
    /// BlueZ does not know the device (removed, never seen on this adapter).
    Removed,
    NotPaired,
    /// Blocked in BlueZ.
    Blocked,
    /// BlueZ is not running, or the system bus cannot be reached.
    NoBluez,
}

impl Why {
    /// Waits only for the user: Play, Connect, the switch.
    pub fn by_user(self) -> bool {
        matches!(
            self,
            Why::UserDisconnected | Why::DisconnectedElsewhere | Why::Fought
        )
    }

    /// What the window says.
    pub fn text(self) -> &'static str {
        match self {
            Why::UserDisconnected => "disconnected here - Connect resumes",
            Why::DisconnectedElsewhere => {
                "disconnected by another program - Play or Connect resumes"
            }
            Why::Fought => "something else keeps disconnecting it - Play or Connect resumes",
            Why::AdapterOff => "the adapter is off - resumes when it is on",
            Why::Removed => "the device is gone - resumes when it is back",
            Why::NotPaired => "not paired - pair it first",
            Why::Blocked => "blocked - unblock it first",
            Why::NoBluez => "BlueZ is not there - resumes when it is",
        }
    }
}

/// Where a kept device stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    /// The switch is off (or the device was never seen): nothing is done.
    Off,
    /// Connected, since then; `ours`: this player connected it.
    Connected {
        since: Instant,
        ours: bool,
    },
    /// A Connect of ours is under way (try `attempt` since the link was
    /// lost); `answered`: BlueZ said yes then, and the link is awaited.
    Connecting {
        attempt: u32,
        answered: Option<Instant>,
    },
    /// Try `attempt` at `at`.
    Waiting {
        attempt: u32,
        at: Instant,
    },
    Stopped(Why),
}

/// Why BlueZ says a link went down (Device1's `Disconnected` signal).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reason {
    /// This computer ended it: a program here (bluetoothctl, the desktop's
    /// settings, this player), the adapter switched off.
    Local,
    /// The device ended it: switched off, its own sleep timer.
    Remote,
    /// The link was lost: out of range.
    Timeout,
    /// The computer went to sleep.
    Suspend,
    Authentication,
    Unknown,
}

impl Reason {
    /// From BlueZ's name of it ("org.bluez.Reason.Local", ...).
    pub fn from_dbus(name: &str) -> Reason {
        match name.rsplit('.').next().unwrap_or("") {
            "Local" => Reason::Local,
            "Remote" => Reason::Remote,
            "Timeout" => Reason::Timeout,
            "Suspend" => Reason::Suspend,
            "Authentication" => Reason::Authentication,
            _ => Reason::Unknown,
        }
    }
}

/// What BlueZ says of a kept device now (None: BlueZ does not know it).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Seen {
    pub paired: bool,
    pub connected: bool,
    pub blocked: bool,
    /// Its adapter is powered.
    pub powered: bool,
}

/// What the keeper wants done.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Do {
    /// Connect the device of this address.
    Connect(String),
}

/// One kept device.
#[derive(Clone, Debug)]
struct Machine {
    phase: Phase,
    /// The waits' step: 0 after a link that held [`Timing::stable`].
    level: u32,
    /// Unexplained quick drops of our links in a row.
    fights: u32,
    /// Disconnect pressed here (when), not yet seen done - forgotten after
    /// [`USER_DISCONNECT_WINDOW`] (a Disconnect that failed).
    user_disconnecting: Option<Instant>,
    /// The latest reason BlueZ gave, and when.
    reason: Option<(Reason, Instant)>,
    /// The last drop was judged without a reason (when): a reason that
    /// comes within [`Timing::reason_window`] judges it again.
    guessed: Option<Instant>,
    /// The connection seen last (None: not yet seen).
    seen: Option<Option<Seen>>,
}

impl Machine {
    fn new() -> Machine {
        Machine {
            phase: Phase::Off,
            level: 0,
            fights: 0,
            user_disconnecting: None,
            reason: None,
            guessed: None,
            seen: None,
        }
    }
}

/// The status of a kept device as the window shows it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Connected,
    Connecting {
        attempt: u32,
    },
    Waiting {
        attempt: u32,
        at: Instant,
    },
    Stopped(Why),
    /// Kept, not seen yet (BlueZ still being asked).
    Pending,
}

impl Status {
    /// The words of the window; `now` for the time left.
    pub fn text(&self, now: Instant) -> String {
        match self {
            Status::Connected => "kept connected".into(),
            Status::Connecting { attempt } => format!("reconnecting (attempt {attempt})…"),
            Status::Waiting { attempt, at } => {
                let left = at.saturating_duration_since(now).as_secs_f64().ceil() as u64;
                if left == 0 {
                    format!("reconnecting (attempt {attempt})…")
                } else {
                    format!("reconnecting: attempt {attempt} in {left} s")
                }
            }
            Status::Stopped(why) => format!("keep connected paused: {}", why.text()),
            Status::Pending => "keep connected: waiting for BlueZ".into(),
        }
    }
}

/// The kept devices, by address (upper case, "AA:BB:CC:DD:EE:FF").
pub struct Keeper {
    timing: Timing,
    machines: BTreeMap<String, Machine>,
    /// BlueZ answers (the bus there, bluetoothd running).
    bluez: bool,
    playing: bool,
    /// A small generator for the jitter (xorshift; seeded by the caller).
    rng: u64,
}

/// An address as kept: upper case, six pairs of hex digits.
pub fn address_key(address: &str) -> Option<String> {
    crate::state::bluetooth_address(&address.replace('-', ":"))
}

/// An address as it may be logged: the last two pairs only.
pub fn masked(address: &str) -> String {
    match address.rsplitn(3, ':').collect::<Vec<_>>().as_slice() {
        [b, a, _] => format!("XX:XX:XX:XX:{a}:{b}"),
        _ => "XX:XX:XX:XX:XX:XX".into(),
    }
}

impl Keeper {
    pub fn new(timing: Timing, seed: u64) -> Keeper {
        Keeper {
            timing,
            machines: BTreeMap::new(),
            bluez: false,
            playing: false,
            rng: seed | 1,
        }
    }

    pub fn timing(&self) -> &Timing {
        &self.timing
    }

    fn chance(&mut self) -> f64 {
        // xorshift64
        let mut x = self.rng;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.rng = x;
        (x >> 11) as f64 / (1u64 << 53) as f64
    }

    /// The addresses the switch is on for; others are let be (a device no
    /// longer kept is forgotten here at once: nothing more is tried).
    pub fn set_kept(&mut self, addresses: &[String]) {
        let keys: Vec<String> = addresses.iter().filter_map(|a| address_key(a)).collect();
        self.machines.retain(|a, _| keys.contains(a));
        for k in keys {
            self.machines.entry(k).or_insert_with(Machine::new);
        }
    }

    pub fn kept(&self) -> impl Iterator<Item = &String> {
        self.machines.keys()
    }

    pub fn is_kept(&self, address: &str) -> bool {
        address_key(address).is_some_and(|a| self.machines.contains_key(&a))
    }

    /// Whether music plays (a reasonless disconnect while it plays is a drop).
    pub fn set_playing(&mut self, playing: bool, now: Instant) {
        let started = playing && !self.playing;
        self.playing = playing;
        if started {
            self.play_started(now);
        }
    }

    /// Playback started: a device waiting is tried now, one stopped by a
    /// disconnect elsewhere is taken back (not one disconnected here).
    fn play_started(&mut self, now: Instant) {
        for m in self.machines.values_mut() {
            match m.phase {
                Phase::Waiting { attempt, .. } => m.phase = Phase::Waiting { attempt, at: now },
                Phase::Stopped(Why::DisconnectedElsewhere | Why::Fought) => {
                    m.fights = 0;
                    m.level = 0;
                    m.phase = Phase::Waiting {
                        attempt: 1,
                        at: now,
                    };
                }
                _ => {}
            }
        }
    }

    /// Disconnect pressed here for `address`.
    pub fn user_disconnect(&mut self, address: &str, now: Instant) {
        if let Some(m) = address_key(address).and_then(|a| self.machines.get_mut(&a)) {
            m.user_disconnecting = Some(now);
            if !matches!(m.phase, Phase::Connected { .. } | Phase::Off) {
                m.phase = Phase::Stopped(Why::UserDisconnected);
            }
        }
    }

    /// Connect pressed here for `address`: a stop that waits for the user
    /// ends (the user's own Connect runs; if it fails, the keeper tries on).
    pub fn user_connect(&mut self, address: &str, now: Instant) {
        let first = self.timing.first;
        if let Some(m) = address_key(address).and_then(|a| self.machines.get_mut(&a)) {
            m.user_disconnecting = None;
            m.fights = 0;
            if let Phase::Stopped(why) = m.phase
                && why.by_user()
            {
                m.level = 0;
                m.phase = Phase::Waiting {
                    attempt: 1,
                    at: now + first,
                };
            }
        }
    }

    /// BlueZ answers (or not): without it nothing is tried.
    pub fn set_bluez(&mut self, there: bool) {
        self.bluez = there;
    }

    /// BlueZ said why a link went down.
    pub fn reason(&mut self, address: &str, reason: Reason, now: Instant) {
        let window = self.timing.reason_window;
        let Some(m) = address_key(address).and_then(|a| self.machines.get_mut(&a)) else {
            return;
        };
        m.reason = Some((reason, now));
        // (it came after the link was seen down, judged without it: judged again)
        let Some(at) = m.guessed else { return };
        if now.saturating_duration_since(at) > window {
            return;
        }
        m.guessed = None;
        match (reason, m.phase) {
            (Reason::Local, Phase::Waiting { .. }) => {
                m.phase = Phase::Stopped(Why::DisconnectedElsewhere);
            }
            (Reason::Local, _) => {}
            (_, Phase::Stopped(Why::DisconnectedElsewhere | Why::Fought)) => {
                m.phase = Phase::Waiting {
                    attempt: 1,
                    at: now,
                };
            }
            _ => {}
        }
    }

    /// What BlueZ says of `address` now; the keeper's step from it.
    pub fn observe(&mut self, address: &str, seen: Option<Seen>, now: Instant) {
        let Some(key) = address_key(address) else {
            return;
        };
        let bluez = self.bluez;
        let playing = self.playing;
        let timing = self.timing;
        let chance = self.chance();
        let Some(m) = self.machines.get_mut(&key) else {
            return;
        };
        let before = m.seen;
        m.seen = Some(seen);
        if m.user_disconnecting
            .is_some_and(|at| now.saturating_duration_since(at) > USER_DISCONNECT_WINDOW)
        {
            m.user_disconnecting = None;
        }
        let was_connected = matches!(before, Some(Some(s)) if s.connected);
        // what keeps it from being tried at all, the strongest first
        let blocked = if !bluez {
            Some(Why::NoBluez)
        } else {
            match seen {
                None => Some(Why::Removed),
                Some(s) if !s.paired => Some(Why::NotPaired),
                Some(s) if s.blocked => Some(Why::Blocked),
                Some(s) if !s.powered => Some(Why::AdapterOff),
                _ => None,
            }
        };
        if let Some(why) = blocked {
            // (a stop the user made outlasts the adapter, BlueZ, a removal:
            // it is taken back by the user alone)
            let keep_user = matches!(m.phase, Phase::Stopped(w) if w == Why::UserDisconnected)
                || m.user_disconnecting.is_some();
            m.phase = Phase::Stopped(
                if keep_user && why != Why::Removed && why != Why::NotPaired {
                    Why::UserDisconnected
                } else {
                    why
                },
            );
            if keep_user {
                m.user_disconnecting = None;
            }
            m.guessed = None;
            return;
        }
        let Some(s) = seen else { return };
        if s.connected {
            m.guessed = None;
            // (connected anew: a Disconnect pressed before is done with; one
            // pressed while connected waits for the link to go down)
            if !matches!(m.phase, Phase::Connected { .. }) {
                m.user_disconnecting = None;
                let ours = matches!(m.phase, Phase::Connecting { .. });
                m.phase = Phase::Connected { since: now, ours };
            }
            return;
        }
        // not connected
        match m.phase {
            Phase::Connected { since, ours } if was_connected || before.is_none() => {
                // the link went down
                if m.user_disconnecting.take().is_some() {
                    m.phase = Phase::Stopped(Why::UserDisconnected);
                    return;
                }
                let reason = m
                    .reason
                    .filter(|(_, at)| now.saturating_duration_since(*at) <= timing.reason_window)
                    .map(|(r, _)| r);
                m.reason = None;
                let drop = match reason {
                    Some(Reason::Local) => false,
                    Some(_) => true,
                    None => {
                        m.guessed = Some(now);
                        playing
                    }
                };
                if !drop {
                    m.phase = Phase::Stopped(Why::DisconnectedElsewhere);
                    return;
                }
                let held = now.saturating_duration_since(since);
                if held >= timing.stable {
                    m.level = 0;
                    m.fights = 0;
                }
                if reason.is_none() && ours && held < timing.fight_window {
                    m.fights += 1;
                    if m.fights >= FIGHTS {
                        m.phase = Phase::Stopped(Why::Fought);
                        return;
                    }
                }
                let wait = backoff(&timing, m.level, chance);
                m.level = m.level.saturating_add(1);
                m.phase = Phase::Waiting {
                    attempt: 1,
                    at: now + wait,
                };
            }
            // a link reported as made, then not there after all: a drop
            Phase::Connected { .. } => {
                m.phase = Phase::Waiting {
                    attempt: 1,
                    at: now + backoff(&timing, m.level, chance),
                };
                m.level = m.level.saturating_add(1);
            }
            // first seen (the start, the switch turned on), or back after the
            // adapter, the device or BlueZ was away: connected now
            Phase::Off
            | Phase::Stopped(
                Why::AdapterOff | Why::Removed | Why::NotPaired | Why::Blocked | Why::NoBluez,
            ) => {
                m.level = 0;
                m.fights = 0;
                m.phase = Phase::Waiting {
                    attempt: 1,
                    at: now,
                };
            }
            // a Connect under way, a try waiting, a stop the user made: as they are
            Phase::Connecting { .. } | Phase::Waiting { .. } | Phase::Stopped(_) => {}
        }
    }

    /// BlueZ answered our Connect of `address`: `Ok` (or "already
    /// connected"), else the error's D-Bus name.
    pub fn connect_done(&mut self, address: &str, result: Result<(), String>, now: Instant) {
        let timing = self.timing;
        let chance = self.chance();
        let Some(m) = address_key(address).and_then(|a| self.machines.get_mut(&a)) else {
            return;
        };
        let Phase::Connecting { attempt, .. } = m.phase else {
            return; // (stopped meanwhile: the answer changes nothing)
        };
        let ok = match &result {
            Ok(()) => true,
            Err(name) => name.ends_with("AlreadyConnected"),
        };
        if ok {
            if matches!(m.seen, Some(Some(s)) if s.connected) {
                m.phase = Phase::Connected {
                    since: now,
                    ours: true,
                };
            } else {
                m.phase = Phase::Connecting {
                    attempt,
                    answered: Some(now),
                };
            }
            return;
        }
        Self::failed(m, &timing, chance, attempt, now);
    }

    fn failed(m: &mut Machine, timing: &Timing, chance: f64, attempt: u32, now: Instant) {
        let wait = backoff(timing, m.level, chance);
        m.level = m.level.saturating_add(1);
        m.phase = Phase::Waiting {
            attempt: attempt.saturating_add(1),
            at: now + wait,
        };
    }

    /// The time passed to `now`: the tries that are due (each marked as
    /// under way), a link that held long enough (the waits start anew).
    pub fn tick(&mut self, now: Instant, busy: impl Fn(&str) -> bool) -> Vec<Do> {
        let timing = self.timing;
        let mut todo = Vec::new();
        let keys: Vec<String> = self.machines.keys().cloned().collect();
        for key in keys {
            let chance = self.chance();
            let m = self.machines.get_mut(&key).expect("a kept device");
            match m.phase {
                Phase::Connected { since, .. }
                    if now.saturating_duration_since(since) >= timing.stable =>
                {
                    m.level = 0;
                    m.fights = 0;
                }
                Phase::Waiting { attempt, at } if at <= now => {
                    if busy(&key) {
                        // (an operation of the user's on it: tried after it)
                        m.phase = Phase::Waiting {
                            attempt,
                            at: now + timing.first,
                        };
                    } else {
                        m.phase = Phase::Connecting {
                            attempt,
                            answered: None,
                        };
                        todo.push(Do::Connect(key.clone()));
                    }
                }
                Phase::Connecting {
                    attempt,
                    answered: Some(at),
                } if now.saturating_duration_since(at) >= timing.settle => {
                    // BlueZ said yes and no link came
                    Self::failed(m, &timing, chance, attempt, now);
                }
                _ => {}
            }
        }
        todo
    }

    /// When [`Keeper::tick`] has something to do next (None: nothing
    /// waits - the keeper sleeps until BlueZ or the user says something).
    pub fn next_due(&self) -> Option<Instant> {
        let timing = self.timing;
        self.machines
            .values()
            .filter_map(|m| match m.phase {
                Phase::Waiting { at, .. } => Some(at),
                Phase::Connected { since, .. } if m.level > 0 || m.fights > 0 => {
                    Some(since + timing.stable)
                }
                Phase::Connecting {
                    answered: Some(at), ..
                } => Some(at + timing.settle),
                _ => None,
            })
            .min()
    }

    pub fn phase(&self, address: &str) -> Phase {
        address_key(address)
            .and_then(|a| self.machines.get(&a))
            .map(|m| m.phase)
            .unwrap_or(Phase::Off)
    }

    /// Each kept device's status for the window.
    pub fn statuses(&self) -> BTreeMap<String, Status> {
        self.machines
            .iter()
            .map(|(a, m)| {
                let status = match m.phase {
                    Phase::Off => Status::Pending,
                    Phase::Connected { .. } => Status::Connected,
                    Phase::Connecting { attempt, .. } => Status::Connecting { attempt },
                    Phase::Waiting { attempt, at } => Status::Waiting { attempt, at },
                    Phase::Stopped(why) => Status::Stopped(why),
                };
                (a.clone(), status)
            })
            .collect()
    }

    /// The kept devices connected now (their output is kept open).
    pub fn connected(&self) -> Vec<String> {
        self.machines
            .iter()
            .filter(|(_, m)| matches!(m.phase, Phase::Connected { .. }))
            .map(|(a, _)| a.clone())
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const A: &str = "AA:BB:CC:DD:EE:01";

    fn seen(connected: bool) -> Option<Seen> {
        Some(Seen {
            paired: true,
            connected,
            blocked: false,
            powered: true,
        })
    }

    fn off() -> Option<Seen> {
        Some(Seen {
            powered: false,
            ..seen(false).unwrap()
        })
    }

    fn timing() -> Timing {
        Timing {
            jitter: 0.0,
            ..Timing::default()
        }
    }

    /// A keeper with `A` kept, BlueZ there, the device seen connected at `t0`.
    fn connected_at(t0: Instant) -> Keeper {
        let mut k = Keeper::new(timing(), 7);
        k.set_kept(&[A.to_lowercase()]);
        k.set_bluez(true);
        k.observe(A, seen(true), t0);
        k
    }

    fn secs(s: f64) -> Duration {
        Duration::from_secs_f64(s)
    }

    #[test]
    fn the_waits_double_up_to_a_minute_and_the_jitter_only_shortens() {
        let t = Timing::default();
        let full: Vec<u64> = (0..9).map(|l| backoff(&t, l, 0.0).as_secs()).collect();
        assert_eq!(full, [1, 2, 4, 8, 16, 32, 60, 60, 60]);
        assert_eq!(backoff(&t, 1000, 0.0), Duration::from_secs(60));
        for l in 0..10 {
            for c in [0.0, 0.3, 0.999, 1.0, 5.0, -1.0] {
                let d = backoff(&t, l, c);
                let full = backoff(&t, l, 0.0);
                assert!(d <= full && d >= full.mul_f64(0.75), "{l} {c}: {d:?}");
            }
        }
        // the generator's chances spread over 0..1
        let mut k = Keeper::new(t, 12345);
        let draws: Vec<f64> = (0..1000).map(|_| k.chance()).collect();
        assert!(draws.iter().all(|c| (0.0..1.0).contains(c)));
        let mean = draws.iter().sum::<f64>() / 1000.0;
        assert!((0.4..0.6).contains(&mean), "{mean}");
    }

    #[test]
    fn addresses_are_kept_in_one_form_and_logged_masked() {
        assert_eq!(address_key("aa-bb-cc-dd-ee-01").as_deref(), Some(A));
        assert_eq!(address_key(" aa:bb:cc:dd:ee:01 ").as_deref(), Some(A));
        assert!(address_key("aa:bb:cc:dd:ee").is_none());
        assert!(address_key("aa:bb:cc:dd:ee:0g").is_none());
        assert!(address_key("/org/bluez/hci0").is_none());
        assert_eq!(masked(A), "XX:XX:XX:XX:EE:01");
        assert!(!masked(A).contains("AA:BB"));
    }

    #[test]
    fn at_the_start_a_kept_device_is_connected_at_once() {
        let t0 = Instant::now();
        let mut k = Keeper::new(timing(), 1);
        k.set_kept(&[A.into()]);
        k.set_bluez(true);
        assert_eq!(k.statuses()[A], Status::Pending);
        k.observe(A, seen(false), t0);
        assert_eq!(k.tick(t0, |_| false), vec![Do::Connect(A.into())]);
        assert!(matches!(k.phase(A), Phase::Connecting { attempt: 1, .. }));
        // (nothing twice while it runs)
        assert!(k.tick(t0 + secs(10.0), |_| false).is_empty());
        k.connect_done(A, Ok(()), t0 + secs(1.0));
        k.observe(A, seen(true), t0 + secs(1.1));
        assert!(matches!(k.phase(A), Phase::Connected { ours: true, .. }));
        assert_eq!(k.connected(), vec![A.to_owned()]);
        assert_eq!(k.statuses()[A].text(t0), "kept connected");
    }

    #[test]
    fn a_drop_is_reconnected_with_growing_waits_without_limit() {
        let t0 = Instant::now();
        let mut k = connected_at(t0);
        k.set_playing(true, t0);
        // held a minute, then lost (out of range)
        let t1 = t0 + secs(60.0);
        k.reason(A, Reason::Timeout, t1);
        k.observe(A, seen(false), t1);
        assert_eq!(
            k.phase(A),
            Phase::Waiting {
                attempt: 1,
                at: t1 + secs(1.0)
            }
        );
        assert_eq!(k.next_due(), Some(t1 + secs(1.0)));
        assert!(k.tick(t1 + secs(0.5), |_| false).is_empty(), "too soon");
        let mut now = t1 + secs(1.0);
        let mut waits = Vec::new();
        for attempt in 1..=12u32 {
            assert_eq!(
                k.tick(now, |_| false),
                vec![Do::Connect(A.into())],
                "{attempt}"
            );
            k.connect_done(A, Err("org.bluez.Error.Failed".into()), now);
            let Phase::Waiting { attempt: next, at } = k.phase(A) else {
                panic!("{:?}", k.phase(A))
            };
            assert_eq!(next, attempt + 1);
            waits.push((at - now).as_secs());
            now = at;
        }
        assert_eq!(waits, [2, 4, 8, 16, 32, 60, 60, 60, 60, 60, 60, 60]);
        assert_eq!(
            k.statuses()[A].text(now - secs(12.0)),
            "reconnecting: attempt 13 in 12 s"
        );
        // back: connected, and after a stable while the waits start from 1 s again
        assert_eq!(k.tick(now, |_| false).len(), 1);
        k.connect_done(A, Ok(()), now);
        k.observe(A, seen(true), now);
        assert!(matches!(k.phase(A), Phase::Connected { .. }));
        assert_eq!(k.next_due(), Some(now + secs(30.0)));
        let later = now + secs(31.0);
        assert!(k.tick(later, |_| false).is_empty());
        assert_eq!(k.next_due(), None, "nothing to wake for");
        k.reason(A, Reason::Remote, later);
        k.observe(A, seen(false), later);
        assert_eq!(
            k.phase(A),
            Phase::Waiting {
                attempt: 1,
                at: later + secs(1.0)
            }
        );
    }

    #[test]
    fn a_short_lived_link_does_not_reset_the_waits() {
        let t0 = Instant::now();
        let mut k = connected_at(t0);
        k.set_playing(true, t0);
        let mut now = t0 + secs(100.0);
        let mut waits = Vec::new();
        for _ in 0..5 {
            k.reason(A, Reason::Timeout, now);
            k.observe(A, seen(false), now);
            let Phase::Waiting { at, .. } = k.phase(A) else {
                panic!()
            };
            waits.push((at - now).as_secs());
            k.tick(at, |_| false);
            k.connect_done(A, Ok(()), at);
            k.observe(A, seen(true), at);
            now = at + secs(5.0); // (held 5 s: not stable)
        }
        assert_eq!(waits, [1, 2, 4, 8, 16]);
    }

    #[test]
    fn disconnect_here_stops_it_until_connected_again() {
        let t0 = Instant::now();
        let mut k = connected_at(t0);
        k.set_playing(true, t0);
        k.user_disconnect(A, t0 + secs(0.5));
        // the model still says connected meanwhile (BlueZ not yet done)
        k.observe(A, seen(true), t0 + secs(0.6));
        // (BlueZ calls ours a local disconnect)
        k.reason(A, Reason::Local, t0 + secs(1.0));
        k.observe(A, seen(false), t0 + secs(1.0));
        assert_eq!(k.phase(A), Phase::Stopped(Why::UserDisconnected));
        assert!(k.tick(t0 + secs(3600.0), |_| false).is_empty());
        assert_eq!(k.next_due(), None);
        // Play does not undo the user's Disconnect
        k.set_playing(false, t0);
        k.set_playing(true, t0 + secs(5.0));
        assert_eq!(k.phase(A), Phase::Stopped(Why::UserDisconnected));
        // neither does the adapter going off and on
        k.observe(A, off(), t0 + secs(6.0));
        k.observe(A, seen(false), t0 + secs(7.0));
        assert_eq!(k.phase(A), Phase::Stopped(Why::UserDisconnected));
        // connected by anyone (here: another program): kept again
        k.observe(A, seen(true), t0 + secs(8.0));
        assert!(matches!(k.phase(A), Phase::Connected { ours: false, .. }));
        // Connect pressed here after a Disconnect here: the keeper tries too
        k.user_disconnect(A, t0 + secs(8.5));
        k.observe(A, seen(false), t0 + secs(9.0));
        assert_eq!(k.phase(A), Phase::Stopped(Why::UserDisconnected));
        k.user_connect(A, t0 + secs(10.0));
        assert_eq!(
            k.phase(A),
            Phase::Waiting {
                attempt: 1,
                at: t0 + secs(11.0)
            }
        );
    }

    /// A Disconnect pressed here that BlueZ never carried out: a drop
    /// minutes later is a drop, not the user's.
    #[test]
    fn a_disconnect_here_that_never_happened_is_forgotten() {
        let t0 = Instant::now();
        let mut k = connected_at(t0);
        k.set_playing(true, t0);
        k.user_disconnect(A, t0 + secs(1.0));
        k.observe(A, seen(true), t0 + secs(2.0));
        assert!(matches!(k.phase(A), Phase::Connected { .. }));
        let later = t0 + secs(1.0) + USER_DISCONNECT_WINDOW + secs(1.0);
        k.reason(A, Reason::Timeout, later);
        k.observe(A, seen(false), later);
        assert!(
            matches!(k.phase(A), Phase::Waiting { .. }),
            "{:?}",
            k.phase(A)
        );
    }

    #[test]
    fn a_disconnect_by_another_program_is_respected() {
        let t0 = Instant::now();
        let mut k = connected_at(t0);
        k.set_playing(true, t0);
        // BlueZ says: this computer did it (bluetoothctl disconnect)
        k.reason(A, Reason::Local, t0 + secs(40.0));
        k.observe(A, seen(false), t0 + secs(40.0));
        assert_eq!(k.phase(A), Phase::Stopped(Why::DisconnectedElsewhere));
        assert!(k.tick(t0 + secs(100.0), |_| false).is_empty());
        // Play takes it back
        k.set_playing(false, t0 + secs(101.0));
        k.set_playing(true, t0 + secs(102.0));
        assert_eq!(
            k.phase(A),
            Phase::Waiting {
                attempt: 1,
                at: t0 + secs(102.0)
            }
        );
        assert_eq!(k.tick(t0 + secs(102.0), |_| false).len(), 1);
    }

    #[test]
    fn without_a_reason_a_disconnect_while_paused_is_the_users_while_playing_a_drop() {
        let t0 = Instant::now();
        let mut k = connected_at(t0);
        // paused
        k.observe(A, seen(false), t0 + secs(40.0));
        assert_eq!(k.phase(A), Phase::Stopped(Why::DisconnectedElsewhere));
        // the reason arrives late: Remote - a drop after all
        k.reason(A, Reason::Remote, t0 + secs(40.5));
        assert!(matches!(k.phase(A), Phase::Waiting { attempt: 1, .. }));
        // playing: a drop; a late Local makes it the user's
        let mut k = connected_at(t0);
        k.set_playing(true, t0);
        k.observe(A, seen(false), t0 + secs(40.0));
        assert!(matches!(k.phase(A), Phase::Waiting { .. }));
        k.reason(A, Reason::Local, t0 + secs(40.5));
        assert_eq!(k.phase(A), Phase::Stopped(Why::DisconnectedElsewhere));
        // a reason long after is no judge of it
        let mut k = connected_at(t0);
        k.set_playing(true, t0);
        k.observe(A, seen(false), t0 + secs(40.0));
        k.reason(A, Reason::Local, t0 + secs(50.0));
        assert!(matches!(k.phase(A), Phase::Waiting { .. }));
        // an old reason does not judge a new drop
        let mut k = connected_at(t0);
        k.set_playing(true, t0);
        k.reason(A, Reason::Local, t0 + secs(1.0));
        k.observe(A, seen(false), t0 + secs(40.0));
        assert!(matches!(k.phase(A), Phase::Waiting { .. }));
    }

    #[test]
    fn three_quick_unexplained_drops_of_our_links_stop_the_tug_of_war() {
        let t0 = Instant::now();
        let mut k = connected_at(t0);
        k.set_playing(true, t0);
        let mut now = t0 + secs(100.0);
        k.observe(A, seen(false), now);
        for round in 0..FIGHTS {
            let Phase::Waiting { at, .. } = k.phase(A) else {
                panic!("round {round}: {:?}", k.phase(A))
            };
            assert_eq!(k.tick(at, |_| false).len(), 1);
            k.connect_done(A, Ok(()), at);
            k.observe(A, seen(true), at);
            now = at + secs(2.0);
            k.observe(A, seen(false), now);
        }
        assert_eq!(k.phase(A), Phase::Stopped(Why::Fought));
        assert!(k.tick(now + secs(1000.0), |_| false).is_empty());
        // drops with a reason (out of range) are never a fight
        let mut k = connected_at(t0);
        let mut now = t0 + secs(100.0);
        k.reason(A, Reason::Timeout, now);
        k.observe(A, seen(false), now);
        for _ in 0..10 {
            let Phase::Waiting { at, .. } = k.phase(A) else {
                panic!("{:?}", k.phase(A))
            };
            k.tick(at, |_| false);
            k.connect_done(A, Ok(()), at);
            k.observe(A, seen(true), at);
            now = at + secs(2.0);
            k.reason(A, Reason::Timeout, now);
            k.observe(A, seen(false), now);
        }
        assert!(matches!(k.phase(A), Phase::Waiting { .. }));
    }

    #[test]
    fn the_adapter_off_stops_it_and_on_again_resumes() {
        let t0 = Instant::now();
        let mut k = connected_at(t0);
        k.set_playing(true, t0);
        // (BlueZ: the links go down first, then Powered)
        k.reason(A, Reason::Local, t0 + secs(5.0));
        k.observe(A, seen(false), t0 + secs(5.0));
        k.observe(A, off(), t0 + secs(5.1));
        assert_eq!(k.phase(A), Phase::Stopped(Why::AdapterOff));
        assert!(k.tick(t0 + secs(500.0), |_| false).is_empty());
        k.set_playing(false, t0);
        k.set_playing(true, t0 + secs(501.0));
        assert_eq!(k.phase(A), Phase::Stopped(Why::AdapterOff), "Play does not");
        k.observe(A, seen(false), t0 + secs(600.0));
        assert_eq!(
            k.tick(t0 + secs(600.0), |_| false),
            vec![Do::Connect(A.into())]
        );
        // a Connect under way when the adapter goes: its answer changes nothing
        k.observe(A, off(), t0 + secs(601.0));
        k.connect_done(A, Err("org.bluez.Error.NotReady".into()), t0 + secs(602.0));
        assert_eq!(k.phase(A), Phase::Stopped(Why::AdapterOff));
    }

    #[test]
    fn a_device_removed_or_unpaired_stops_it_and_back_resumes() {
        let t0 = Instant::now();
        let mut k = connected_at(t0);
        k.observe(A, None, t0 + secs(1.0));
        assert_eq!(k.phase(A), Phase::Stopped(Why::Removed));
        k.observe(
            A,
            Some(Seen {
                paired: false,
                ..seen(false).unwrap()
            }),
            t0 + secs(2.0),
        );
        assert_eq!(k.phase(A), Phase::Stopped(Why::NotPaired));
        assert!(k.tick(t0 + secs(100.0), |_| false).is_empty());
        k.observe(A, seen(false), t0 + secs(200.0));
        assert_eq!(k.tick(t0 + secs(200.0), |_| false).len(), 1);
        // BlueZ away, and back
        k.set_bluez(false);
        k.observe(A, None, t0 + secs(201.0));
        assert_eq!(k.phase(A), Phase::Stopped(Why::NoBluez));
        k.set_bluez(true);
        k.observe(A, seen(false), t0 + secs(202.0));
        assert!(matches!(k.phase(A), Phase::Waiting { .. }));
    }

    #[test]
    fn the_switch_off_does_nothing_at_all() {
        let t0 = Instant::now();
        let mut k = connected_at(t0);
        k.set_kept(&[]);
        k.observe(A, seen(false), t0 + secs(1.0));
        assert!(k.tick(t0 + secs(100.0), |_| false).is_empty());
        assert_eq!(k.phase(A), Phase::Off);
        assert!(k.statuses().is_empty());
        assert!(k.connected().is_empty());
        assert_eq!(k.next_due(), None);
        k.connect_done(A, Ok(()), t0);
        k.set_playing(true, t0);
        assert!(k.tick(t0 + secs(200.0), |_| false).is_empty());
        // on again: tried at once
        k.set_kept(&[A.into()]);
        k.observe(A, seen(false), t0 + secs(300.0));
        assert_eq!(k.tick(t0 + secs(300.0), |_| false).len(), 1);
    }

    #[test]
    fn a_device_busy_with_the_users_operation_is_tried_after_it() {
        let t0 = Instant::now();
        let mut k = Keeper::new(timing(), 3);
        k.set_kept(&[A.into()]);
        k.set_bluez(true);
        k.observe(A, seen(false), t0);
        assert!(k.tick(t0, |a| a == A).is_empty());
        assert_eq!(
            k.phase(A),
            Phase::Waiting {
                attempt: 1,
                at: t0 + secs(1.0)
            }
        );
        assert_eq!(k.tick(t0 + secs(1.0), |_| false).len(), 1);
    }

    #[test]
    fn a_yes_without_a_link_is_a_failure_and_already_connected_a_success() {
        let t0 = Instant::now();
        let mut k = Keeper::new(timing(), 3);
        k.set_kept(&[A.into()]);
        k.set_bluez(true);
        k.observe(A, seen(false), t0);
        k.tick(t0, |_| false);
        k.connect_done(A, Ok(()), t0 + secs(1.0));
        // (a change of something else meanwhile: still awaited)
        k.observe(A, seen(false), t0 + secs(2.0));
        assert!(matches!(
            k.phase(A),
            Phase::Connecting {
                answered: Some(_),
                ..
            }
        ));
        assert_eq!(k.next_due(), Some(t0 + secs(6.0)));
        assert!(k.tick(t0 + secs(6.0), |_| false).is_empty());
        assert!(matches!(k.phase(A), Phase::Waiting { attempt: 2, .. }));
        let Phase::Waiting { at, .. } = k.phase(A) else {
            panic!()
        };
        k.tick(at, |_| false);
        k.observe(A, seen(true), at);
        assert!(matches!(k.phase(A), Phase::Connected { ours: true, .. }));
        // AlreadyConnected counts as done
        let mut k = Keeper::new(timing(), 3);
        k.set_kept(&[A.into()]);
        k.set_bluez(true);
        k.observe(A, seen(false), t0);
        k.tick(t0, |_| false);
        k.connect_done(A, Err("org.bluez.Error.AlreadyConnected".into()), t0);
        assert!(matches!(k.phase(A), Phase::Connecting { .. }));
    }
}
