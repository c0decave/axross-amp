# Packaging axross-amp

For distributions (Debian, Fedora, Arch, openSUSE, nixpkgs, ...). Our own
releases build the defaults; a distribution's build turns three of them off.

## Build

```sh
cargo build --release --locked --no-default-features --features system-certs
```

| Cargo feature | default | what it does | distribution build |
|---|---|---|---|
| `updater` | on | checks GitHub for new releases, signed self-update (`src/update.rs`) | **off**: the program never asks GitHub; the Updates window says the package manager updates it |
| `bundled-opus` | on | builds libopus from the copy `opusic-sys` bundles (CMake, a C compiler) | **off**: links the system's `libopus` (`-lopus`; `OPUS_LIB_DIR`, `OPUS_LIB_STATIC=true`) |
| `webpki-roots` | on | https trusts Mozilla's roots built in (crate `webpki-roots`) | **off**: the crate is not built |
| `system-certs` | off | https trusts the system's CA bundle: `SSL_CERT_FILE`, else the first of `/etc/ssl/certs/ca-certificates.crt`, `/etc/pki/ca-trust/extracted/pem/tls-ca-bundle.pem`, `/etc/pki/tls/certs/ca-bundle.crt`, `/etc/ssl/ca-bundle.pem`, ... (`src/tls.rs`); plus `SSL_CERT_DIR` | **on** |

- At least one of `webpki-roots` and `system-certs` is needed (the build
  stops otherwise).
- A package of a default build can still turn the update check off: install
  an empty `/etc/axross-amp/no-update-check`. The variable
  `AXROSS_AMP_NO_UPDATE_CHECK=1` turns the background checks off at run time.
- Rust: edition 2024; the CI builds with the Rust that `rust-toolchain.toml` pins. `Cargo.lock`
  is what our releases are built and tested with; the minimum versions in
  `Cargo.toml` are what the code needs, so a distribution may build against
  its own crate versions.

Build dependencies (Debian names): a C compiler (`build.rs` compiles
`src/alsa_errors.c`), `pkg-config`, `libasound2-dev`, `libopus-dev`
(without `bundled-opus`; with it: `cmake`). The build writes no
timestamps into the program.

Run-time libraries the window loads by name (not linked): `libvulkan1` and
a Vulkan driver (or OpenGL through EGL), `libwayland-client0`,
`libxkbcommon0`, and on X11 `libxkbcommon-x11-0`, `libx11-6`, `libx11-xcb1`,
`libxcursor1`, `libxi6`. Sound: ALSA (`libasound2`), PulseAudio / PipeWire
through its own protocol client. Optional at run time: `pactl` (the Mixer
tab), BlueZ over D-Bus (the Bluetooth tab).

## Install

| file in the source tree | installed as |
|---|---|
| `target/release/axross-amp` | `/usr/bin/axross-amp` |
| `packaging/axross-amp.desktop` | `/usr/share/applications/io.github.c0decave.axross-amp.desktop` |
| `packaging/axross-amp.svg` | `/usr/share/icons/hicolor/scalable/apps/axross-amp.svg` |
| `packaging/linux/io.github.c0decave.axross-amp.metainfo.xml` | `/usr/share/metainfo/io.github.c0decave.axross-amp.metainfo.xml` |
| `packaging/linux/axross-amp.1` | `/usr/share/man/man1/axross-amp.1` |
| `LICENSE`, `NOTICE`, `THIRD_PARTY_LICENSES.md` | `/usr/share/doc/axross-amp/` (or the distribution's licence folder) |

```sh
install -Dm0755 target/release/axross-amp "$DESTDIR/usr/bin/axross-amp"
install -Dm0644 packaging/axross-amp.desktop "$DESTDIR/usr/share/applications/io.github.c0decave.axross-amp.desktop"
install -Dm0644 packaging/axross-amp.svg "$DESTDIR/usr/share/icons/hicolor/scalable/apps/axross-amp.svg"
install -Dm0644 packaging/linux/io.github.c0decave.axross-amp.metainfo.xml "$DESTDIR/usr/share/metainfo/io.github.c0decave.axross-amp.metainfo.xml"
install -Dm0644 packaging/linux/axross-amp.1 "$DESTDIR/usr/share/man/man1/axross-amp.1"
```

The window's Wayland app id and X11 class are `axross-amp`, as the desktop
entry's `StartupWMClass`. Check the files with
`appstreamcli validate --pedantic` and `desktop-file-validate` (the CI does).

## Logs and crash reports

In the user's own folders; nothing system-wide (no `/var/log`, no daemon):

- the log `~/.local/state/axross-amp/logs/axross-amp.log` (`$XDG_STATE_HOME` when set; five
  files of 5 MB) and `crash.log` beside it (starts, panics, thread dumps), both mode 0600;
- `~/.cache/axross-amp/detached.log`: what a start from a terminal said in the background.

`kill -USR1 <pid>` writes a thread dump into `crash.log` (the program goes on); a hung window
writes one by itself after 5 s (`AXROSS_DIAG_STALL_SECS`, `0` off). A package needs no
configuration for either: [Logs and crash reports](docs/LOGS.md).

## Tests

No test reaches the internet: the network tests talk to servers on
127.0.0.1, the updater's to a fake GitHub. They run offline, as in a
Debian buildd or Fedora mock:

```sh
cargo test --locked --no-default-features --features system-certs
```

- **Without a GPU, a display or the fakes' tools**, run the library's and
  the program's own tests and the integration tests that need none of them:

  ```sh
  cargo test --locked --no-default-features --features system-certs --lib --bins \
      --test packaging --test playlist --test settings --test engine --test audio
  ```

- **Rendering tests** (most integration tests, `egui_kittest` with wgpu)
  draw offscreen through wgpu; Mesa's software drivers
  (`mesa-vulkan-drivers`, lavapipe) are enough - our CI renders with
  them. The flash suite (`tests/flash.rs`) takes the longest.
- **The real window** (`tests/real_window.rs`) needs an X server
  (`xvfb-run`); without one it is skipped (`AMP_REQUIRE_X=1` makes that a
  failure).
- **Bluetooth and Mixer tests** run against fakes (`tests/support/`) on a
  private D-Bus: `python3`, `python3-jeepney`, `dbus-daemon`; skipped when
  they are missing (`AMP_REQUIRE_BLUEZ=1` makes that a failure).
- `tests/release_files.rs` checks `THIRD_PARTY_LICENSES.md` against
  `Cargo.lock` (`python3`); a distribution that builds with its own crate
  versions leaves it out.
