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
//!   settings): BlueZ 5.83 and newer say why a link went down (Device1's
//!   `Disconnected` signal - "org.bluez.Reason.Local" is this computer's
//!   own doing), and that decides. Older BlueZ says nothing: a disconnect
//!   while music plays is a drop; one while nothing plays is tried again
//!   once, after a long wait ([`Timing::idle_retry`]) - and if the link
//!   that try made is disconnected again while nothing plays (within
//!   [`Timing::idle_window`]), that was the user: stopped. Play takes such
//!   a stop back;
//! * **no tug of war**: a link this player made that goes down within
//!   seconds, three times in a row, for any reason but a lost link
//!   (Timeout) or the computer's sleep (Suspend) - the device's own power
//!   button putting it in standby, a phone taking a speaker that serves one
//!   host, another program - stops it;
//! * **the pairing lost** (the device forgot this computer, a key rejected):
//!   stopped until it is paired again or Connect is pressed; a device that
//!   offers no profile this computer can use: stopped after five tries;
//! * **the adapter off** (switched off, rfkill), **the device gone or
//!   unpaired**, **BlueZ not running**: nothing is tried - and once the
//!   adapter is on again (the device back, BlueZ back) it is connected
//!   again; a stop the user made (here or elsewhere) and a tug-of-war stop
//!   outlast all that (but not a removal or unpairing: pairing it again is
//!   the user's word);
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
    /// A link of ours that went down sooner than this after it was made
    /// (for any reason but Timeout and Suspend) counts toward [`FIGHTS`].
    pub fight_window: Duration,
    /// How often BlueZ itself is asked whether a kept device is connected,
    /// beside its signals (one lost on the bus): rarely.
    pub check_every: Duration,
    /// BlueZ before 5.83, nothing playing, a link down without a reason:
    /// the one try after this long.
    pub idle_retry: Duration,
    /// ... and the link that try made, down again within this long while
    /// nothing plays (still no reason): the user's doing.
    pub idle_window: Duration,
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
            idle_retry: Duration::from_secs(30),
            idle_window: Duration::from_secs(300),
        }
    }
}

/// Quick drops of links this player made, in a row, before it stops:
/// someone or something else wants the device disconnected.
pub const FIGHTS: u32 = 3;

/// Tries that BlueZ refuses for want of a profile, in a row, before it stops.
pub const PROFILE_TRIES: u32 = 5;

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
    /// Disconnected on this computer by another program (BlueZ said
    /// "Local"; before BlueZ 5.83: disconnected again while nothing played).
    DisconnectedElsewhere,
    /// The links it made went down again and again right after being made.
    Fought,
    /// The device refused the pairing's key (it forgot this computer).
    PairingLost,
    /// BlueZ found no profile this computer can use, try after try.
    NoProfile,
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
    /// Play takes it back (as Connect here does).
    pub fn by_user(self) -> bool {
        matches!(
            self,
            Why::DisconnectedElsewhere | Why::Fought | Why::NoProfile
        )
    }

    /// Connect here takes it back.
    fn by_connect(self) -> bool {
        self.by_user() || matches!(self, Why::UserDisconnected | Why::PairingLost)
    }

    /// Outlasts the adapter going off and on, BlueZ going and coming.
    fn sticky(self) -> bool {
        matches!(
            self,
            Why::UserDisconnected | Why::DisconnectedElsewhere | Why::Fought | Why::PairingLost
        )
    }

    /// What the window says, in the language in use.
    pub fn label(self) -> String {
        let key = match self {
            Why::UserDisconnected => "user_disconnected",
            Why::DisconnectedElsewhere => "elsewhere",
            Why::Fought => "fought",
            Why::PairingLost => "pairing_lost",
            Why::NoProfile => "no_profile",
            Why::AdapterOff => "adapter_off",
            Why::Removed => "removed",
            Why::NotPaired => "not_paired",
            Why::Blocked => "blocked",
            Why::NoBluez => "no_bluez",
        };
        crate::i18n::tr(&format!("bluetooth.keep.why.{key}"), &[])
    }

    /// The same in English (the log's).
    pub fn text(self) -> &'static str {
        match self {
            Why::UserDisconnected => "disconnected here - Connect resumes",
            Why::DisconnectedElsewhere => {
                "disconnected by another program - Play or Connect resumes"
            }
            Why::Fought => {
                "it keeps being disconnected right after each reconnect (its power button, \
                 another device, another program) - Play or Connect resumes"
            }
            Why::PairingLost => {
                "the device refused this computer's key - pair it again (Forget, then Pair)"
            }
            Why::NoProfile => {
                "no audio profile this computer can use (the sound server's Bluetooth \
                 support?) - Play or Connect tries again"
            }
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

/// Why BlueZ says a link went down (Device1's `Disconnected` signal,
/// BlueZ 5.83 and newer).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reason {
    /// This computer ended it: a program here (bluetoothctl, the desktop's
    /// settings, this player), the adapter switched off, a link with no
    /// profile on it let go.
    Local,
    /// The device ended it: switched off or to standby, its own sleep
    /// timer, another host taking it.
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

    /// A drop for which the device or the link is to blame, not anyone's
    /// will: never a tug of war.
    fn innocent(self) -> bool {
        matches!(self, Reason::Timeout | Reason::Suspend)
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
    /// Connect the device of this address; the try's number (its answer
    /// is given back with it: [`Keeper::connect_answer`]).
    Connect(String, u64),
}

/// One kept device.
#[derive(Clone, Debug)]
struct Machine {
    phase: Phase,
    /// The waits' step: 0 after a link that held [`Timing::stable`].
    level: u32,
    /// Quick drops of our links in a row.
    fights: u32,
    /// Disconnect pressed here (when), not yet seen done - forgotten after
    /// [`USER_DISCONNECT_WINDOW`] (a Disconnect that failed).
    user_disconnecting: Option<Instant>,
    /// A stop that outlasts the adapter and BlueZ ([`Why::sticky`]), and when.
    held: Option<(Why, Instant)>,
    /// The latest reason BlueZ gave, and when.
    reason: Option<(Reason, Instant)>,
    /// The last drop was judged without a reason (when; whether it counted
    /// toward the tug of war): a reason within [`Timing::reason_window`]
    /// judges it again.
    guessed: Option<(Instant, bool)>,
    /// The one try after a reasonless drop while nothing played is waiting
    /// or under way; the link it made (when).
    idle_try: bool,
    idle_made: Option<Instant>,
    /// Tries refused for want of a profile, in a row.
    profile_fails: u32,
    /// The number of the latest Connect asked for.
    serial: u64,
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
            held: None,
            reason: None,
            guessed: None,
            idle_try: false,
            idle_made: None,
            profile_fails: 0,
            serial: 0,
            seen: None,
        }
    }

    fn stop(&mut self, why: Why, now: Instant) {
        self.phase = Phase::Stopped(why);
        self.idle_try = false;
        if why.sticky() {
            self.held = Some((why, now));
        }
    }

    /// Tried again after the wait of the next level (no longer the one
    /// long-waited try of a guess: a try that failed goes on as any).
    fn retry(&mut self, timing: &Timing, chance: f64, attempt: u32, now: Instant) {
        self.idle_try = false;
        let wait = backoff(timing, self.level, chance);
        self.level = self.level.saturating_add(1);
        self.phase = Phase::Waiting {
            attempt,
            at: now + wait,
        };
    }

    /// Back to trying: no stop of the user's any more.
    fn resume(&mut self, at: Instant) {
        self.held = None;
        self.fights = 0;
        self.level = 0;
        self.profile_fails = 0;
        self.idle_try = false;
        self.phase = Phase::Waiting { attempt: 1, at };
    }
}

/// The status of a kept device as the window shows it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Connected,
    Connecting {
        attempt: u32,
    },
    /// `guess`: the one try after a reasonless drop while nothing played
    /// (BlueZ before 5.83).
    Waiting {
        attempt: u32,
        at: Instant,
        guess: bool,
    },
    Stopped(Why),
    /// Kept, not seen yet (BlueZ still being asked).
    Pending,
}

impl Status {
    /// The words of the window; `now` for the time left.
    pub fn text(&self, now: Instant) -> String {
        match self {
            Status::Connected => t!("bluetooth.keep.status.connected"),
            Status::Connecting { attempt } => {
                t!("bluetooth.keep.status.connecting", attempt = *attempt)
            }
            Status::Waiting { attempt, at, guess } => {
                let left = at.saturating_duration_since(now).as_secs_f64().ceil() as u64;
                let why = if *guess {
                    format!(" ({})", t!("bluetooth.keep.status.guess"))
                } else {
                    String::new()
                };
                if left == 0 {
                    format!(
                        "{}{why}",
                        t!("bluetooth.keep.status.waiting_now", attempt = *attempt)
                    )
                } else {
                    format!(
                        "{}{why}",
                        t!(
                            "bluetooth.keep.status.waiting",
                            attempt = *attempt,
                            left = left
                        )
                    )
                }
            }
            Status::Stopped(why) => t!("bluetooth.keep.status.stopped", why = why.label()),
            Status::Pending => t!("bluetooth.keep.status.pending"),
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
    serials: u64,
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

/// Whether the player's output stream is to be held open (silence while
/// nothing plays) for a kept device: only where the sound server's sink the
/// stream plays to is a connected kept device's own - the default sink when
/// the player's output is the default (`output_choice` ""), the sink chosen
/// otherwise, and that sink there (the engine falls back to the default
/// output when the one chosen is not). Never the laptop's speakers or an
/// HDMI output on its behalf. `sinks`: the sound server's sink names.
pub fn holds(
    connected: &[String],
    output_choice: &str,
    sinks: &[String],
    default_sink: &str,
) -> bool {
    let its = |sink: &str, address: &str| {
        crate::bluetooth::find_sink(&[(sink.to_owned(), String::new())], address, &[]).is_some()
    };
    connected.iter().any(|address| {
        sinks.iter().any(|sink| {
            its(sink, address)
                && if output_choice.is_empty() {
                    sink == default_sink
                } else {
                    output_choice.contains(sink.as_str())
                }
        })
    })
}

impl Keeper {
    pub fn new(timing: Timing, seed: u64) -> Keeper {
        Keeper {
            timing,
            machines: BTreeMap::new(),
            bluez: false,
            playing: false,
            rng: seed | 1,
            serials: 0,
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

    /// A stop carried over from a client before this one ("Try again"):
    /// the device starts as stopped so.
    pub fn carry(&mut self, address: &str, why: Why, now: Instant) {
        if let Some(m) = address_key(address).and_then(|a| self.machines.get_mut(&a))
            && why.sticky()
        {
            m.stop(why, now);
        }
    }

    /// The stops a client after this one is to carry over.
    pub fn held(&self) -> Vec<(String, Why)> {
        self.machines
            .iter()
            .filter_map(|(a, m)| m.held.map(|(why, _)| (a.clone(), why)))
            .collect()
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
    /// disconnect elsewhere (or the tug of war, or no profile) is taken
    /// back - also while the adapter is off, for when it is on again (not
    /// one disconnected here).
    fn play_started(&mut self, now: Instant) {
        for m in self.machines.values_mut() {
            if m.held.is_some_and(|(why, _)| why.by_user()) {
                m.held = None;
            }
            match m.phase {
                Phase::Waiting { attempt, .. } => {
                    m.idle_try = false;
                    m.phase = Phase::Waiting { attempt, at: now }
                }
                Phase::Stopped(why) if why.by_user() => m.resume(now),
                _ => {}
            }
        }
    }

    /// Disconnect pressed here for `address`.
    pub fn user_disconnect(&mut self, address: &str, now: Instant) {
        if let Some(m) = address_key(address).and_then(|a| self.machines.get_mut(&a)) {
            m.user_disconnecting = Some(now);
            if !matches!(m.phase, Phase::Connected { .. } | Phase::Off) {
                m.stop(Why::UserDisconnected, now);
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
            m.held = None;
            if let Phase::Stopped(why) = m.phase
                && why.by_connect()
            {
                m.resume(now + first);
            }
        }
    }

    /// BlueZ answers (or not): without it nothing is tried.
    pub fn set_bluez(&mut self, there: bool) {
        self.bluez = there;
    }

    /// BlueZ said why a link went down.
    pub fn reason(&mut self, address: &str, reason: Reason, now: Instant) {
        let timing = self.timing;
        let chance = self.chance();
        let Some(m) = address_key(address).and_then(|a| self.machines.get_mut(&a)) else {
            return;
        };
        m.reason = Some((reason, now));
        // (it came after the link was seen down, judged without it: judged again)
        let Some((at, fought)) = m.guessed else {
            return;
        };
        if now.saturating_duration_since(at) > timing.reason_window {
            return;
        }
        m.guessed = None;
        if fought && reason.innocent() {
            m.fights = m.fights.saturating_sub(1);
        }
        match (reason, m.phase) {
            (Reason::Authentication, Phase::Waiting { .. } | Phase::Stopped(_)) => {
                m.stop(Why::PairingLost, now)
            }
            (Reason::Local, Phase::Waiting { .. }) => {
                m.stop(Why::DisconnectedElsewhere, now);
            }
            (Reason::Local, _) => {}
            // a guess was wrong: a drop after all (a tug-of-war stop only for a
            // lost link or sleep - a quick Remote drop is one too)
            (_, Phase::Stopped(Why::DisconnectedElsewhere)) => {
                m.held = None;
                m.retry(&timing, chance, 1, now);
            }
            (r, Phase::Stopped(Why::Fought)) if r.innocent() => {
                m.held = None;
                m.retry(&timing, chance, 1, now);
            }
            // the one long-waited try was a guess: with the reason, as any drop
            (_, Phase::Waiting { attempt, .. }) if m.idle_try => {
                m.idle_try = false;
                m.retry(&timing, chance, attempt, now);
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
            if m.user_disconnecting.take().is_some() {
                m.held = Some((Why::UserDisconnected, now));
            }
            match why {
                // (pairing it again is the user's word: no stop of before holds)
                Why::Removed | Why::NotPaired => m.held = None,
                // a "Local" disconnect just before the adapter or BlueZ went
                // was the adapter's own (BlueZ takes the links down first)
                _ => {
                    if let Some((Why::DisconnectedElsewhere, at)) = m.held
                        && now.saturating_duration_since(at) <= timing.reason_window
                    {
                        m.held = None;
                    }
                }
            }
            m.phase = Phase::Stopped(why);
            m.idle_try = false;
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
                m.held = None;
                m.profile_fails = 0;
                let ours = matches!(m.phase, Phase::Connecting { .. });
                if std::mem::take(&mut m.idle_try) && ours {
                    m.idle_made = Some(now);
                }
                m.phase = Phase::Connected { since: now, ours };
            }
            return;
        }
        // not connected
        match m.phase {
            Phase::Connected { since, ours } if was_connected || before.is_none() => {
                // the link went down
                if m.user_disconnecting.take().is_some() {
                    m.stop(Why::UserDisconnected, now);
                    return;
                }
                let reason = m
                    .reason
                    .filter(|(_, at)| now.saturating_duration_since(*at) <= timing.reason_window)
                    .map(|(r, _)| r);
                m.reason = None;
                let held = now.saturating_duration_since(since);
                if held >= timing.stable {
                    m.level = 0;
                    m.fights = 0;
                }
                let idle_made = m.idle_made.take();
                match reason {
                    Some(Reason::Authentication) => m.stop(Why::PairingLost, now),
                    // our own try whose link this computer let go at once (no
                    // profile came up on it): a failed try, nobody's will
                    Some(Reason::Local) if ours && held < timing.settle => {
                        m.retry(&timing, chance, 2, now)
                    }
                    Some(Reason::Local) => m.stop(Why::DisconnectedElsewhere, now),
                    // BlueZ before 5.83, nothing playing: one try after a long
                    // wait - unless the link that very try made went so
                    None if !playing => {
                        m.guessed = Some((now, false));
                        if idle_made.is_some_and(|at| {
                            now.saturating_duration_since(at) < timing.idle_window
                        }) {
                            m.stop(Why::DisconnectedElsewhere, now);
                        } else {
                            m.idle_try = true;
                            m.phase = Phase::Waiting {
                                attempt: 1,
                                at: now + timing.idle_retry,
                            };
                        }
                    }
                    _ => {
                        // a quick drop of a link of ours, for any reason but a
                        // lost link or the computer's sleep: the tug of war
                        let fought = ours
                            && held < timing.fight_window
                            && !reason.is_some_and(Reason::innocent);
                        if reason.is_none() {
                            m.guessed = Some((now, fought));
                        }
                        if fought {
                            m.fights += 1;
                            if m.fights >= FIGHTS {
                                return m.stop(Why::Fought, now);
                            }
                        }
                        m.retry(&timing, chance, 1, now);
                    }
                }
            }
            // a link reported as made, then not there after all: a drop
            Phase::Connected { .. } => m.retry(&timing, chance, 1, now),
            // first seen (the start, the switch turned on, a client made
            // anew), or back after the adapter, the device or BlueZ was
            // away: connected now - unless a stop of the user's holds
            Phase::Off
            | Phase::Stopped(
                Why::AdapterOff | Why::Removed | Why::NotPaired | Why::Blocked | Why::NoBluez,
            ) => match m.held {
                Some((why, _)) => m.phase = Phase::Stopped(why),
                None => m.resume(now),
            },
            // a Connect under way, a try waiting, a stop: as they are
            Phase::Connecting { .. } | Phase::Waiting { .. } | Phase::Stopped(_) => {}
        }
    }

    /// BlueZ answered our Connect of `address` (whichever try it was):
    /// `Ok`, else the error ("name: message").
    pub fn connect_done(&mut self, address: &str, result: Result<(), String>, now: Instant) {
        let serial = address_key(address)
            .and_then(|a| self.machines.get(&a))
            .map(|m| m.serial)
            .unwrap_or(0);
        self.connect_answer(address, serial, result, now);
    }

    /// BlueZ answered try `serial` of `address`; an answer to a try before
    /// the latest changes nothing.
    pub fn connect_answer(
        &mut self,
        address: &str,
        serial: u64,
        result: Result<(), String>,
        now: Instant,
    ) {
        let timing = self.timing;
        let chance = self.chance();
        let Some(m) = address_key(address).and_then(|a| self.machines.get_mut(&a)) else {
            return;
        };
        let Phase::Connecting { attempt, .. } = m.phase else {
            return; // (stopped meanwhile: the answer changes nothing)
        };
        if serial != m.serial {
            return;
        }
        let error = match result {
            Ok(()) => String::new(),
            Err(e) if e.contains("AlreadyConnected") => String::new(),
            Err(e) => e,
        };
        if error.is_empty() {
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
        let low = error.to_lowercase();
        if [
            "authenticationfailed",
            "authenticationrejected",
            "key-missing",
            "keymissing",
        ]
        .iter()
        .any(|k| low.contains(k))
        {
            return m.stop(Why::PairingLost, now);
        }
        if ["profile-unavailable", "error.notsupported"]
            .iter()
            .any(|k| low.contains(k))
        {
            m.profile_fails += 1;
            if m.profile_fails >= PROFILE_TRIES {
                return m.stop(Why::NoProfile, now);
            }
        }
        m.retry(&timing, chance, attempt.saturating_add(1), now);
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
                        self.serials += 1;
                        m.serial = self.serials;
                        m.phase = Phase::Connecting {
                            attempt,
                            answered: None,
                        };
                        todo.push(Do::Connect(key.clone(), m.serial));
                    }
                }
                Phase::Connecting {
                    attempt,
                    answered: Some(at),
                } if now.saturating_duration_since(at) >= timing.settle => {
                    // BlueZ said yes and no link came
                    m.retry(&timing, chance, attempt.saturating_add(1), now);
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
                    Phase::Waiting { attempt, at } => Status::Waiting {
                        attempt,
                        at,
                        guess: m.idle_try,
                    },
                    Phase::Stopped(why) => Status::Stopped(why),
                };
                (a.clone(), status)
            })
            .collect()
    }

    /// The kept devices connected now (their output may be held open).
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

    /// The addresses a tick asks to connect.
    fn addrs(todo: Vec<Do>) -> Vec<String> {
        todo.into_iter().map(|Do::Connect(a, _)| a).collect()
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
        assert_eq!(addrs(k.tick(t0, |_| false)), [A]);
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
            assert_eq!(addrs(k.tick(now, |_| false)), [A], "{attempt}");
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

    /// BlueZ before 5.83 gives no reason. While music plays a drop is a
    /// drop; while nothing plays it is tried once after a long wait (review
    /// M-3) - and the link that try made, disconnected again while nothing
    /// plays, was the user's doing. A reason arriving late judges again.
    #[test]
    fn without_a_reason_a_drop_while_paused_is_tried_once_while_playing_as_any() {
        crate::english_for_tests();
        let t0 = Instant::now();
        let idle = timing().idle_retry;
        // paused: one try after the long wait, said as a guess
        let mut k = connected_at(t0);
        let t1 = t0 + secs(600.0);
        k.observe(A, seen(false), t1);
        assert_eq!(
            k.phase(A),
            Phase::Waiting {
                attempt: 1,
                at: t1 + idle
            }
        );
        assert!(matches!(
            k.statuses()[A],
            Status::Waiting { guess: true, .. }
        ));
        assert!(k.statuses()[A].text(t1).contains("BlueZ did not say why"));
        assert!(k.tick(t1 + idle - secs(1.0), |_| false).is_empty());
        assert_eq!(addrs(k.tick(t1 + idle, |_| false)), [A]);
        k.connect_done(A, Ok(()), t1 + idle + secs(1.0));
        k.observe(A, seen(true), t1 + idle + secs(1.0));
        // disconnected again while nothing plays (the user, in GNOME): stopped
        let t2 = t1 + idle + secs(120.0);
        k.observe(A, seen(false), t2);
        assert_eq!(k.phase(A), Phase::Stopped(Why::DisconnectedElsewhere));
        assert!(k.tick(t2 + secs(3600.0), |_| false).is_empty());
        // Play takes it back
        k.set_playing(true, t2 + secs(4000.0));
        assert!(matches!(k.phase(A), Phase::Waiting { .. }));
        // the try fails (out of range, switched off): the usual waits, no limit
        let mut k = connected_at(t0);
        k.observe(A, seen(false), t1);
        k.tick(t1 + idle, |_| false);
        k.connect_done(
            A,
            Err("org.bluez.Error.Failed: page-timeout".into()),
            t1 + idle,
        );
        assert!(matches!(k.phase(A), Phase::Waiting { attempt: 2, .. }));
        assert!(!matches!(
            k.statuses()[A],
            Status::Waiting { guess: true, .. }
        ));
        // a link that held past the window and goes again: one more try, not a stop
        let mut k = connected_at(t0);
        k.observe(A, seen(false), t1);
        k.tick(t1 + idle, |_| false);
        k.observe(A, seen(true), t1 + idle);
        let late = t1 + idle + timing().idle_window + secs(1.0);
        k.observe(A, seen(false), late);
        assert_eq!(
            k.phase(A),
            Phase::Waiting {
                attempt: 1,
                at: late + idle
            }
        );
        // the reason arrives late: Remote - a drop, tried after the usual wait
        let mut k = connected_at(t0);
        k.observe(A, seen(false), t1);
        k.reason(A, Reason::Remote, t1 + secs(0.5));
        assert_eq!(
            k.phase(A),
            Phase::Waiting {
                attempt: 1,
                at: t1 + secs(1.5)
            }
        );
        // late Local: the user's
        let mut k = connected_at(t0);
        k.observe(A, seen(false), t1);
        k.reason(A, Reason::Local, t1 + secs(0.5));
        assert_eq!(k.phase(A), Phase::Stopped(Why::DisconnectedElsewhere));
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
        assert_eq!(addrs(k.tick(t0 + secs(600.0), |_| false)), [A]);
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

    // -- the review of bt-keep-connected (2026-12-03): its repros, as they
    // -- now hold

    /// M-1: a speaker whose power button puts it in standby (it wakes on a
    /// page), or one that serves one host and is taken by the phone: BlueZ
    /// 5.83+ says "Remote" each time our link goes down seconds after we
    /// made it. The tug-of-war guard stops it, as for unexplained drops.
    #[test]
    fn review_m1_quick_remote_drops_of_our_links_are_a_tug_of_war_too() {
        let t0 = Instant::now();
        let mut k = connected_at(t0);
        let mut now = t0 + secs(100.0);
        let mut reconnects = 0;
        for _ in 0..10 {
            k.reason(A, Reason::Remote, now);
            k.observe(A, seen(false), now);
            let Phase::Waiting { at, .. } = k.phase(A) else {
                break;
            };
            assert_eq!(k.tick(at, |_| false).len(), 1);
            reconnects += 1;
            k.connect_done(A, Ok(()), at);
            k.observe(A, seen(true), at);
            now = at + secs(3.0); // the speaker's power button again
        }
        assert_eq!(k.phase(A), Phase::Stopped(Why::Fought), "{reconnects}");
        assert_eq!(reconnects, FIGHTS, "the speaker woken {reconnects} times");
        // Unknown counts too; Timeout and Suspend (a lost link, sleep) never
        for (reason, fights) in [
            (Reason::Unknown, true),
            (Reason::Timeout, false),
            (Reason::Suspend, false),
        ] {
            let mut k = connected_at(t0);
            let mut now = t0 + secs(100.0);
            for _ in 0..10 {
                k.reason(A, reason, now);
                k.observe(A, seen(false), now);
                let Phase::Waiting { at, .. } = k.phase(A) else {
                    break;
                };
                k.tick(at, |_| false);
                k.connect_done(A, Ok(()), at);
                k.observe(A, seen(true), at);
                now = at + secs(3.0);
            }
            assert_eq!(
                k.phase(A) == Phase::Stopped(Why::Fought),
                fights,
                "{reason:?}: {:?}",
                k.phase(A)
            );
        }
        // a late Timeout takes back the fight a reasonless guess counted
        let mut k = connected_at(t0);
        k.set_playing(true, t0);
        let mut now = t0 + secs(100.0);
        k.observe(A, seen(false), now);
        for _ in 0..6 {
            let Phase::Waiting { at, .. } = k.phase(A) else {
                panic!("{:?}", k.phase(A))
            };
            k.tick(at, |_| false);
            k.connect_done(A, Ok(()), at);
            k.observe(A, seen(true), at);
            now = at + secs(2.0);
            k.observe(A, seen(false), now);
            k.reason(A, Reason::Timeout, now + secs(0.1));
        }
        assert!(
            matches!(k.phase(A), Phase::Waiting { .. }),
            "{:?}",
            k.phase(A)
        );
    }

    /// M-3: the review's repro - BlueZ before 5.83, the kept speaker out of
    /// range or switched off by its own timer while nothing plays: tried.
    #[test]
    fn review_m3_older_bluez_a_drop_while_paused_is_tried_again() {
        let t0 = Instant::now();
        let mut k = connected_at(t0);
        k.observe(A, seen(false), t0 + secs(600.0));
        assert!(
            matches!(k.phase(A), Phase::Waiting { .. }),
            "{:?}",
            k.phase(A)
        );
    }

    /// L-1: disconnected in GNOME (Local): respected - also after the adapter
    /// went off and on ten minutes later (suspend, rfkill); and a tug-of-war
    /// stop after bluetoothd restarted. A Local disconnect the adapter's own
    /// power-off brought (within the reason window) is no such stop.
    #[test]
    fn review_l1_stops_of_the_users_outlast_adapter_and_bluez_cycles() {
        let t0 = Instant::now();
        let mut k = connected_at(t0);
        k.reason(A, Reason::Local, t0 + secs(60.0));
        k.observe(A, seen(false), t0 + secs(60.0));
        assert_eq!(k.phase(A), Phase::Stopped(Why::DisconnectedElsewhere));
        k.observe(A, off(), t0 + secs(600.0));
        assert_eq!(k.phase(A), Phase::Stopped(Why::AdapterOff));
        k.observe(A, seen(false), t0 + secs(605.0));
        assert!(
            k.tick(t0 + secs(605.0), |_| false).is_empty(),
            "{:?}",
            k.phase(A)
        );
        assert_eq!(k.phase(A), Phase::Stopped(Why::DisconnectedElsewhere));
        // Play takes it back - also while the adapter is off
        k.observe(A, off(), t0 + secs(700.0));
        k.set_playing(true, t0 + secs(701.0));
        k.observe(A, seen(false), t0 + secs(702.0));
        assert_eq!(addrs(k.tick(t0 + secs(702.0), |_| false)), [A]);
        // the tug of war, then bluetoothd restarting
        let mut k = connected_at(t0);
        k.set_playing(true, t0);
        let mut now = t0 + secs(100.0);
        k.observe(A, seen(false), now);
        for _ in 0..FIGHTS {
            let Phase::Waiting { at, .. } = k.phase(A) else {
                break;
            };
            k.tick(at, |_| false);
            k.connect_done(A, Ok(()), at);
            k.observe(A, seen(true), at);
            now = at + secs(2.0);
            k.observe(A, seen(false), now);
        }
        assert_eq!(k.phase(A), Phase::Stopped(Why::Fought));
        k.set_bluez(false);
        k.observe(A, None, now + secs(10.0));
        k.set_bluez(true);
        k.observe(A, seen(false), now + secs(12.0));
        assert!(
            k.tick(now + secs(12.0), |_| false).is_empty(),
            "{:?}",
            k.phase(A)
        );
        // a removal ends such a stop (pairing again is the user's word)
        k.observe(A, None, now + secs(20.0));
        k.observe(A, seen(false), now + secs(30.0));
        assert_eq!(addrs(k.tick(now + secs(30.0), |_| false)), [A]);
    }

    /// L-2: our Connect brings the link up, no profile comes on it and the
    /// host lets the link go (Local) seconds later: a failed try, tried
    /// again - not "disconnected by another program".
    #[test]
    fn review_l2_our_failed_connect_torn_down_locally_is_a_failed_try() {
        let t0 = Instant::now();
        let mut k = Keeper::new(timing(), 7);
        k.set_kept(&[A.into()]);
        k.set_bluez(true);
        k.observe(A, seen(false), t0);
        assert_eq!(k.tick(t0, |_| false).len(), 1);
        k.observe(A, seen(true), t0 + secs(0.5));
        k.reason(A, Reason::Local, t0 + secs(2.5));
        k.observe(A, seen(false), t0 + secs(2.5));
        k.connect_done(A, Err("org.bluez.Error.Failed".into()), t0 + secs(2.6));
        assert!(
            matches!(k.phase(A), Phase::Waiting { .. }),
            "{:?}",
            k.phase(A)
        );
        // (one that held past the settle time and goes Local: the user's)
        let Phase::Waiting { at, .. } = k.phase(A) else {
            panic!()
        };
        k.tick(at, |_| false);
        k.observe(A, seen(true), at);
        k.reason(A, Reason::Local, at + secs(20.0));
        k.observe(A, seen(false), at + secs(20.0));
        assert_eq!(k.phase(A), Phase::Stopped(Why::DisconnectedElsewhere));
    }

    /// L-7: a device that refuses this computer's key is not paged every
    /// minute for ever: stopped, "pair it again"; a device without a usable
    /// profile after five tries; the Authentication reason likewise.
    #[test]
    fn review_l7_hopeless_errors_stop_the_tries() {
        let t0 = Instant::now();
        let start = || {
            let mut k = Keeper::new(timing(), 7);
            k.set_kept(&[A.into()]);
            k.set_bluez(true);
            k.observe(A, seen(false), t0);
            k
        };
        for error in [
            "org.bluez.Error.AuthenticationFailed: Authentication Failed",
            "org.bluez.Error.Failed: br-connection-key-missing",
            "org.bluez.Error.AuthenticationRejected",
        ] {
            let mut k = start();
            k.tick(t0, |_| false);
            k.connect_done(A, Err(error.into()), t0);
            assert_eq!(k.phase(A), Phase::Stopped(Why::PairingLost), "{error}");
            assert!(k.tick(t0 + secs(3600.0), |_| false).is_empty());
            // it outlasts the adapter; Connect here, or pairing again, ends it
            k.observe(A, off(), t0 + secs(1.0));
            k.observe(A, seen(false), t0 + secs(2.0));
            assert_eq!(k.phase(A), Phase::Stopped(Why::PairingLost));
            k.set_playing(true, t0 + secs(3.0));
            assert_eq!(k.phase(A), Phase::Stopped(Why::PairingLost), "not Play");
            k.user_connect(A, t0 + secs(4.0));
            assert!(matches!(k.phase(A), Phase::Waiting { .. }));
        }
        let mut k = start();
        let mut now = t0;
        for i in 0..PROFILE_TRIES {
            let Phase::Waiting { at, .. } = k.phase(A) else {
                panic!("{i}: {:?}", k.phase(A))
            };
            now = at.max(now);
            assert_eq!(k.tick(now, |_| false).len(), 1);
            k.connect_done(
                A,
                Err("org.bluez.Error.Failed: br-connection-profile-unavailable".into()),
                now,
            );
        }
        assert_eq!(k.phase(A), Phase::Stopped(Why::NoProfile));
        k.set_playing(true, now + secs(1.0));
        assert!(
            matches!(k.phase(A), Phase::Waiting { .. }),
            "Play tries again"
        );
        // a drop that BlueZ says was an authentication failure
        let mut k = connected_at(t0);
        k.reason(A, Reason::Authentication, t0 + secs(50.0));
        k.observe(A, seen(false), t0 + secs(50.0));
        assert_eq!(k.phase(A), Phase::Stopped(Why::PairingLost));
    }

    /// L-6: a client made anew ("Try again") carries the stops over.
    #[test]
    fn review_l6_stops_are_carried_to_a_new_keeper() {
        let t0 = Instant::now();
        let mut k = connected_at(t0);
        k.user_disconnect(A, t0 + secs(1.0));
        k.observe(A, seen(false), t0 + secs(2.0));
        assert_eq!(k.held(), [(A.to_owned(), Why::UserDisconnected)]);
        let mut fresh = Keeper::new(timing(), 9);
        fresh.set_kept(&[A.into()]);
        fresh.set_bluez(true);
        for (a, why) in k.held() {
            fresh.carry(&a, why, t0 + secs(3.0));
        }
        fresh.observe(A, seen(false), t0 + secs(3.0));
        assert!(fresh.tick(t0 + secs(100.0), |_| false).is_empty());
        assert_eq!(fresh.phase(A), Phase::Stopped(Why::UserDisconnected));
        // (what is no stop of the user's is not carried)
        fresh.carry(A, Why::AdapterOff, t0);
        assert_eq!(fresh.held(), [(A.to_owned(), Why::UserDisconnected)]);
    }

    /// I-3: the answer to a try before the latest changes nothing.
    #[test]
    fn review_i3_a_late_answer_to_an_old_try_is_ignored() {
        let t0 = Instant::now();
        let mut k = Keeper::new(timing(), 7);
        k.set_kept(&[A.into()]);
        k.set_bluez(true);
        k.observe(A, seen(false), t0);
        let Do::Connect(_, first) = k.tick(t0, |_| false).remove(0);
        k.user_disconnect(A, t0 + secs(0.1));
        k.user_connect(A, t0 + secs(0.2));
        let Do::Connect(_, second) = k.tick(t0 + secs(5.0), |_| false).remove(0);
        assert_ne!(first, second);
        k.connect_answer(
            A,
            first,
            Err("org.bluez.Error.Failed".into()),
            t0 + secs(5.1),
        );
        assert!(
            matches!(k.phase(A), Phase::Connecting { .. }),
            "{:?}",
            k.phase(A)
        );
        k.connect_answer(
            A,
            second,
            Err("org.bluez.Error.Failed".into()),
            t0 + secs(5.2),
        );
        assert!(matches!(k.phase(A), Phase::Waiting { .. }));
    }

    /// M-2: the output is held open only where the sink it plays to is the
    /// kept device's own - never the laptop's speakers or HDMI because a
    /// kept device happens to be connected.
    #[test]
    fn review_m2_the_output_is_held_only_on_the_kept_devices_own_sink() {
        let bt = "bluez_output.AA_BB_CC_DD_EE_01.1".to_owned();
        let builtin = "alsa_output.pci-0000_00_1f.3.analog-stereo".to_owned();
        let hdmi = "alsa_output.pci-0000_01_00.1.hdmi-stereo".to_owned();
        let sinks = vec![builtin.clone(), hdmi.clone(), bt.clone()];
        let kept = vec![A.to_owned()];
        // the default output: held only where the default sink is the device's
        assert!(holds(&kept, "", &sinks, &bt));
        assert!(!holds(&kept, "", &sinks, &builtin));
        assert!(!holds(&kept, "", &sinks, &hdmi));
        // the sink not there (yet): not held, whatever the default says
        assert!(!holds(&kept, "", std::slice::from_ref(&builtin), &bt));
        // chosen outright: the device's sink, there
        let chosen = format!("pulseaudio:{bt}");
        assert!(holds(&kept, &chosen, &sinks, &builtin));
        assert!(!holds(
            &kept,
            &chosen,
            std::slice::from_ref(&builtin),
            &builtin
        ));
        assert!(!holds(&kept, &format!("pulseaudio:{hdmi}"), &sinks, &bt));
        // (PulseAudio's names too; nothing kept connected: nothing held)
        let pa = "bluez_sink.aa_bb_cc_dd_ee_01.a2dp_sink".to_owned();
        assert!(holds(&kept, "", std::slice::from_ref(&pa), &pa));
        assert!(!holds(&[], "", &sinks, &bt));
        assert!(!holds(&["11:22:33:44:55:66".into()], "", &sinks, &bt));
    }
}
