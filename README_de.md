[English](README.md) | **Deutsch** | [Polski](README_pl.md) | [Español](README_es.md)

# axross-amp

Der Media Player von axross als eigenes Programm, geschrieben in Rust: lückenlose
Wiedergabe, ein Zehnband-Equalizer, 69 Visualisierungen und Internetradio, mit
eingebautem System-Mixer und Bluetooth. Linux, macOS und Windows.

![Das Fenster](docs/window.png)

<table>
  <tr>
    <td><img src="docs/designs.png" alt="Die zehn Designs"></td>
    <td><img src="docs/themes.png" alt="Die zwölf Themes"></td>
    <td><img src="docs/faces-classic.png" alt="Die klassischen Visualisierungen"></td>
    <td><img src="docs/faces-generative.png" alt="Die generativen Visualisierungen"></td>
  </tr>
  <tr>
    <td><img src="docs/faces-analysis.png" alt="Die Analyse-Visualisierungen"></td>
    <td><img src="docs/faces-spectral.png" alt="Die spektralen Visualisierungen"></td>
    <td><img src="docs/mixer.png" alt="Der Reiter Mixer"></td>
    <td><img src="docs/bluetooth.png" alt="Der Reiter Bluetooth"></td>
  </tr>
</table>

Das Programm spricht Deutsch, Englisch, Polnisch und Spanisch: Es nimmt die Sprache des Systems
(sonst Deutsch). Ändern kannst du das mit `--lang=xx`, der Variable `AXROSS_LANG` oder *Optionen › Sprache*
(in dieser Reihenfolge gilt das Erste).

<table>
  <tr>
    <td><img src="docs/screenshots/window-de.png" alt="Das Fenster auf Deutsch"></td>
    <td><img src="docs/screenshots/options-de.png" alt="Optionen auf Deutsch"></td>
  </tr>
</table>

## Warum axross-amp

- **Spielt fast alles** – MP3, FLAC, Ogg Vorbis, Opus, AAC / M4A, ALAC, WAV, AIFF, CAF, Ordner, M3U / PLS und Internetradio
- **Wirklich lückenlos** – keine Stille zwischen den Titeln eines Albums; ein optionales Überblenden, das nie in ein Album schneidet
- **Bitgenau bei Einheitsverstärkung** – ReplayGain, ein Zehnband-Equalizer, True-Peak-Limiter, ein bandbegrenzter Resampler
- **69 Visualisierungen** – alle achtzehn klassischen von axross, acht Analysewerkzeuge, 34 generative, neun Spektren und Oszilloskope
- **Gegen Blitze abgesichert** – jede Visualisierung nach WCAG 2.3.1 / 2.3.2 und ITU-R BT.1702 gemessen, ein Blitzwächter am Ausgang
- **Zehn Designs, zwölf Themes** – von Modern bis Kassettendeck und Terminal; Kontrast nach WCAG AA getestet (AAA bei hohem Kontrast)
- **Auf Anzeige zeigen** – die Bilder im Vollbild auf einem Fernseher oder Beamer, der Ton auf dessen HDMI- oder DisplayPort-Ausgang verschoben
- **Mixer und Bluetooth eingebaut** – die Geräte und Apps des Soundservers, Koppeln und *Verbunden halten* für einen Lautsprecher
- **Zuhause auf dem Desktop** – MPRIS-Medientasten (Linux), eine Instanz, Playlist und Zustand mit axross geteilt
- **Signierte Updates** – fragt, bevor er danach sucht; Optionen › Nach Updates suchen… installiert nur ein Release, das mit dem im Programm festgelegten Schlüssel signiert ist

## Schnellstart

Von den [Releases](https://github.com/c0decave/axross-amp/releases) herunterladen (prüfen mit `sha256sum -c SHA256SUMS --ignore-missing`):

| Plattform | Datei oder Befehl | Hinweis |
|---|---|---|
| Linux x86_64 | `axross-amp-VERSION-x86_64.AppImage` oder `-linux-x86_64.tar.gz` | das AppImage mit `chmod +x` ausführbar machen und starten; glibc 2.34+ |
| macOS (universal) | `axross-amp-VERSION-macos-universal.dmg` oder `.tar.gz` | nicht notarisiert: Systemeinstellungen → Datenschutz & Sicherheit → Trotzdem öffnen, einmalig |
| Windows x64 | `axross-amp-VERSION-windows-x64.zip` | nicht signiert: SmartScreen fragt einmal |
| crates.io | `cargo install axross-amp` | Linux braucht `libasound2-dev` und CMake |
| Homebrew | `brew install c0decave/axross/axross-amp` | macOS und Linux, aus dem Quelltext gebaut |

Erster Start:

```sh
axross-amp                                # mit der letzten Playlist weiterspielen
axross-amp ~/Music/album/                 # einen Ordner hinzufügen und abspielen
axross-amp https://example.org/radio.mp3  # ein Internetradio-Stream
axross-amp --foreground song.flac         # im Terminal bleiben (-F); sonst geht es in den Hintergrund
axross-amp --adapters                     # die Grafikadapter auflisten, für einen Fehlerbericht
axross-amp --lang=pl                      # die Sprache der Texte (de, en, pl, es)
```

Tasten: Space spielt und pausiert, V wechselt die Visualisierung, D zeigt die Bilder auf einer
anderen Anzeige, F11 ist Vollbild, Ctrl+Q (⌘Q) beendet. Alle Tasten und Optionen:
[Tasten](docs/KEYS.md). Updates kommen über *Optionen › Nach Updates suchen…*, signiert und
selbst getestet: [Updates](docs/README-extended_de.md#updates).

## Photosensitivität

> **Warnung vor Photosensitivität.** Die Visualisierungen bewegen sich mit der Musik und sind gegen
> Blitze, rote Blitze und Muster abgesichert, aber nicht für jeden garantiert sicher. Wenn du oder
> jemand, der zuschaut, Epilepsie hat oder sich unwohl fühlt, schalte sie aus (⚙ → Aus). *Ruhige*
> Bewegung ist der Standard; *Intensiv* fragt vorher. Was gemessen wird und was nicht behauptet wird:
> [Photosensitivität](docs/FLASH_SAFETY.md).

## Mehr

- **[Ausführliche README](docs/README-extended_de.md)** – die Übersicht über jeden Bereich, mit je einer Seite für Installation, Tasten, Klang, das Fenster, Grafik, Bluetooth, Updates und Bauen
- [Visualisierungen](docs/FACES.md) · [Designs](docs/DESIGNS.md) · [Themes](docs/THEMES.md) · [Auf Anzeige zeigen](docs/DISPLAY.md) · [Bekannte Grenzen](docs/LIMITATIONS.md) · [Changelog](CHANGELOG.md)
- Aus dem Quelltext bauen: `cargo build --release` ([Bauen](docs/README-extended_de.md#bauen))
- Fehler und Fragen: [GitHub Issues](https://github.com/c0decave/axross-amp/issues) (bei Grafikproblemen `axross-amp --adapters` einfügen)

Die vertieften Seiten unter `docs/` sind auf Englisch.

Lizenz: Apache-2.0, wie axross.
