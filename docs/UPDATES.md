# Updates

Back to the [README](../README.md) - the overview: the [extended README](README-extended.md).

*Options › Check for updates…* asks GitHub for the latest release and, when it is newer, offers
*Download and install*.

## When it looks

- At the start and once a day, on a thread of its own; while minimised too, the day counted by
  the wall clock.
- Never on a network the system says is offline or metered (NetworkManager on Linux).
- Never blocking the window or what plays.

## The setting

In Options and the Updates window; kept in `axross-amp.json`.

| Setting | |
|---|---|
| **Off** | nothing goes to the network unless asked |
| **Say when one is out** | a word in the status line |
| **Download and install by themselves** | fetched, signature and checksum checked, the new program run once (`--self-test`) and put in place, exactly as by hand; never restarts the player |

- A new installation says when one is out.
- A player updated from 0.15 keeps 0.15's choice: off unless *Check for updates at start* was
  ticked, then *Say when one is out*. A player before 0.15.0 is updated by hand once.
- `AXROSS_AMP_NO_UPDATE_CHECK=1` keeps the background checks off whatever the setting says.
- A distribution's build without the Cargo feature `updater`, or a package that installs
  `/etc/axross-amp/no-update-check`, never checks: the package manager updates it
  ([PACKAGING.md](../PACKAGING.md)).
- The window is calm: a bar that fills, no spinner, nothing blinking.

## What is replaced

- The release's file for this program: the Linux binary, the AppImage (the file itself), the
  program inside `axross-amp.app` on macOS, the Windows `.exe`.
- A build from the source tree or from `cargo install` is not replaced (the window says how to
  update it).

## Checks before anything is replaced

- Every request and redirect goes over https to GitHub's hosts only (`api.github.com`,
  `github.com`, `release-assets.githubusercontent.com`, `objects.githubusercontent.com`), each
  answer bounded in size.
- The release is strictly newer than the running program.
- `SHA256SUMS.sig` is a valid Ed25519 signature of `SHA256SUMS` by the release key pinned in the
  program (no signature, another key: refused, before the program is fetched).
- The file has its entry in the signed `SHA256SUMS`, the size the release states (at most
  512 MiB) and that SHA-256.
- The new file is run once (`--self-test`: it must start here and say its version - a release
  that cannot run on this system, a library missing, never replaces this one).

## Putting it in place

- **One rename**; the old program stays as `axross-amp.previous` (Windows: `axross-amp.exe.previous`)
  until the new one has run for a minute - to be put back by hand should it fail later.
- **It takes effect at the next start**; *Restart now* starts it at once and watches its start:
  should it end before its window is up, the old one is put back and this one goes on, saying so.
- **Its first start is watched** wherever it comes: one that never draws its window is replaced by
  the program before it at the next start.
- **A refused release**: one whose self-test failed, or that was put back so, is noted
  (`axross-amp.refused` beside the program) and never put in place by itself again (it can still
  be installed by hand).
- The restarted program waits for the player's name on the session bus and takes it when the old
  one ends (a file opened from the file manager then goes to it).
- A second player (`--new-instance`) whose program another one updated neither checks nor
  downloads again: it says to restart it. Two players never both put a program in place.
- What a cut-off download (window closed, a crash) left beside the program is removed at the next start.
- **A folder that cannot be written** (a system-wide installation, an app in a system folder): the
  release is not fetched by itself - the player says it is out and why. Fetched by hand, the
  checked file is left in `~/.cache/axross-amp/update/` and the window says where.

How a release is signed: [RELEASING.md](RELEASING.md).
