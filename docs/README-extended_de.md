[English](README-extended.md) | **Deutsch** | [Polski](README-extended_pl.md) | [Español](README-extended_es.md)

# axross-amp – die Übersicht

Die Kurzfassung ist die [README](../README_de.md). Diese Seite gibt die Hauptpunkte jedes Bereichs wieder;
alle Einzelheiten stehen auf der Seite, die am Ende jedes Abschnitts verlinkt ist (diese Seiten sind auf Englisch).

## Inhalt

- [Installation](#installation) – Release-Dateien, was jedes System braucht
- [Photosensitivität](#photosensitivität)
- [Benutzung](#benutzung) – Kommandozeile, Start aus einem Terminal, Tasten, Beenden, Sprache
- [Funktionen](#funktionen) – Wiedergabe, Klang, Radio, Fenster, Playlist, Desktop, Mixer, geteilter Zustand
- [Grafik](#grafik) – GPU-Wahl, Variablen, Laptops mit zwei GPUs
- [Bluetooth: Verbunden halten](#bluetooth-verbunden-halten)
- [Logs und Absturzberichte](#logs-und-absturzberichte)
- [Updates](#updates)
- [Bauen](#bauen)
- [Stand](#stand)
- [Tests](#tests)
- [Alle Seiten](#alle-seiten)
- [Lizenz](#lizenz)

![Das Fenster](window.png)

<sub>Wie die Bilder entstehen: [Bauen und Testen](BUILDING.md#pictures).</sub>

## Installation

- **Releases**: ein AppImage und ein tar.gz für Linux x86_64, ein universelles `.dmg` und tar.gz für
  macOS, ein zip für Windows x64 – jeweils durch `SHA256SUMS` geprüft.
- **Außerdem**: `cargo install axross-amp` oder `brew install c0decave/axross/axross-amp`.
- **Linux** braucht glibc 2.34+, ALSA und Vulkan oder OpenGL; PulseAudio / PipeWire werden nativ gesprochen.
- **Die Builds für macOS und Windows** sind nicht signiert: auf macOS einmal Datenschutz & Sicherheit →
  Trotzdem öffnen; SmartScreen fragt einmal.

Jede Datei, jede Bibliothek, je System: [Installation](INSTALL.md).

## Photosensitivität

> **Warnung vor Photosensitivität.** Die Visualisierungen bewegen sich mit der Musik. Sie sind an der
> Quelle beruhigt und am Ausgang gegen Blitze, rote Blitze und Muster abgesichert (WCAG 2.3.1 / 2.3.2,
> ITU-R BT.1702), aber nicht für jeden garantiert sicher. Wenn du oder jemand, der zuschaut, Epilepsie hat
> oder sich unwohl fühlt, schalte die Bilder aus (⚙ → Aus). *Ruhige* Bewegung ist der Standard;
> *Intensiv* fragt vorher.

- Was gemessen wird und was nicht behauptet wird: [Photosensitivität](FLASH_SAFETY.md).
- Was der Blitzwächter bei manchen Visualisierungen mit 60 Bildern pro Sekunde kostet: [Bekannte Grenzen](LIMITATIONS.md).

## Benutzung

```sh
axross-amp                          # die letzte Playlist
axross-amp ~/Music/album/           # einen Ordner hinzufügen und abspielen
axross-amp --foreground song.flac   # bleibt im Terminal (-F)
axross-amp --lang pl                # Polnisch (de, en, pl, es)
```

- **Aus einem Terminal** geht der Player in den Hintergrund (Linux, macOS); ein gescheiterter Start gibt
  die letzten Zeilen des Logs aus.
- **Ein Player**: Ein zweiter Start übergibt seine Dateien; `--new-instance` startet einen weiteren.
- **Haupttasten**: Space Wiedergabe / Pause, ← / → spulen, V nächste Visualisierung, D auf einer Anzeige zeigen,
  F11 Vollbild, Ctrl+F filtern.
- **Beenden**: ⚙ → Beenden oder Ctrl+Q (⌘Q) auf jedem Reiter; es fragt vorher, solange ein Update heruntergeladen wird.
- **Sprache**: Deutsch, Englisch, Polnisch und Spanisch. Es gilt das Erste davon: `--lang=xx`, die Variable
  `AXROSS_LANG`, *Optionen › Sprache*, die Sprache des Systems, Deutsch. Die Logs bleiben Englisch.

Jede Option und Taste, der Pfad des Logs, Beenden auf macOS: [Tasten und Kommandozeile](KEYS.md).

## Funktionen

### Wiedergabe und Klang

- **Spielt** MP3, FLAC, Ogg Vorbis, Opus, AAC / M4A, ALAC, WAV, AIFF, CAF, Ordner, M3U / PLS
  und Internetradio.
- **Lückenlos**, auch verkettetes Ogg; ReplayGain (und Opus R128) mit True-Peak-Limiter.
- **Equalizer** mit den zehn Bändern und Presets von axross; optionales Überblenden (1 bis 12 s), nie
  innerhalb eines Albums.
- **Echtzeitsicherer** Ausgang: kein Lock, keine Allokation; Dateien werden Sekunden im Voraus gelesen.
- **Internetradio**: ICY-Titel, Wiederverbinden, `.pls` / `.m3u`-URLs; HLS wird nicht unterstützt.

Formate, Limiter, Überblenden, Geräte, Radio: [Wiedergabe, Klang und Radio](SOUND.md).

### Das Fenster und die Playlist

- **Um das Bild herum gebaut**: Das Cover tönt die Karte und gibt den Akzent (WCAG-Kontrast bleibt
  erhalten); Titel ohne Cover bekommen eines von 100 im Code gemachten.
- **69 Visualisierungen** in vier Gruppen: [Visualisierungen](FACES.md); auf einem eigenen Monitor:
  [Auf Anzeige zeigen](DISPLAY.md).
- **Zwölf Themes** ([Themes](THEMES.md)) und **zehn Designs** ([Designs](DESIGNS.md)).
- **Playlist**: Zufallswiedergabe, Wiederholen, Filter, Sortieren, als Nächstes spielen, Rückgängig, Albumköpfe,
  Einschlaf-Timer; höchstens 10 000 Titel.
- **Linux-Desktop**: MPRIS 2 (Medientasten, Soundmenü, Sperrbildschirm).
- **Reiter Mixer**: die Geräte, Anwendungen und Kartenprofile des Soundservers über `pactl`.
- **Mit axross geteilt**: Playlist, Position, Lautstärke, Visualisierung und Equalizer – jedes macht dort weiter,
  wo das andere aufgehört hat.

Layout, Cover, Skripte, Playlist, MPRIS, Mixer, geteilte Dateien:
[Das Fenster, die Playlist, der Desktop und der Mixer](PLAYER.md).

![Nichts zu spielen: die Ablagefläche](empty.png)

## Grafik

- Gezeichnet von der GPU über wgpu.
- **Optionen › Grafik**: *Automatisch*, *Energiesparend*, *Hohe Leistung*; gilt ab dem nächsten Start.
- **Automatisch** nimmt auf einem Gerät mit Akku die integrierte GPU, ohne Akku die dedizierte.
- `WGPU_BACKEND`, `WGPU_ADAPTER_NAME`, `WGPU_POWER_PREF`, `AMP_GPU_SHADERS` entscheiden stattdessen.
- Bei Laptops mit zwei GPUs (Optimus, PRIME) wird die dedizierte angefordert, bevor die Grafik startet.
- `axross-amp --adapters` listet, was gefunden wurde – in einen Fehlerbericht einfügen.

Variablen, Laptops mit zwei GPUs, der Vulkan-Loader: [Grafik](GRAPHICS.md).

## Bluetooth: Verbunden halten

- **Reiter Bluetooth** (Linux, BlueZ): suchen, koppeln, vertrauen, verbinden, entfernen; *Als Audioausgang verwenden*.
- **Verbunden halten** hält einen gekoppelten Lautsprecher oder ein Headset verbunden und wach; standardmäßig aus, je Gerät.
- **Verbindet neu** nach einem Abbruch (1 s, 2 s, 4 s ... höchstens 60 s Abstand).
- **Respektiert ein Trennen**, das der Benutzer hier oder anderswo vorgenommen hat; BlueZ 5.83+ sagt, welches es war.
- **Kann nicht wach halten**: einen Lautsprecher, dessen Firmware sich bei Stille ausschaltet.

Was es tut, wann es das Gerät in Ruhe lässt, was es kostet: [Bluetooth](BLUETOOTH.md).

![Der Reiter Bluetooth](bluetooth.png)

## Logs und Absturzberichte

- **Log**: `axross-amp.log` in `~/.local/state/axross-amp/logs/` (macOS `~/Library/Logs/axross-amp/`,
  Windows `%LOCALAPPDATA%\axross-amp\logs\`); `--debug` schreibt mehr, auch ins Terminal.
- **crash.log** daneben: jeder Start, jeder Panic mit seinem Stack.
- **Ein Hänger**: `kill -USR1 <pid>` schreibt jeden Thread dorthin und der Player läuft weiter (Windows: ein
  benanntes Ereignis); der Wächter des Fensters schreibt nach 5 s ohne Antwort von selbst einen Abzug.
- Privat (0600), keine Dateiinhalte oder getippten Texte; hänge `crash.log` an einen Fehlerbericht an.

Pfade, der Abzug, der Wächter, einen Stack lesen: [Logs und Absturzberichte](LOGS.md).

## Updates

*Optionen › Nach Updates suchen…* fragt GitHub nach dem neuesten Release und bietet, wenn es neuer ist,
*Herunterladen und installieren* an.

- **Fragt vorher**: Nichts geht an GitHub, bevor du *Immer*, *Ja* oder *Nein* geantwortet hast.
- **Vier Einstellungen**: Vorher fragen (Standard), Aus, Sagen, wenn eines erscheint, Selbst herunterladen und installieren.
- **Sucht** beim Start und einmal am Tag, wenn du es erlaubt hast; nie in einem Offline-Netz oder einem getakteten Netz.
- **Geprüft**, bevor etwas ersetzt wird: nur die Hosts von GitHub, eine signierte `SHA256SUMS`
  (Ed25519, ein festgelegter Schlüssel), Größe und SHA-256, ein `--self-test`-Lauf.
- **Sicher rückgängig zu machen**: Das alte Programm bleibt, bis das neue eine Minute gelaufen ist; ein
  gescheiterter Start setzt es zurück.
- `AXROSS_AMP_NO_UPDATE_CHECK=1` hält die Prüfungen im Hintergrund aus.

Jede Prüfung und jeder Schritt: [Updates](UPDATES.md). Wie ein Release signiert wird: [Releases](RELEASING.md).

## Bauen

```sh
cargo build --release               # target/release/axross-amp
cargo test
```

- **Linux** braucht `libasound2-dev` und CMake (für libopus).
- Der Fenstertest braucht ein Vulkan-Gerät; Mesas lavapipe geht ohne GPU.

Desktop-Eintrag, Icons, Bilder: [Bauen und Testen](BUILDING.md).

## Stand

Die Rust-Neuschreibung des Python-`axross-amp` (aus [axross](https://github.com/c0decave/axross)
durch `scripts/export_standalone.py amp` herausgelöst).

- **Beibehalten**: die drei Reiter der Python-Version und die Funktionen ihres Players, bis auf die unten genannten.
- **Neu**: lückenlose Wiedergabe, ReplayGain, MPRIS, ICY-Titel und sich neu verbindende Radios, ein Playlist-Filter
  und Sortieren, Titel und Längen im Hintergrund lesen, Titeldetails.
- **Nur im Bluetooth-Bereich von axross**: die Karte der Geräte nach Entfernung, das Anwesenheitslog, HCI-Mitschnitte,
  GATT-Details, Verbindungstests, ein USB-Stick direkt (Bumble).
- **Mit Absicht weggelassen**:
  - Wiedergabegeschwindigkeit und A-B-Schleifen, Liedtexte und Scrobbling (auch in axross nicht vorhanden);
  - eine Visualisierung in einem eigenen Fenster (Vollbild und die große Ansicht decken es ab);
  - die Prüfung von axross, ob die Soundkarte in ihrem Tempo spielt; sein Theme und seine Sprache je Sitzung;
  - Titel, die aus den Remote-Bereichen von axross hineingezogen werden.
- **macOS und Windows**: Der Reiter Bluetooth verweist auf die Einstellungen des Systems (BlueZ ist Linux), kein
  MPRIS (Medientasten bräuchten die APIs der Plattform); der Reiter Mixer braucht `pactl` (Linux, oder
  ein PulseAudio anderswo).
- **Bekannte Grenzen** (das PulseAudio-Backend von cpal, HLS-Radio, Software-Renderer, der Beat und die
  tiefen Töne): [Bekannte Grenzen](LIMITATIONS.md#known-limits).

## Tests

- `cargo test` läuft überall: das Fenster ohne Bildschirm, die Engine Sample für Sample, MPRIS an einem
  privaten `dbus-daemon`.
- Visualisierungen, Shader und Lautheitsmesser werden an bekannten Signalen gemessen (EBU Tech 3341 / 3342).
- Mixer, Bluetooth und der geteilte Zustand laufen gegen die Fakes von axross und Python, wenn vorhanden.
- Die vier Sprachen: Die Kataloge sind vollständig, jedes Zeichen hat ein Glyph, kein Text steht im Code, und das
  Fenster passt in jeder Sprache in seine Standardgröße (`tests/i18n.rs`).

Was jeder Bereich prüft, was nicht abgedeckt ist: [Bauen und Testen](BUILDING.md#tests).

## Alle Seiten

| Seite | Was darin steht |
|---|---|
| [Installation](INSTALL.md) | Release-Dateien, Anforderungen je System, Signieren |
| [Tasten und Kommandozeile](KEYS.md) | Optionen, Start aus dem Terminal, jede Taste, Beenden |
| [Wiedergabe, Klang und Radio](SOUND.md) | Formate, lückenlos, ReplayGain, Limiter, Überblenden, Radio |
| [Das Fenster, die Playlist, der Desktop und der Mixer](PLAYER.md) | Layout, Cover, Playlist, MPRIS, Mixer, geteilte Dateien |
| [Visualisierungen](FACES.md) · [Designs](DESIGNS.md) · [Themes](THEMES.md) | Visualisierungen, Layouts, Farben |
| [Auf Anzeige zeigen](DISPLAY.md) | die Bilder auf einem anderen Monitor |
| [Grafik](GRAPHICS.md) | GPU-Wahl, Variablen, Laptops mit zwei GPUs |
| [Bluetooth](BLUETOOTH.md) | der Reiter, Verbunden halten |
| [Logs und Absturzberichte](LOGS.md) | Logdateien, crash.log, Thread-Abzüge, der Wächter |
| [Updates](UPDATES.md) | Einstellungen, Prüfungen und Schritte des Updaters |
| [Bauen und Testen](BUILDING.md) | Bauen, Desktop-Eintrag, Tests, Bilder |
| [Photosensitivität](FLASH_SAFETY.md) | der Blitzwächter, was gemessen wird |
| [Bekannte Grenzen](LIMITATIONS.md) | was nicht gemacht oder nicht gemessen ist |
| [Releases](RELEASING.md) | wie ein Release gebaut und signiert wird |
| [Changelog](../CHANGELOG.md) | jede Version |

## Lizenz

Apache-2.0, wie axross.
