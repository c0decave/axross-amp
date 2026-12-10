# axross-amp - everything in detail

The short version is the [README](../README.md). Long topics have a page of
their own: [Faces](FACES.md), [Designs](DESIGNS.md), [Themes](THEMES.md),
[Show on display](DISPLAY.md), [Photosensitivity](FLASH_SAFETY.md),
[Known limitations](LIMITATIONS.md), [Releasing](RELEASING.md),
[Changelog](../CHANGELOG.md).

## Contents

- [Install](#install)
- [Photosensitivity](#photosensitivity)
- [Use](#use) - command line, starting from a terminal, keys
- [Features](#features) - playback, sound, radio, window, playlist, desktop, mixer, Bluetooth, shared state
- [Graphics](#graphics) - GPU choice, variables, laptops with two GPUs
- [Bluetooth: Keep connected](#bluetooth-keep-connected)
- [Updates](#updates)
- [Build](#build)
- [Status](#status)
- [Tests](#tests)
- [Licence](#licence)

![The window](window.png)

<sub>The track in the picture is a demo synthesized for it ([`make_demo.py`](make_demo.py)); the
picture is made by `AMP_DEMO_TRACK=… cargo test --test ui -- --ignored`. How the other
pictures are made: [Faces](FACES.md#the-face-sheets), [Themes](THEMES.md), [Designs](DESIGNS.md).</sub>

## Install

Each [release](https://github.com/c0decave/axross-amp/releases) has the files
below and their `SHA256SUMS` (check with `sha256sum -c SHA256SUMS --ignore-missing`).

| System | File | Install |
|---|---|---|
| Linux x86_64 | `axross-amp-VERSION-x86_64.AppImage` | `chmod +x` it and run it; its licences are inside, in `usr/share/doc/axross-amp` |
| Linux x86_64 | `axross-amp-VERSION-linux-x86_64.tar.gz` | the binary, `axross-amp.desktop` and `axross-amp.svg`: into `~/.local/bin`, `~/.local/share/applications`, `~/.local/share/icons/hicolor/scalable/apps` (as under [Build](#build)) |
| macOS (Apple silicon and Intel) | `axross-amp-VERSION-macos-universal.dmg` | drag `axross-amp.app` to Applications |
| macOS | `axross-amp-VERSION-macos-universal.tar.gz` | the binary |
| Windows x64 | `axross-amp-VERSION-windows-x64.zip` | `axross-amp.exe`, a GUI program (no console window) |
| any | `cargo install axross-amp` or `brew install c0decave/axross/axross-amp` | from source: see [Build](#build) for what it needs |
| from source | see [Build](#build) | a recent stable Rust; releases are built with the current one |

- **Every archive** unpacks into a folder of its own, `axross-amp-VERSION-...`: the program,
  `LICENSE` (Apache-2.0), `THIRD_PARTY_LICENSES.md` (every crate it is built from, egui's
  fonts too - made from Cargo.lock for that platform) and `README.md`.
- **Linux needs** glibc 2.34 or later (built in AlmaLinux 9; runs on AlmaLinux / RHEL 9, Ubuntu
  22.04, Debian 12 and later - the release checks it), ALSA's `libasound.so.2`, Vulkan or OpenGL (without a
  GPU, Mesa's software drivers) and libxkbcommon - under X11 also libxkbcommon-x11
  (Debian / Ubuntu: `libxkbcommon-x11-0`). PulseAudio / PipeWire is spoken natively. Where
  a library is missing the program says which and exits.
- **macOS**: not signed or notarised. The first time macOS refuses it: System Settings →
  Privacy & Security → Open Anyway (macOS 15 and later), or `xattr -d com.apple.quarantine`
  on it once.
- **Windows**: not signed, SmartScreen asks once.
- **For the updater** (from 0.15.0): each release also carries the program alone
  (`axross-amp-VERSION-linux-x86_64`, `-macos-universal`, `-windows-x64.exe`) and
  `SHA256SUMS.sig`, the signature of `SHA256SUMS` - see [Updates](#updates).
- The Python program this one replaces is on the `python` branch.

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
axross-amp list.m3u song.flac       # playlists and files
axross-amp https://example.org/radio.mp3
axross-amp --foreground song.flac   # stays in the terminal (-F)
axross-amp --new-instance           # a second player (normally a second start hands its files over)
axross-amp --adapters               # every graphics adapter and the one the window would use
axross-amp --version                # its version; --help (-h) the options and keys
```

(`--self-test` and `--after-update` are the updater's own.)

### Started from a terminal

- **Linux, macOS**: the player goes to the background. The prompt comes back at once and the
  player goes on after the terminal is closed (a session of its own, no hang-up).
- **Log**: `~/.cache/axross-amp/axross-amp.log`, on macOS `~/Library/Caches/axross-amp/axross-amp.log`.
- **A start that fails** (no display, say) is not lost: the terminal waits up to two seconds for
  the window. Ended without it: the log's last lines are printed and the exit status is 1. Still
  starting after two seconds: it goes on in the background, the terminal says so ("starting in
  the background", with the log's path) and the exit status is 0 - whether it came up is in the log.
- `--foreground` (`-F`) keeps it in the terminal; `--help` and `--version` never go.
- From a desktop entry or a file manager (no terminal) it simply runs; the AppImage started from a
  terminal goes to the background as the binary does (from a file manager it simply runs).
- A second start that hands its files to the player already running starts nothing.
- **Windows**: a GUI program, no console window. From cmd or PowerShell the prompt comes back at
  once; `--help`, `--version` and a start that fails write to that terminal.

### Keys

On the Player tab, not while typing in a field:

| Key | |
|---|---|
| Space | play / pause |
| ← / → | seek 5 s (Shift: 30 s); Ctrl: previous / next track |
| J / L | back / forward 15 s (as the −15 s and +15 s buttons beside play) |
| D | the pictures on the display last chosen, or back here |
| ↑ / ↓, + / − | volume |
| Home | the track's start |
| M, N, P | mute, next, previous |
| V, Shift+V, F11 | the next / the previous visualization; full screen (Escape leaves) |
| Ctrl+F | the playlist's filter |
| Ctrl+↑ / ↓, Alt+↑ / ↓ | choose a track in the playlist; move it |
| Enter, Delete | play the chosen track; remove it |
| Ctrl+Z | undo the playlist's last change |

On every tab, also while typing (⌘ instead of Ctrl on macOS):

| Key | |
|---|---|
| Ctrl+Q | quit - as ⚙ → Quit and the window's close button; asked first while an update is being downloaded or its start watched. Exactly Ctrl+Q (⌘Q): with Shift or Alt it is nothing |

- **A focused control keeps its own keys**: with the volume (slider, the rack's knob, the
  terminal's bar) or the position focused, the arrows move it alone; Space and Enter press
  the focused button.
- **The mouse wheel** seeks over the position and sets the volume over its slider.
- **The ±15 s buttons** (tooltips name J and L): never before 0:00; past a track's end on to
  the next (the last one stops); paused stays paused, the next track waiting paused; the time
  and slider move at once; greyed where there is nothing to wind (no track, a radio stream).
- **MPRIS's Seek** does the same for the desktop's buttons, two quick ones adding up; its
  Next and Previous leave a paused player paused, as MPRIS asks.

![The row of buttons](transport.png)

### Quit

⚙ → Quit (also in the picture's right-click menu), *Quit* at the right end of the Mixer and
Bluetooth tabs' row, or Ctrl+Q / ⌘Q on every tab.

- The window closes as by its close button: the sound and the card a display view took are
  put back, the state is kept.
- While an update asked for in the Updates window is downloading, or its new version's start
  is watched after *Restart now*, it asks first (*Keep waiting* / *Quit now*) - so do the close
  button and MPRIS's Quit then; an update that ends while the question is open lets the quit go on.
- **macOS**: the window has no app menu (winit's default one took ⌘Q past the question); ⌘Q asks
  as Ctrl+Q does. Gone with that menu: the program's name in the menu bar and its About,
  Services, Hide (⌘H), Hide Others (⌥⌘H), Show All and Quit (there was no Edit or Window menu:
  copy and paste are as they were). The Dock's Quit and logging out end the player without
  asking, the state kept all the same.

## Features

### Playback

- **Formats**: MP3, FLAC, Ogg Vorbis, Opus, AAC / M4A, ALAC, WAV, AIFF, CAF; MP4 / MKV
  containers; folders, M3U / PLS playlists, **internet radio** by its http(s) URL.
- **Decoding** by [symphonia](https://github.com/pdeljanov/Symphonia) (Opus by libopus, built
  in); output through [cpal](https://github.com/RustAudio/cpal): PulseAudio / PipeWire or ALSA
  on Linux, CoreAudio on macOS, WASAPI on Windows.
- **Gapless**: the next track is opened before the current one ends and decoded into the same
  buffer. AAC / ALAC in MP4 are trimmed by their edit list (encoder delay and padding). A seek
  to the start lands where playing from the start does (an MP3's encoder delay, an Opus
  file's pre-skip dropped).
- **Chained Ogg** (Vorbis, Opus, FLAC; a new link at each song, as Icecast sends it): every
  link plays with its own decoder and rate; an Ogg radio says each song's title; a chained
  file's length is that of all its links and a seek goes into the right link.
- **MP3 without a Xing header** (VBR): its frames are counted, its length is theirs, a seek goes
  to its frame.
- **Damaged files**: a sample that is no number (NaN, infinite) is silence; damage in the middle
  of a file ends the track there.

### Sound

- **Resampling** to the output's rate by a band-limited (windowed-sinc) resampler; 5.1 / 7.1
  downmixed as ITU-R BS.775 has it.
- **ReplayGain**: track or album gain, pre-amp, held below the peak, a gain of its own for
  untagged tracks; Opus R128 gains too. Each track keeps its own ReplayGain in a crossfade.
- **Equalizer**: ten bands with axross's presets and curve (gains interpolated over the log of
  the frequency, flat beyond the outer bands) - within half a decibel of axross's for its
  presets, by shelves and peaks fitted to it, without axross's latency and with no level taken
  off (the output's limiter holds a boost's peaks). The volume curve is axross's.
- **No clicks**: pause, seek, stop, a new track and a dropout's edge fade.
- **Bit for bit at unity gain**: a master peaking just under full scale is not bent.
- **Track limiter**: a track ReplayGain makes louder goes through a look-ahead true-peak
  limiter (-1 dBTP, 4 ms ahead, its gain eased in and out) instead of clipping.
- **Output limiter**, always in the path (4 ms later, bit for bit where it holds nothing back):
  - holds the peaks at -0.3 dBTP wherever the sound may go over full scale - a resampled track,
    two tracks summed in a crossfade, the equalizer raising a band;
  - finds peaks between samples 8x oversampled (a 64-tap windowed sinc; it reads clipped, bright
    masters right where BS.1770's 4x filter reads them up to 0.8 dB low);
  - aims 0.5 dB under its ceiling, holds from 0.3 s before a crossfade; where it holds nothing it
    neither looks nor scans - its cost is a copy.
- **Crossfade** (optional, 1 to 12 s, off by default):
  - its law follows how alike the two tracks are: equal power for unrelated tracks, equal
    amplitude for alike ones (the level stays);
  - never inside an album, which stays gapless: tagged, the album (and album artist) decides;
    untagged, two files of one folder numbered one after the other ("01 ...", "02 ..." or track
    numbers) are an album's; a flat folder of unrelated files fades;
  - the meters count the new track from the fade's middle;
  - masters that go 3-4 dB over full scale between samples are held at the ceiling in a fade at
    ~3 dB of level there (outside the fade they play bit for bit).
- **Fade-in** (optional): a track chosen while another plays fades in over it for a second.
- **Real-time safe**: the output callback takes no lock and allocates nothing (a lock-free ring;
  a test counts its allocations through a real device). Files are read and decoded seconds
  ahead on threads of their own: a slow disk or stalled network share is no dropout.
- **Latency**: a small output buffer is asked for (1024 frames); the position and the pictures
  follow what the speakers play, not what was decoded.
- **Devices**: an output that goes away (a headset switched off) is opened again; a chosen one
  that is not there gives way to the default; without any, nothing pretends to play and the
  window offers Retry.

### Internet radio

- Shows what the station plays now (ICY `StreamTitle`), its name and genre.
- A radio that breaks off is connected again; old SHOUTcast servers (`ICY 200 OK`) play.
- A `.pls` / `.m3u` URL from a radio directory is resolved (only its http(s) entries).
- The network is read on threads of its own: a stalled server holds up nothing (a read gives up
  after 20 s; a stream let go closes its connection at once).
- HLS (`.m3u8` with segments) is not supported and says so.

### The window

- **Layout round the picture**: what plays on a card tinted with the cover's colour (title,
  artist, album in a type scale of their own; the window's accent comes from the cover, kept
  readable), the picture as large as a short playlist leaves room for, and below it the
  playlist (two lines a track, the playing one with its cover and moving bars) or the
  equalizer (a dB scale, each band filled from its 0 dB line).
- **Long titles** move within their line so all of it is read - waiting at start and end, by the
  clock (paused too), held under the pointer, the whole in the tooltip; each design its own
  way, nothing moves in reduced motion ([Designs](DESIGNS.md)).
- **Cover**: 120 to 200 px as the window allows (wider than 900 points, a hero of up to 320 px on
  a soft shadow, what comes next beside it). Kept up to 1024 px, scaled to the shown size on a
  thread of its own by a Lanczos filter and cropped square (egui makes no mipmaps).
- **The "Cover" face** makes the cover the picture, glowing with the bass (without a cover, a
  record in the scheme's colours).
- **Colours from the cover**: not its colours mixed but a ramp designed in OKLCH round its main
  hue (and its second), lightness rising evenly, a floor of chroma; the pictures are dithered.
- **Tracks without a cover** get one of 100 made in code (src/covers.rs; eleven families -
  gradient meshes, synthwave, Bauhaus, watercolour, waves, night skies, mosaics, op-art,
  botanical, records, landscapes): the same for a track every time, one for an album.
  Options › *Covers for tracks without one* turns them off.
- **Nothing to play**: a drop zone with Open files, Open folder, Add a URL and the keys.
- Paused, the picture stands still; changing faces fades one into the next.
- **Width**: wider than 1240 points the player is a centred column 1180 wide (Zen: 720).
- **Contrast**: text on the cover's colour (the chosen row, the buttons) is light or dark,
  whichever reads at 4.5 : 1 or more (WCAG 1.4.3) - tested over 144 cover hues; the cover's
  colour is lifted until it does against the ground and the cards.
- **Titles in other scripts**: Chinese, Japanese, Korean, Arabic, Hebrew, Thai and Devanagari are
  written with the system's fonts (found in the background, each file checked before use);
  right-to-left titles read from the right. `AXROSS_AMP_FONTS` names further font files or
  folders (separated as `PATH` is), asked first.
- **Visualizations**: 69 in four groups - *Classic* (all eighteen of axross's), *Analysis*,
  *Generative*, *Spectral*: [Faces](FACES.md).
- **Show on display** (⚙ → Show on display, or D): the pictures on a monitor of their own,
  the sound with them: [Show on display](DISPLAY.md).
- **Themes** (⚙ → Theme), twelve: [Themes](THEMES.md). **Designs** (⚙ → Design), ten: [Designs](DESIGNS.md).

![Nothing to play: the drop zone](empty.png)

### Playlist

- Shuffle (Previous goes back the way it came), repeat (all / one), a filter (Ctrl+F).
- Sorting: title, artist, album with its discs and track numbers, file name, folder, length,
  reversed; names in natural order.
- Several rows at once (Ctrl- / Shift-click) to remove or drag; reordering by keys.
- **Play next** from a row's menu (queued rows are marked); **undo** (Ctrl+Z) of a removal,
  clearing, sorting or reordering.
- Drag and drop of files and folders from the desktop (walked in the background; a file already
  in the list is not added twice). A file name in bytes that are no UTF-8 (Latin-1 on an old
  disk, from the command line too) is kept as it is.
- Saving as M3U8.
- Titles, lengths, artists and albums are read in the background; a track that cannot be played
  is marked red with why; a track's details (tags, format, ReplayGain) in a window of their own.
- Two or more tracks of one album in a row (one folder) come under a header with the album's
  cover, artist ("Various artists" where they differ), tracks and length.
- At most 10,000 tracks - axross's player reads no more.
- **Sleep timer**: 15 to 90 minutes with a fade, or at the end of the track.

### The desktop (Linux)

- **MPRIS 2** on the session bus: media keys, a headset's buttons, the desktop's sound menu and
  lock screen show and control it, also while the window is minimised.
- **One player**: a second start hands its files over (over the session D-Bus);
  `--new-instance` starts another.
- A desktop entry and an icon are in `packaging/`. The window title says what plays; the window
  opens as large as it was left.

### Mixer (Mixer tab)

- This player's output device, volume, mute and equalizer.
- The sound server's outputs and inputs (volume, balance kept, mute, port, default), the
  applications playing and recording (volume, mute, which device) and the cards' profiles (a
  Bluetooth headset: A2DP or headset).
- Through `pactl` of PulseAudio or PipeWire, live as they change elsewhere; volumes follow a
  slider while it is dragged.
- Cards in sections (this player, outputs, inputs, applications, sound cards; two columns in a
  wide window), the player's card and the default device in the cover's accent.

![The Mixer tab](mixer.png)

### Bluetooth (Bluetooth tab, Linux)

- The adapter (power, scan for Classic and / or BLE devices) and the devices with kind, battery,
  signal and state, grouped as connected, paired and nearby.
- Pair, Trust, Connect, Disconnect, Forget - through BlueZ on the system D-Bus
  ([zbus](https://github.com/dbus2/zbus)). A double click connects (pairs first where needed).
- A pairing that asks (confirm a passkey, type a PIN) asks in a dialog; nothing is accepted
  without an answer.
- **Use as audio output** connects a speaker or headset and makes it this player's output.
- **Keep connected** keeps a paired speaker or headset connected and awake:
  [Bluetooth: Keep connected](#bluetooth-keep-connected).

![The Bluetooth tab](bluetooth.png)

### State shared with axross

- The playlist, the track and its position, the volume and the visualization
  (`~/.config/axross/media_player.json`) and axross's one equalizer (`~/.config/axross/audio.json`):
  the player inside axross and this program pick up where the other left off.
- Keys and values a program does not know are kept, in both programs.
- Only this program's settings (window size, ReplayGain, crossfade, the cover's colours, face
  options, output device, a face axross has not - the shared file then names the nearest of
  axross's 18) are in `~/.config/axross/axross-amp.json`.
- Files are written on a thread of their own, merged with what axross's player wrote meanwhile:
  its playlist is not undone by a volume change, a track's tags read or the next track here (the
  list is compared by its paths; the track playing here stays current in axross's list), and
  opening Options rewrites none of axross's values.

## Graphics

The window is drawn by the GPU through wgpu.

- **Options › Graphics**: *Auto*, *Power saving*, *High performance*; it names the adapter in use.
  The choice is taken at the next start.
- **Auto** with an integrated and a dedicated GPU: the integrated one on a machine with a battery
  (a player sits on one for hours), the dedicated one without (Linux and Windows say which it
  is; elsewhere the integrated one).
- A software adapter (llvmpipe, WARP) only where there is no GPU.
- *Power saving* on a desktop draws the shader faces slower on a 4K monitor than the dedicated
  card would.

The environment decides instead of the setting; a start whose graphics cannot be set up names
these variables:

| Variable | What it does |
|---|---|
| `WGPU_BACKEND` | the backends asked at all: `vulkan`, `gl`, `metal`, `dx12` (several with commas) |
| `WGPU_ADAPTER_NAME` | the adapter whose name holds this (any case), e.g. `WGPU_ADAPTER_NAME=nvidia` |
| `WGPU_POWER_PREF` | `low` (the integrated GPU) or `high` (the dedicated one) |
| `AMP_GPU_SHADERS` | `1` / `0`: the shader faces by the GPU's shaders or drawn by the CPU, whatever was measured at the start |

### A laptop with two GPUs (Linux: Optimus, PRIME)

The integrated GPU draws the desktop and an OpenGL program sees only it (with no Vulkan loader,
wgpu draws with OpenGL). Where the setting wants the dedicated GPU (High performance, or Auto
without a battery), the player asks for it before any graphics start (src/offload.rs):

- it reads `/sys/class/drm`: each GPU's vendor, which one drew the boot screen, its driver (an
  AMD APU and an AMD card told apart by their memory);
- NVIDIA's own driver: `__NV_PRIME_RENDER_OFFLOAD=1`, `__GLX_VENDOR_LIBRARY_NAME=nvidia`,
  `__VK_LAYER_NV_optimus=NVIDIA_only` (and NVIDIA's EGL vendor file);
- a Mesa driver (nouveau, amdgpu, radeon): `DRI_PRIME=1`;
- variables you set yourself are left as they are;
- a window the dedicated GPU cannot give is made again at once on the integrated one (from a
  terminal, by the copy in the background too).

Options › Graphics says what was done. `axross-amp --adapters` lists every adapter by API, the
one the window would draw with and the note - paste it into a bug report. Installing the Vulkan
loader (Debian / Ubuntu: `libvulkan1`, Fedora: `vulkan-loader`, Arch: `vulkan-icd-loader`) lets
wgpu see both GPUs by Vulkan.

## Bluetooth: Keep connected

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
- **Connects it again after a drop**: after 1 s, 2 s, 4 s, 8 s ... at most 60 s apart (each wait
  shortened by up to a quarter at random), for as long as the switch is on; once a link has
  held 30 s the waits start from 1 s again. Which disconnects count as drops depends on the
  BlueZ version (below).
- **Follows BlueZ's signals** (the device's `Connected`, the adapter's `Powered`, devices added
  and removed, bluetoothd starting and ending) and asks BlueZ once a minute in case a signal
  was lost (a signal that came meanwhile wins).
- **Keeps it awake**: while it is connected and is the output the player plays to (the default
  output when the player's output is the default and the device is the sound server's default,
  or the device chosen with *Use as audio output*), the player's output stream stays open when
  paused or stopped and plays digital silence, instead of being let go after 5 s. A sound
  server (PipeWire, PulseAudio) suspends an output only when no stream plays to it.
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
- The log (`~/.cache/axross-amp/axross-amp.log`) notes each change, the address masked (`XX:XX:XX:XX:EE:01`).
- Every D-Bus call runs on a thread of its own; a missing or hanging bus never holds up the
  window, at the start neither (the client starts at once when a device is kept).
- macOS, Windows and Android have no BlueZ and no switch: the system's Bluetooth settings
  connect devices there.

### What it cannot keep awake

Many speakers switch off by a firmware timer the computer does not control; the manual says which:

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

## Updates

*Options › Check for updates…* asks GitHub for the latest release and, when it is newer, offers
*Download and install*.

**When it looks**: at the start and once a day, on a thread of its own - never on a network the
system says is offline or metered (NetworkManager on Linux), never blocking the window or what
plays; while minimised too, the day counted by the wall clock.

**What it does then** (Options and the Updates window; kept in `axross-amp.json`):

| Setting | |
|---|---|
| **Off** | nothing goes to the network unless asked |
| **Say when one is out** | a word in the status line |
| **Download and install by themselves** | fetched, signature and checksum checked, the new program run once (`--self-test`) and put in place, exactly as by hand; never restarts the player |

- A new installation says when one is out. A player updated from 0.15 keeps 0.15's choice: off
  unless *Check for updates at start* was ticked, then *Say when one is out*. A player before
  0.15.0 is updated by hand once.
- `AXROSS_AMP_NO_UPDATE_CHECK=1` keeps the background checks off whatever the setting says.
- The window is calm: a bar that fills, no spinner, nothing blinking.

**What is replaced**: the release's file for this program - the Linux binary, the AppImage (the
file itself), the program inside `axross-amp.app` on macOS, the Windows `.exe`. A build from the
source tree or from `cargo install` is not replaced (the window says how to update it).

**Checks before anything is replaced**:

- every request and redirect goes over https to GitHub's hosts only (`api.github.com`,
  `github.com`, `release-assets.githubusercontent.com`, `objects.githubusercontent.com`), each
  answer bounded in size;
- the release is strictly newer than the running program;
- `SHA256SUMS.sig` is a valid Ed25519 signature of `SHA256SUMS` by the release key pinned in the
  program (no signature, another key: refused, before the program is fetched);
- the file has its entry in the signed `SHA256SUMS`, the size the release states (at most
  512 MiB) and that SHA-256;
- the new file is run once (`--self-test`: it must start here and say its version - a release
  that cannot run on this system, a library missing, never replaces this one).

**Putting it in place**:

- One rename; the old program stays as `axross-amp.previous` (Windows: `axross-amp.exe.previous`)
  until the new one has run for a minute - to be put back by hand should it fail later.
- It takes effect at the next start; *Restart now* starts it at once and watches its start:
  should it end before its window is up, the old one is put back and this one goes on, saying so.
- Its first start is watched wherever it comes: one that never draws its window is replaced by the
  program before it at the next start. A release whose self-test failed, or that was put back
  so, is noted (`axross-amp.refused` beside the program) and never put in place by itself again
  (it can still be installed by hand).
- The restarted program waits for the player's name on the session bus and takes it when the old
  one ends (a file opened from the file manager then goes to it).
- A second player (`--new-instance`) whose program another one updated neither checks nor
  downloads again: it says to restart it. Two players never both put a program in place.
- What a cut-off download (window closed, a crash) left beside the program is removed at the next start.
- A folder that cannot be written (a system-wide installation, an app in a system folder): the
  release is not fetched by itself - the player says it is out and why; fetched by hand, the
  checked file is left in `~/.cache/axross-amp/update/` and the window says where.

How a release is signed: [RELEASING.md](RELEASING.md).

## Build

```sh
cargo build --release               # target/release/axross-amp
cargo test                          # the window test renders it (needs a Vulkan device;
                                    # Mesa's lavapipe works without a GPU)
```

- **Linux** needs the ALSA headers (`libasound2-dev`); libopus is built from its sources, which needs CMake.
- **Desktop menu and "Open with"** (Linux):

  ```sh
  install -Dm755 target/release/axross-amp ~/.local/bin/axross-amp
  install -Dm644 packaging/axross-amp.desktop ~/.local/share/applications/axross-amp.desktop
  install -Dm644 packaging/axross-amp.svg ~/.local/share/icons/hicolor/scalable/apps/axross-amp.svg
  update-desktop-database ~/.local/share/applications   # (where it is installed)
  ```

## Status

The Rust rewrite of the Python `axross-amp` (written out of [axross](https://github.com/c0decave/axross)
by `scripts/export_standalone.py amp`).

- **Kept**: the Python version's three tabs and its player's features, but for those named below.
- **Added**: gapless playback, ReplayGain, MPRIS, ICY titles and reconnecting radios, a playlist
  filter and sorting, background reading of titles and lengths, track details.
- **Only in axross's Bluetooth panel**: the map of devices by distance, the presence log, HCI
  capture streams, GATT details, connection tests, driving a USB stick directly (Bumble).
- **Left out on purpose**: playback speed and A-B loops, lyrics and scrobbling (none in axross
  either); a visualization in a window of its own (full screen and the large view cover it);
  axross's check that the sound card plays at its speed; its session's theme and language;
  tracks dropped from axross's remote panes.
- **macOS and Windows**: the Bluetooth tab points to the system's settings (BlueZ is Linux's), no
  MPRIS (media keys would need the platform's own APIs); the Mixer tab needs `pactl` (Linux, or
  a PulseAudio elsewhere).
- **Known limits** (cpal's PulseAudio back end, HLS radio, software renderers, the beat and the
  low notes): [Known limitations](LIMITATIONS.md#known-limits).

## Tests

`cargo test` runs everywhere.

| Area | How it is tested |
|---|---|
| Window | driven headless (egui_kittest, wgpu - Mesa's lavapipe works without a GPU); `tests/states.rs` renders each state (also 420 x 420) |
| Engine | the sound taken sample by sample: gapless joins, streams from local HTTP servers that stall, break off, carry ICY titles |
| Formats | with `AMP_CORPUS` (a folder made by `make.py` with PyAV) every format is played through ALSA's file plugin and measured |
| Mixer, Bluetooth | against axross's fakes when given - `AMP_FAKE_PACTL=axross/tests/fake_pactl.py`, `AMP_FAKE_BLUEZ=axross/tests/fake_bluez.py` (on a private `dbus-daemon`) and `AMP_PYTHON` (a Python with jeepney); without them they pass, saying so |
| MPRIS | on a private `dbus-daemon` of its own |
| Faces | each rendered from a known signal and measured (how much it draws, in how many colours, how much it moves); the cost of a frame at 620 x 300, 1920 x 1080 and 3840 x 2160; the allocations of a frame counted |
| Shaders | the CPU's drawing against the GPU's by SSIM in each colour channel and by ΔE at the same moment |
| Analysis | known signals (a 1 kHz sine at -18 dBFS reads -18 LUFS, mono correlates +1 and inverted -1, a C major chord lights C, E and G, clicks at 128 BPM are 128 BPM, an intersample peak is found); EBU Tech 3341 cases 1-5, 9-11, 15-18 and Tech 3342 cases 1-4 synthesised |
| End to end | the same integrated loudness shown, hidden, with the picture off and at 3 fps; the meters starting a new track at its first sound; a chord progression's key and a melody's notes |
| Sound | a hot master bit for bit at unity gain; the limiter's true peak (measured at 8x: a dense master resampled, two hot masters crossfaded); a crossfade, a fade when changing track, an album gapless with a crossfade set (also untagged rips of one folder) |
| Real window | Xvfb, `tests/real_window.rs` (also 1200 x 980): the frame rate stays under its cap, on a software renderer the player takes under a core (`--release`), at rest under 5 % |
| axross compatibility | `tests/python_compat.rs` has axross's own Python read and write the shared state file (`AMP_AXROSS`, `AMP_PYTHON`; it says loudly when it could not); [`axross_faces.py`](axross_faces.py) renders axross's own faces (offscreen Qt) for the comparison sheet |

Not covered: EBU 3341's case 6 (5.0 - the meter measures the stereo downmix that is played), 7,
8, 19-23 and 3342's 5 and 6 (EBU's own recordings, not derivable); 12-14 (their signals could not
be checked against the specification here: not claimed).

## Licence

Apache-2.0, as axross.
