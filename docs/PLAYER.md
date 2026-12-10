# The window, playlist, desktop and Mixer

Back to the [README](../README.md) - the overview: the [extended README](README-extended.md).

## The window

- **Layout round the picture**:
  - what plays on a card tinted with the cover's colour: title, artist, album in a type scale of
    their own; the window's accent comes from the cover, kept readable;
  - the picture as large as a short playlist leaves room for;
  - below it the playlist (two lines a track, the playing one with its cover and moving bars) or
    the equalizer (a dB scale, each band filled from its 0 dB line).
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
- **Tracks without a cover** get one of 100 made in code (src/covers.rs): the same for a track
  every time, one for an album.
  - Eleven families: gradient meshes, synthwave, Bauhaus, watercolour, waves, night skies,
    mosaics, op-art, botanical, records, landscapes.
  - Options › *Covers for tracks without one* turns them off.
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

## Playlist

- Shuffle (Previous goes back the way it came), repeat (all / one), a filter (Ctrl+F).
- Sorting: title, artist, album with its discs and track numbers, file name, folder, length,
  reversed; names in natural order.
- Several rows at once (Ctrl- / Shift-click) to remove or drag; reordering by keys.
- **Play next** from a row's menu (queued rows are marked); **undo** (Ctrl+Z) of a removal,
  clearing, sorting or reordering.
- **Drag and drop** of files and folders from the desktop (walked in the background; a file
  already in the list is not added twice). A file name in bytes that are no UTF-8 (Latin-1 on an
  old disk, from the command line too) is kept as it is.
- Saving as M3U8.
- Titles, lengths, artists and albums are read in the background; a track that cannot be played
  is marked red with why; a track's details (tags, format, ReplayGain) in a window of their own.
- Two or more tracks of one album in a row (one folder) come under a header with the album's
  cover, artist ("Various artists" where they differ), tracks and length.
- At most 10,000 tracks - axross's player reads no more.
- **Sleep timer**: 15 to 90 minutes with a fade, or at the end of the track.

## The desktop (Linux)

- **MPRIS 2** on the session bus: media keys, a headset's buttons, the desktop's sound menu and
  lock screen show and control it, also while the window is minimised.
- **One player**: a second start hands its files over (over the session D-Bus);
  `--new-instance` starts another.
- A desktop entry and an icon are in `packaging/`. The window title says what plays; the window
  opens as large as it was left.

## Mixer (Mixer tab)

- This player's output device, volume, mute and equalizer.
- The sound server's outputs and inputs (volume, balance kept, mute, port, default), the
  applications playing and recording (volume, mute, which device) and the cards' profiles (a
  Bluetooth headset: A2DP or headset).
- Through `pactl` of PulseAudio or PipeWire, live as they change elsewhere; volumes follow a
  slider while it is dragged.
- Cards in sections (this player, outputs, inputs, applications, sound cards; two columns in a
  wide window), the player's card and the default device in the cover's accent.

![The Mixer tab](mixer.png)

## State shared with axross

- **Shared files**: the playlist, the track and its position, the volume and the visualization
  (`~/.config/axross/media_player.json`) and axross's one equalizer (`~/.config/axross/audio.json`).
  The player inside axross and this program pick up where the other left off.
- Keys and values a program does not know are kept, in both programs.
- **Only this program's settings** are in `~/.config/axross/axross-amp.json`: window size,
  ReplayGain, crossfade, the cover's colours, face options, output device, a face axross has not
  (the shared file then names the nearest of axross's 18).
- **Written on a thread of their own**, merged with what axross's player wrote meanwhile:
  - its playlist is not undone by a volume change, a track's tags read or the next track here
    (the list is compared by its paths; the track playing here stays current in axross's list);
  - opening Options rewrites none of axross's values.
