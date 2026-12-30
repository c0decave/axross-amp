# Installing axross-amp

Back to the [README](../README.md) - the overview: the [extended README](README-extended.md).

## Release files

Each [release](https://github.com/c0decave/axross-amp/releases) has these files and their
`SHA256SUMS` (check with `sha256sum -c SHA256SUMS --ignore-missing`).

| System | File | Install |
|---|---|---|
| Linux x86_64 | `axross-amp-VERSION-x86_64.AppImage` | `chmod +x` it and run it; its licences are inside, in `usr/share/doc/axross-amp` |
| Linux x86_64 | `axross-amp-VERSION-linux-x86_64.tar.gz` | the binary, `axross-amp.desktop` and `axross-amp.svg`: into `~/.local/bin`, `~/.local/share/applications`, `~/.local/share/icons/hicolor/scalable/apps` (as in [Building](BUILDING.md#desktop-menu-and-open-with-linux)) |
| macOS (Apple silicon and Intel) | `axross-amp-VERSION-macos-universal.dmg` | drag `axross-amp.app` to Applications |
| macOS | `axross-amp-VERSION-macos-universal.tar.gz` | the binary |
| Windows x64 | `axross-amp-VERSION-windows-x64.zip` | `axross-amp.exe`, a GUI program (no console window) |
| any | `cargo install axross-amp` or `brew install c0decave/axross/axross-amp` | from source: see [Building](BUILDING.md) for what it needs |
| from source | see [Building](BUILDING.md) | a recent stable Rust; releases are built with the one `rust-toolchain.toml` pins |

- **Every archive** unpacks into a folder of its own, `axross-amp-VERSION-...`, holding:
  - the program and `README.md`;
  - `LICENSE` (Apache-2.0);
  - `THIRD_PARTY_LICENSES.md`: every crate it is built from, egui's fonts too, made from
    Cargo.lock for that platform.
- **For the updater** (from 0.15.0): each release also carries the program alone
  (`axross-amp-VERSION-linux-x86_64`, `-macos-universal`, `-windows-x64.exe`) and
  `SHA256SUMS.sig`, the signature of `SHA256SUMS` - see [Updates](UPDATES.md).
- The Python program this one replaces is on the `python` branch.

## Per system

| System | What to know |
|---|---|
| Linux | glibc 2.34 or later: built in AlmaLinux 9; runs on AlmaLinux / RHEL 9, Ubuntu 22.04, Debian 12 and later (the release checks it) |
| Linux | needs ALSA's `libasound.so.2`, Vulkan or OpenGL (without a GPU, Mesa's software drivers) and libxkbcommon; under X11 also libxkbcommon-x11 (Debian / Ubuntu: `libxkbcommon-x11-0`) |
| Linux | PulseAudio / PipeWire is spoken natively; where a library is missing the program says which and exits |
| macOS | not signed or notarised. The first time macOS refuses it: System Settings → Privacy & Security → Open Anyway (macOS 15 and later), or `xattr -d com.apple.quarantine` on it once |
| Windows | not signed: SmartScreen asks once |
