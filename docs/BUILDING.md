# Building and testing

Back to the [README](../README.md) - the overview: the [extended README](README-extended.md).

## Build

```sh
cargo build --release               # target/release/axross-amp
cargo test                          # the window test renders it (needs a Vulkan device;
                                    # Mesa's lavapipe works without a GPU)
```

- **Linux** needs the ALSA headers (`libasound2-dev`); libopus is built from its sources, which needs CMake.

### Desktop menu and "Open with" (Linux)

```sh
install -Dm755 target/release/axross-amp ~/.local/bin/axross-amp
install -Dm644 packaging/axross-amp.desktop ~/.local/share/applications/axross-amp.desktop
install -Dm644 packaging/axross-amp.svg ~/.local/share/icons/hicolor/scalable/apps/axross-amp.svg
update-desktop-database ~/.local/share/applications   # (where it is installed)
```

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
| Languages | `tests/i18n.rs`: the catalogs `i18n/*.tsv` are complete in de, en, pl and es (the same placeholders, Polish's four plural forms), every character has a glyph in the window's fonts, no key is unused, no text of the window is written in the code, and the window (the player, the equalizer, the gear's menus, the Mixer and Bluetooth tabs) fits at 620 x 860 in every language; `AMP_SCREENSHOTS=docs/screenshots` writes the pictures `window-xx.png`, `options-xx.png`, `mixer-xx.png`, `empty-xx.png`. CI also runs `scripts/kit/check_catalogs.py --strict` |
| Real window | Xvfb, `tests/real_window.rs` (also 1200 x 980): the frame rate stays under its cap, on a software renderer the player takes under a core (`--release`), at rest under 5 % |
| axross compatibility | `tests/python_compat.rs` has axross's own Python read and write the shared state file (`AMP_AXROSS`, `AMP_PYTHON`; it says loudly when it could not); [`axross_faces.py`](axross_faces.py) renders axross's own faces (offscreen Qt) for the comparison sheet |

**Not covered**:

- EBU 3341's case 6: 5.0 - the meter measures the stereo downmix that is played.
- EBU 3341's 7, 8, 19-23 and 3342's 5 and 6: EBU's own recordings, not derivable.
- EBU 3341's 12-14: their signals could not be checked against the specification here - not claimed.

## Pictures

- The window picture shows a demo track synthesized for it ([`make_demo.py`](make_demo.py)).
- The window picture is made by `AMP_DEMO_TRACK=… cargo test --test ui -- --ignored`.
- How the other pictures are made: [Faces](FACES.md#the-face-sheets), [Themes](THEMES.md), [Designs](DESIGNS.md).
