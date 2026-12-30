**English** | [Deutsch](README-extended_de.md) | [Polski](README-extended_pl.md) | [Español](README-extended_es.md)

# axross-amp - the overview

The short version is the [README](../README.md). This page gives the main points of each area;
every detail is on the page linked at the end of each section.

## Contents

- [Install](#install) - release files, what each system needs
- [Photosensitivity](#photosensitivity)
- [Use](#use) - command line, starting from a terminal, keys, quitting
- [Features](#features) - playback, sound, radio, window, playlist, desktop, Mixer, shared state
- [Graphics](#graphics) - GPU choice, variables, laptops with two GPUs
- [Bluetooth: Keep connected](#bluetooth-keep-connected)
- [Logs and crash reports](#logs-and-crash-reports)
- [Updates](#updates)
- [Build](#build)
- [Status](#status)
- [Tests](#tests)
- [All pages](#all-pages)
- [Licence](#licence)

![The window](window.png)

<sub>How the pictures are made: [Building](BUILDING.md#pictures).</sub>

## Install

- **Releases**: an AppImage and a tar.gz for Linux x86_64, a universal `.dmg` and tar.gz for
  macOS, a zip for Windows x64 - each checked by `SHA256SUMS`.
- **Also**: `cargo install axross-amp` or `brew install c0decave/axross/axross-amp`.
- **Linux** needs glibc 2.34+, ALSA and Vulkan or OpenGL; PulseAudio / PipeWire are spoken natively.
- **macOS and Windows** builds are not signed: on macOS, Privacy & Security → Open Anyway once;
  SmartScreen asks once.

Every file, every library, per system: [Install](INSTALL.md).

## Photosensitivity

> **Photosensitivity warning.** The visualizations move with the music. They
> are calmed at their source and guarded at the output against flashes, red
> flashes and patterns (WCAG 2.3.1 / 2.3.2, ITU-R BT.1702), but the pictures are
> not guaranteed safe for everyone. If you or anyone watching has epilepsy or
> feels unwell, turn the pictures off (⚙ → Off). *Calm* motion is the default;
> *Intense* asks first.

- What is measured and what is not claimed: [Photosensitivity](FLASH_SAFETY.md).
- The flash guard's cost on some faces at 60 frames a second: [Known limitations](LIMITATIONS.md).

## Use

```sh
axross-amp                          # the last playlist
axross-amp ~/Music/album/           # add a folder and play it
axross-amp --foreground song.flac   # stays in the terminal (-F)
axross-amp --lang pl                # Polish (de, en, pl, es)
```

- **From a terminal** it goes to the background (Linux, macOS); a failed start prints the log's
  last lines.
- **One player**: a second start hands its files over; `--new-instance` starts another.
- **Main keys**: Space play / pause, ← / → seek, V next visualization, D show on a display,
  F11 full screen, Ctrl+F filter.
- **Quit**: ⚙ → Quit or Ctrl+Q (⌘Q) on every tab; it asks first while an update is downloading.
- **Language**: German, English, Polish and Spanish. First hit wins: `--lang=xx`, the variable `AXROSS_LANG`,
  *Options › Language*, the system's language, German. The logs stay English.

Every option and key, the log's path, quitting on macOS: [Keys and command line](KEYS.md).

## Features

### Playback and sound

- **Plays** MP3, FLAC, Ogg Vorbis, Opus, AAC / M4A, ALAC, WAV, AIFF, CAF, folders, M3U / PLS
  and internet radio.
- **Gapless**, also chained Ogg; ReplayGain (and Opus R128) with a true-peak limiter.
- **Equalizer** with axross's ten bands and presets; optional crossfade (1 to 12 s), never
  inside an album.
- **Real-time safe** output: no lock, no allocation; files are read seconds ahead.
- **Internet radio**: ICY titles, reconnects, `.pls` / `.m3u` URLs; HLS is not supported.

Formats, limiters, crossfade, devices, radio: [Playback, sound and radio](SOUND.md).

### The window and the playlist

- **Built round the picture**: the cover tints the card and gives the accent (WCAG contrast
  kept); tracks without a cover get one of 100 made in code.
- **69 visualizations** in four groups: [Faces](FACES.md); on a monitor of their own:
  [Show on display](DISPLAY.md).
- **Twelve themes** ([Themes](THEMES.md)) and **ten designs** ([Designs](DESIGNS.md)).
- **Playlist**: shuffle, repeat, filter, sorting, play next, undo, album headers, sleep timer;
  at most 10,000 tracks.
- **Linux desktop**: MPRIS 2 (media keys, sound menu, lock screen).
- **Mixer tab**: the sound server's devices, applications and card profiles through `pactl`.
- **Shared with axross**: playlist, position, volume, visualization and equalizer - each picks
  up where the other left off.

Layout, covers, scripts, playlist, MPRIS, Mixer, shared files:
[The window, playlist, desktop and Mixer](PLAYER.md).

![Nothing to play: the drop zone](empty.png)

## Graphics

- Drawn by the GPU through wgpu.
- **Options › Graphics**: *Auto*, *Power saving*, *High performance*; taken at the next start.
- **Auto** takes the integrated GPU on a machine with a battery, the dedicated one without.
- `WGPU_BACKEND`, `WGPU_ADAPTER_NAME`, `WGPU_POWER_PREF`, `AMP_GPU_SHADERS` decide instead.
- Laptops with two GPUs (Optimus, PRIME) get the dedicated one asked for before graphics start.
- `axross-amp --adapters` lists what it found - paste it into a bug report.

Variables, two-GPU laptops, the Vulkan loader: [Graphics](GRAPHICS.md).

## Bluetooth: Keep connected

- **Bluetooth tab** (Linux, BlueZ): scan, pair, trust, connect, forget; *Use as audio output*.
- **Keep connected** keeps a paired speaker or headset connected and awake; off by default, per device.
- **Reconnects** after a drop (1 s, 2 s, 4 s ... at most 60 s apart).
- **Respects a disconnect** made by the user here or elsewhere; BlueZ 5.83+ says which it was.
- **Cannot keep awake** a speaker whose firmware switches off on silence.

What it does, when it lets the device be, the cost: [Bluetooth](BLUETOOTH.md).

![The Bluetooth tab](bluetooth.png)

## Logs and crash reports

- **Log**: `axross-amp.log` in `~/.local/state/axross-amp/logs/` (macOS `~/Library/Logs/axross-amp/`,
  Windows `%LOCALAPPDATA%\axross-amp\logs\`); `--debug` writes more, also to the terminal.
- **crash.log** beside it: every start, every panic with its stack.
- **A hang**: `kill -USR1 <pid>` writes every thread there and the player goes on (Windows: a
  named event); the window's watchdog writes one dump by itself after 5 s without an answer.
- Private (0600), no file contents or typed text; attach `crash.log` to a bug report.

Paths, the dump, the watchdog, reading a stack: [Logs and crash reports](LOGS.md).

## Updates

*Options › Check for updates…* asks GitHub for the latest release and, when it is newer, offers
*Download and install*.

- **Asks first**: nothing goes to GitHub before you answer *Always*, *Yes* or *No*.
- **Four settings**: Ask first (the default), Off, Say when one is out, Download and install by themselves.
- **Looks** at the start and once a day where you allowed it; never on an offline or metered network.
- **Checked** before anything is replaced: GitHub's hosts only, a signed `SHA256SUMS`
  (Ed25519, a pinned key), size and SHA-256, a `--self-test` run.
- **Safe to undo**: the old program is kept until the new one has run for a minute; a failed
  start puts it back.
- `AXROSS_AMP_NO_UPDATE_CHECK=1` keeps the background checks off.

Every check and step: [Updates](UPDATES.md). How a release is signed: [Releasing](RELEASING.md).

## Build

```sh
cargo build --release               # target/release/axross-amp
cargo test
```

- **Linux** needs `libasound2-dev` and CMake (for libopus).
- The window test needs a Vulkan device; Mesa's lavapipe works without a GPU.

Desktop entry, icons, pictures: [Building and testing](BUILDING.md).

## Status

The Rust rewrite of the Python `axross-amp` (written out of [axross](https://github.com/c0decave/axross)
by `scripts/export_standalone.py amp`).

- **Kept**: the Python version's three tabs and its player's features, but for those named below.
- **Added**: gapless playback, ReplayGain, MPRIS, ICY titles and reconnecting radios, a playlist
  filter and sorting, background reading of titles and lengths, track details.
- **Only in axross's Bluetooth panel**: the map of devices by distance, the presence log, HCI
  capture streams, GATT details, connection tests, driving a USB stick directly (Bumble).
- **Left out on purpose**:
  - playback speed and A-B loops, lyrics and scrobbling (none in axross either);
  - a visualization in a window of its own (full screen and the large view cover it);
  - axross's check that the sound card plays at its speed; its session's theme and language;
  - tracks dropped from axross's remote panes.
- **macOS and Windows**: the Bluetooth tab points to the system's settings (BlueZ is Linux's), no
  MPRIS (media keys would need the platform's own APIs); the Mixer tab needs `pactl` (Linux, or
  a PulseAudio elsewhere).
- **Known limits** (cpal's PulseAudio back end, HLS radio, software renderers, the beat and the
  low notes): [Known limitations](LIMITATIONS.md#known-limits).

## Tests

- `cargo test` runs everywhere: the window headless, the engine sample by sample, MPRIS on a
  private `dbus-daemon`.
- Faces, shaders and loudness meters are measured against known signals (EBU Tech 3341 / 3342).
- Mixer, Bluetooth and the shared state run against axross's fakes and Python when given.

What each area checks, what is not covered: [Building and testing](BUILDING.md#tests).

## All pages

| Page | What is in it |
|---|---|
| [Install](INSTALL.md) | release files, per-system needs, signing |
| [Keys and command line](KEYS.md) | options, terminal start, every key, quitting |
| [Playback, sound and radio](SOUND.md) | formats, gapless, ReplayGain, limiters, crossfade, radio |
| [The window, playlist, desktop and Mixer](PLAYER.md) | layout, covers, playlist, MPRIS, Mixer, shared files |
| [Faces](FACES.md) · [Designs](DESIGNS.md) · [Themes](THEMES.md) | visualizations, layouts, colours |
| [Show on display](DISPLAY.md) | the pictures on another monitor |
| [Graphics](GRAPHICS.md) | GPU choice, variables, two-GPU laptops |
| [Bluetooth](BLUETOOTH.md) | the tab, Keep connected |
| [Logs and crash reports](LOGS.md) | log files, crash.log, thread dumps, the watchdog |
| [Updates](UPDATES.md) | the updater's settings, checks and steps |
| [Building and testing](BUILDING.md) | build, desktop entry, tests, pictures |
| [Photosensitivity](FLASH_SAFETY.md) | the flash guard, what is measured |
| [Known limitations](LIMITATIONS.md) | what is not done or not measured |
| [Releasing](RELEASING.md) | how a release is built and signed |
| [Changelog](../CHANGELOG.md) | every version |

## Licence

Apache-2.0, as axross.
