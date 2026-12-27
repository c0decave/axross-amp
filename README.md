**English** | [Deutsch](README_de.md) | [Polski](README_pl.md) | [Español](README_es.md)

# axross-amp

axross's Media Player as a program of its own, written in Rust: gapless
playback, a ten-band equalizer, 69 visualizations and internet radio, with the
system mixer and Bluetooth built in. Linux, macOS and Windows.

![The window](docs/window.png)

<table>
  <tr>
    <td><img src="docs/designs.png" alt="The ten designs"></td>
    <td><img src="docs/themes.png" alt="The twelve themes"></td>
    <td><img src="docs/faces-classic.png" alt="The classic faces"></td>
    <td><img src="docs/faces-generative.png" alt="The generative faces"></td>
  </tr>
  <tr>
    <td><img src="docs/faces-analysis.png" alt="The analysis faces"></td>
    <td><img src="docs/faces-spectral.png" alt="The spectral faces"></td>
    <td><img src="docs/mixer.png" alt="The Mixer tab"></td>
    <td><img src="docs/bluetooth.png" alt="The Bluetooth tab"></td>
  </tr>
</table>

## Languages

The window, `--help` and the command line speak German, English, Polish and Spanish: the system's
language where it is one of them, else German; `--lang de|en|pl|es`, the variable `AXROSS_LANG` and
*Options › Language* choose another (a change applies at once). Track titles, artists, file names, tags,
stream metadata and device names are shown as they are. This README is also in
[Deutsch](README_de.md), [Polski](README_pl.md) and [Español](README_es.md).

<table>
  <tr>
    <td><img src="docs/screenshots/window-de.png" alt="The window in German"></td>
    <td><img src="docs/screenshots/window-pl.png" alt="The window in Polish"></td>
    <td><img src="docs/screenshots/window-es.png" alt="The window in Spanish"></td>
  </tr>
</table>

## Why axross-amp

- **Plays almost anything** - MP3, FLAC, Ogg Vorbis, Opus, AAC / M4A, ALAC, WAV, AIFF, CAF, folders, M3U / PLS and internet radio
- **Truly gapless** - not a sample of silence between an album's tracks; an optional crossfade that never cuts into an album
- **Bit for bit at unity gain** - ReplayGain, a ten-band equalizer, true-peak limiters, a band-limited resampler
- **69 visualizations** - all eighteen of axross's classic faces, eight analysis tools, 34 generative ones, nine spectra and scopes
- **Guarded against flashes** - every face measured by WCAG 2.3.1 / 2.3.2 and ITU-R BT.1702, a flash guard at the output
- **Ten designs, twelve themes** - Modern to Cassette deck and Terminal; contrast tested to WCAG AA (AAA in High contrast)
- **Show on display** - the pictures full screen on a TV or projector, the sound moved to its HDMI or DisplayPort output
- **Mixer and Bluetooth built in** - the sound server's devices and apps, pairing, and *Keep connected* for a speaker
- **At home on the desktop** - MPRIS media keys (Linux), one instance, the playlist and state shared with axross
- **Signed updates** - Options › Check for updates… installs only a release signed by the key pinned in the program

## Quickstart

Download from the [releases](https://github.com/c0decave/axross-amp/releases) (check with `sha256sum -c SHA256SUMS --ignore-missing`):

| Platform | File or command | Note |
|---|---|---|
| Linux x86_64 | `axross-amp-VERSION-x86_64.AppImage` or `-linux-x86_64.tar.gz` | `chmod +x` the AppImage and run it; glibc 2.34+ |
| macOS (universal) | `axross-amp-VERSION-macos-universal.dmg` or `.tar.gz` | not notarised: System Settings → Privacy & Security → Open Anyway, once |
| Windows x64 | `axross-amp-VERSION-windows-x64.zip` | not signed: SmartScreen asks once |
| crates.io | `cargo install axross-amp` | Linux needs `libasound2-dev` and CMake |
| Homebrew | `brew install c0decave/axross/axross-amp` | macOS and Linux, built from source |

First run:

```sh
axross-amp                                # play on from the last playlist
axross-amp ~/Music/album/                 # add a folder and play it
axross-amp https://example.org/radio.mp3  # an internet radio stream
axross-amp --foreground song.flac         # stay in the terminal (-F); else it goes to the background
axross-amp --adapters                     # list the graphics adapters, for a bug report
axross-amp --lang pl                      # the language of the texts (de, en, pl, es)
```

Keys: Space plays and pauses, V changes the face, D shows the pictures on
another display, F11 is full screen, Ctrl+Q (⌘Q) quits. All keys and options:
[Keys](docs/KEYS.md). Updates come through *Options › Check for
updates…*, signed and self-tested: [Updates](docs/README-extended.md#updates).

## Photosensitivity

> **Photosensitivity warning.** The visualizations move with the music and are
> guarded against flashes, red flashes and patterns, but are not guaranteed safe
> for everyone. If you or anyone watching has epilepsy or feels unwell, turn them
> off (⚙ → Off). *Calm* motion is the default; *Intense* asks first. What is
> measured and what is not claimed: [Photosensitivity](docs/FLASH_SAFETY.md).

## More

- **[Extended README](docs/README-extended.md)** - the overview of every area, with a page each for install, keys, sound, the window, graphics, Bluetooth, updates, building
- [Faces](docs/FACES.md) · [Designs](docs/DESIGNS.md) · [Themes](docs/THEMES.md) · [Show on display](docs/DISPLAY.md) · [Known limitations](docs/LIMITATIONS.md) · [Changelog](CHANGELOG.md)
- Build from source: `cargo build --release` ([Build](docs/README-extended.md#build))
- Bugs and questions: [GitHub issues](https://github.com/c0decave/axross-amp/issues) (paste `axross-amp --adapters` for graphics problems)

Licence: Apache-2.0, as axross.
