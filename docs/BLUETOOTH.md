# Bluetooth

Back to the [README](../README.md) - the overview: the [extended README](README-extended.md).

## The Bluetooth tab (Linux)

- The adapter (power, scan for Classic and / or BLE devices) and the devices with kind, battery,
  signal and state, grouped as connected, paired and nearby.
- Pair, Trust, Connect, Disconnect, Forget - through BlueZ on the system D-Bus
  ([zbus](https://github.com/dbus2/zbus)). A double click connects (pairs first where needed).
- A pairing that asks (confirm a passkey, type a PIN) asks in a dialog; nothing is accepted
  without an answer.
- **Use as audio output** connects a speaker or headset and makes it this player's output.
- **Keep connected** keeps a paired speaker or headset connected and awake (below).

![The Bluetooth tab](bluetooth.png)

## Keep connected

A speaker or headset that stays connected and awake - no reconnecting by hand, no idle (Linux,
through BlueZ; the Bluetooth tab).

- **Turn it on**: select a paired speaker or headset (a device that takes sound: A2DP, headset or
  hands-free; not offered for keyboards or phones) and tick **Keep connected**.
- **Off by default**, kept per device by its address in `~/.config/axross/axross-amp.json`
  (editable while the player is not running; at most 32 devices):

  ```json
  { "bluetooth_keep_connected": ["AA:BB:CC:DD:EE:01"] }
  ```

### What it does

- **Connects it** when the player starts and when playback starts, if it is not connected.
- **Connects it again after a drop**:
  - after 1 s, 2 s, 4 s, 8 s ... at most 60 s apart (each wait shortened by up to a quarter at
    random), for as long as the switch is on;
  - once a link has held 30 s the waits start from 1 s again;
  - which disconnects count as drops depends on the BlueZ version ([below](#when-it-lets-the-device-be)).
- **Follows BlueZ's signals** (the device's `Connected`, the adapter's `Powered`, devices added
  and removed, bluetoothd starting and ending) and asks BlueZ once a minute in case a signal
  was lost (a signal that came meanwhile wins).
- **Keeps it awake**: while it is connected and is the output the player plays to, the player's
  output stream stays open when paused or stopped and plays digital silence, instead of being
  let go after 5 s. A sound server (PipeWire, PulseAudio) suspends an output only when no stream
  plays to it.
  - "The output the player plays to": the default output when the player's output is the
    default and the device is the sound server's default, or the device chosen with *Use as
    audio output*.
  - Which output that is, is asked through `pactl` (followed with `pactl subscribe` while a kept
    device is connected). Where the default output is another device (laptop speakers, an HDMI
    screen) or `pactl` cannot be asked, nothing is held, and the tab says why.
  - The sound server's own suspend setting is not changed: `pactl` has no per-device switch for
    it, and a stream playing makes it moot.
  - **The cost**: the output callback about 47 times a second at 48 kHz writing zeros; beyond the
    player, the sound server's graph running and the codec encoding silence and the radio
    sending it at full rate, on both ends. With LDAC or aptX on a small machine that can be
    measurable CPU, and battery on the speaker. Not measured yet. None of it while the switch is off.

### When it lets the device be

BlueZ **5.83 and newer** say why a link went down (Device1's `Disconnected` signal, with a
reason); before 5.83 (Debian 12 and 13, Ubuntu 24.04 LTS among others) it says nothing.

| What happened | What the player does |
|---|---|
| **Disconnect** pressed in the player | nothing more, until it is connected again (by anyone), **Connect** is pressed here, the switch is turned off and on, or the player starts anew - also across the adapter going off and on, bluetoothd restarting, "Try again" |
| BlueZ 5.83+: the reason is *Local* (another program here: bluetoothctl, the desktop's settings) | respected - also across the adapter and bluetoothd going off and on (a *Local* that the adapter's own switching off brought does not count). **Play** or Connect takes it back |
| BlueZ 5.83+: *Remote*, *Timeout*, *Suspend*, *Unknown* (the device switched off or to standby, out of range, the computer asleep) | a drop: connected again |
| before 5.83, while music plays | a drop: connected again |
| before 5.83, while nothing plays (out of range? the speaker's own timer? the user in GNOME? - they look the same) | tried **once**, after 30 s; if the link that try made is disconnected again while nothing plays (within 5 minutes), that was the user: respected, and **Play** or Connect takes it back. The tab says "BlueZ did not say why" meanwhile. A try that fails (the speaker away) goes on with the usual waits |
| a link the player made goes down within 15 s, three times in a row - for any reason but *Timeout* and *Suspend*: the speaker's power button putting it in standby (and the player's page waking it), a phone taking a speaker that serves one host, another program | the player stops trying (no tug of war); Play or Connect resumes. Also across the adapter and bluetoothd going off and on |
| a link the player made that this computer lets go within 5 s (*Local*: no audio profile came up on it - the sound server not up yet) | a failed try: tried again with the usual waits |
| the device refuses this computer's key (it was reset, or paired with another host), or BlueZ reports an authentication failure | the player stops paging it: "pair it again" (Forget, then Pair); Connect tries once more |
| BlueZ finds no profile this computer can use, five tries in a row | stops: the sound server's Bluetooth support is missing; Play or Connect tries again |
| the adapter switched off, rfkill'd, unplugged | nothing; connected again when the adapter is back on |
| the device removed (forgotten) or unpaired | nothing; connected again when it is back and paired (pairing again also ends a stop of the rows above). **Forget** in the player turns the switch off |
| bluetoothd not running, no system bus | nothing; connected again when BlueZ is back |
| the switch off | nothing at all - no thread wakes, no silent stream, no question to BlueZ |

So before 5.83 a speaker that drops while nothing plays gets one try after 30 s; one that comes
back later is connected by the usual tries. Only a second disconnect right after that try, while
nothing plays, stops them.

### Status, threads, other systems

- The tab shows the state by the switch and in the device's row: *kept connected*,
  *reconnecting: attempt 3 in 8 s*, or *keep connected paused* and why.
- What the player prints (in the background: `~/.cache/axross-amp/detached.log`) notes each change, the address masked (`XX:XX:XX:XX:EE:01`).
- Every D-Bus call runs on a thread of its own; a missing or hanging bus never holds up the
  window, at the start neither (the client starts at once when a device is kept).
- macOS, Windows and Android have no BlueZ and no switch: the system's Bluetooth settings
  connect devices there.

### What it cannot keep awake

Many speakers switch off by a firmware timer the computer does not control; the manual says which.

| The speaker switches off after a while ... | With *Keep connected* |
|---|---|
| without a Bluetooth connection | stays on: the link is kept |
| without an audio stream (A2DP suspended) | stays on while the silent stream is held (the device the output, above) |
| without *sound* - it measures the level, and silence is none (often "auto power off after 15/20/30 minutes without audio" in a manual) | switches off all the same; digital silence cannot keep it on. The maker's app often lets the timer be lengthened or turned off |
| at a fixed time whatever happens | switches off |

- None of this has been measured on real speakers yet (the tests run against a fake BlueZ and a
  fake `pactl`).
- A speaker that switched itself off is connected again when it is switched on or back in range -
  with BlueZ 5.83+ always, before 5.83 as above.
- A speaker whose power button only puts it in standby and that wakes when paged would be woken by
  those tries: three times within seconds, and the player lets it be.
- A speaker or headset on battery runs down sooner with the switch on: that is why it is off by default.
