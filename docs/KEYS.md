# Command line, keys and quitting

Back to the [README](../README.md) - the overview: the [extended README](README-extended.md).

## Command line

```sh
axross-amp                          # the last playlist
axross-amp ~/Music/album/           # add a folder and play it
axross-amp list.m3u song.flac       # playlists and files
axross-amp https://example.org/radio.mp3
axross-amp --foreground song.flac   # stays in the terminal (-F)
axross-amp --new-instance           # a second player (normally a second start hands its files over)
axross-amp --adapters               # every graphics adapter and the one the window would use
axross-amp --lang=pl                # the language of the texts: de, en, pl or es
axross-amp --version                # its version; --help (-h) the options and keys
```

`--self-test` and `--after-update` are the updater's own.

Before the first automatic update check the player asks (*Always* / *Yes* / *No*); nothing goes out
before the answer ([Updates](UPDATES.md)).

## Language

The window, `--help` and what the program prints on the command line are in German, English,
Polish or Spanish. The log (`axross-amp.log`) and `crash.log` stay English. What the program prints
on the command line is in your language, also where it lands in `detached.log`; that file holds both.
The language is, first hit wins:

1. `--lang=de|en|pl|es`;
2. the variable `AXROSS_LANG`;
3. the choice in *Options › Language* (kept in the settings);
4. the system's language (`LC_ALL`, `LC_MESSAGES`, `LANG`; the preferred languages of Windows
   and macOS);
5. German, where none of these names one of the four.

Write `--lang=pl` with `=` in a launcher: 0.17.x, which does not know the option, would take the
`pl` of `--lang pl` for a file.

A change in *Options › Language* applies at once (while `--lang` or `AXROSS_LANG` decide, the menu
says so, and the choice counts at a start without them). Texts already on screen - the status line,
notices, error messages - stay in the old language until they are made again; the file dialog starts
again in its first folder. The pages under `docs/` are English; the README
and the extended README are also in [German](../README_de.md), [Polish](../README_pl.md) and
[Spanish](../README_es.md).

A program that uses this crate as a library says its language with `axross_amp::load_language`
before the first text; without that the texts are in the system's language (`AXROSS_LANG`, the
locale), else German.

## Started from a terminal

- **Linux, macOS**: the player goes to the background. The prompt comes back at once; the
  player goes on after the terminal is closed (a session of its own, no hang-up).
- **What it says meanwhile**: `~/.cache/axross-amp/detached.log`, on macOS
  `~/Library/Caches/axross-amp/detached.log` (the program's own log is another file:
  [Logs and crash reports](LOGS.md)).
- **A start that fails** (no display, say) is not lost - the terminal waits up to two seconds
  for the window:
  - ended without it: the log's last lines are printed and the exit status is 1;
  - still starting after two seconds: it goes on in the background, the terminal says so
    ("starting in the background", with the log's path) and the exit status is 0 - whether it
    came up is in the log.
- `--foreground` (`-F`) keeps it in the terminal, and so does `--debug` (it writes the log to
  the terminal too); `--help` and `--version` never go.
- **No terminal** (a desktop entry, a file manager): it simply runs; the AppImage started from a
  terminal goes to the background as the binary does (from a file manager it simply runs).
- A second start that hands its files to the player already running starts nothing.
- **Windows**: a GUI program, no console window. From cmd or PowerShell the prompt comes back at
  once; `--help`, `--version` and a start that fails write to that terminal.

## Keys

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
- **The ±15 s buttons** (tooltips name J and L):
  - never before 0:00; past a track's end on to the next (the last one stops);
  - paused stays paused, the next track waiting paused; the time and slider move at once;
  - greyed where there is nothing to wind (no track, a radio stream).
- **MPRIS's Seek** does the same for the desktop's buttons, two quick ones adding up; its
  Next and Previous leave a paused player paused, as MPRIS asks.

![The row of buttons](transport.png)

## Quit

⚙ → Quit (also in the picture's right-click menu), *Quit* at the right end of the Mixer and
Bluetooth tabs' row, or Ctrl+Q / ⌘Q on every tab.

- The window closes as by its close button: the sound and the card a display view took are
  put back, the state is kept.
- **Asks first** (*Keep waiting* / *Quit now*) while an update asked for in the Updates window is
  downloading, or its new version's start is watched after *Restart now*. So do the close button
  and MPRIS's Quit then. An update that ends while the question is open lets the quit go on.
- **macOS**: the window has no app menu (winit's default one took ⌘Q past the question); ⌘Q asks
  as Ctrl+Q does.
  - Gone with that menu: the program's name in the menu bar and its About, Services, Hide (⌘H),
    Hide Others (⌥⌘H), Show All and Quit. There was no Edit or Window menu: copy and paste are
    as they were.
  - The Dock's Quit and logging out end the player without asking, the state kept all the same.
