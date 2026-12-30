[English](README.md) | [Deutsch](README_de.md) | **Polski** | [Español](README_es.md)

# axross-amp

Odtwarzacz multimedialny axross jako osobny program, napisany w Rust: odtwarzanie bez przerw,
dziesięciopasmowy korektor, 69 wizualizacji i radio internetowe, z wbudowanym mikserem systemowym
i Bluetooth. Linux, macOS i Windows.

![Okno](docs/window.png)

<table>
  <tr>
    <td><img src="docs/designs.png" alt="Dziesięć wyglądów"></td>
    <td><img src="docs/themes.png" alt="Dwanaście motywów"></td>
    <td><img src="docs/faces-classic.png" alt="Wizualizacje klasyczne"></td>
    <td><img src="docs/faces-generative.png" alt="Wizualizacje generatywne"></td>
  </tr>
  <tr>
    <td><img src="docs/faces-analysis.png" alt="Wizualizacje analityczne"></td>
    <td><img src="docs/faces-spectral.png" alt="Wizualizacje spektralne"></td>
    <td><img src="docs/mixer.png" alt="Karta Mikser"></td>
    <td><img src="docs/bluetooth.png" alt="Karta Bluetooth"></td>
  </tr>
</table>

Program mówi po polsku, angielsku, niemiecku i hiszpańsku: wybiera język systemu (a jeśli to żaden z tych
czterech – niemiecki). Możesz to zmienić przez `--lang=xx`, zmienną `AXROSS_LANG` lub *Opcje › Język*
(w tej kolejności obowiązuje pierwsze).

<table>
  <tr>
    <td><img src="docs/screenshots/window-pl.png" alt="Okno po polsku"></td>
    <td><img src="docs/screenshots/options-pl.png" alt="Opcje po polsku"></td>
  </tr>
</table>

## Dlaczego axross-amp

- **Odtwarza prawie wszystko** – MP3, FLAC, Ogg Vorbis, Opus, AAC / M4A, ALAC, WAV, AIFF, CAF, foldery, M3U / PLS i radio internetowe
- **Naprawdę bez przerw** – ani próbki ciszy między utworami albumu; opcjonalne przenikanie utworów, które nigdy nie tnie albumu
- **Bit w bit przy wzmocnieniu jednostkowym** – ReplayGain, dziesięciopasmowy korektor, limitery true-peak, resampler z ograniczonym pasmem
- **69 wizualizacji** – wszystkie osiemnaście klasycznych z axross, osiem narzędzi analitycznych, 34 generatywne, dziewięć widm i oscyloskopów
- **Zabezpieczone przed błyskami** – każda wizualizacja zmierzona według WCAG 2.3.1 / 2.3.2 i ITU-R BT.1702, strażnik błysków na wyjściu
- **Dziesięć wyglądów, dwanaście motywów** – od nowoczesnego po magnetofon kasetowy i terminal; kontrast sprawdzony według WCAG AA (AAA przy wysokim kontraście)
- **Pokaż na ekranie** – obrazy na pełnym ekranie telewizora lub projektora, dźwięk przeniesiony na jego wyjście HDMI lub DisplayPort
- **Mikser i Bluetooth w środku** – urządzenia i aplikacje serwera dźwięku, parowanie i *Utrzymuj połączenie* dla głośnika
- **Jak w domu na pulpicie** – klawisze multimedialne MPRIS (Linux), jedna instancja, playlista i stan wspólne z axross
- **Podpisane aktualizacje** – najpierw pyta, zanim ich poszuka; Opcje › Sprawdź aktualizacje… instaluje tylko wydanie podpisane kluczem zapisanym w programie

## Szybki start

Pobierz z [wydań](https://github.com/c0decave/axross-amp/releases) (sprawdź poleceniem `sha256sum -c SHA256SUMS --ignore-missing`):

| Platforma | Plik lub polecenie | Uwaga |
|---|---|---|
| Linux x86_64 | `axross-amp-VERSION-x86_64.AppImage` lub `-linux-x86_64.tar.gz` | nadaj AppImage prawo wykonania (`chmod +x`) i uruchom; glibc 2.34+ |
| macOS (universal) | `axross-amp-VERSION-macos-universal.dmg` lub `.tar.gz` | bez notaryzacji: Ustawienia systemowe → Prywatność i ochrona → Otwórz mimo to, jednorazowo |
| Windows x64 | `axross-amp-VERSION-windows-x64.zip` | bez podpisu: SmartScreen zapyta raz |
| crates.io | `cargo install axross-amp` | Linux wymaga `libasound2-dev` i CMake |
| Homebrew | `brew install c0decave/axross/axross-amp` | macOS i Linux, budowany ze źródeł |

Pierwsze uruchomienie:

```sh
axross-amp                                # gra dalej z ostatniej playlisty
axross-amp ~/Music/album/                 # dodaje folder i go odtwarza
axross-amp https://example.org/radio.mp3  # strumień radia internetowego
axross-amp --foreground song.flac         # zostaje w terminalu (-F); inaczej przechodzi w tło
axross-amp --adapters                     # lista kart graficznych, do zgłoszenia błędu
axross-amp --lang=pl                      # język tekstów (de, en, pl, es)
```

Klawisze: Space odtwarza i wstrzymuje, V zmienia wizualizację, D pokazuje obrazy na innym ekranie,
F11 to pełny ekran, Ctrl+Q (⌘Q) kończy program. Wszystkie klawisze i opcje: [Klawisze](docs/KEYS.md).
Aktualizacje przychodzą przez *Opcje › Sprawdź aktualizacje…*, podpisane i samodzielnie sprawdzone:
[Aktualizacje](docs/README-extended_pl.md#aktualizacje).

## Światłoczułość

> **Ostrzeżenie o światłoczułości.** Wizualizacje poruszają się w rytm muzyki i są zabezpieczone przed
> błyskami, czerwonymi błyskami i wzorami, ale nie ma gwarancji, że są bezpieczne dla każdego. Jeśli ty
> lub ktoś, kto patrzy, macie padaczkę albo źle się czujecie, wyłącz je (⚙ → Wyłączone). Domyślny jest
> *spokojny* ruch; *intensywny* pyta wcześniej. Co jest mierzone i czego się nie twierdzi:
> [Światłoczułość](docs/FLASH_SAFETY.md).

## Więcej

- **[Rozszerzony README](docs/README-extended_pl.md)** – przegląd każdego obszaru, z osobną stroną o instalacji, klawiszach, dźwięku, oknie, grafice, Bluetooth, aktualizacjach i budowaniu
- [Wizualizacje](docs/FACES.md) · [Wyglądy](docs/DESIGNS.md) · [Motywy](docs/THEMES.md) · [Pokaż na ekranie](docs/DISPLAY.md) · [Znane ograniczenia](docs/LIMITATIONS.md) · [Dziennik zmian](CHANGELOG.md)
- Budowanie ze źródeł: `cargo build --release` ([Budowanie](docs/README-extended_pl.md#budowanie))
- Błędy i pytania: [GitHub Issues](https://github.com/c0decave/axross-amp/issues) (przy problemach z grafiką wklej wynik `axross-amp --adapters`)

Strony szczegółowe w `docs/` są po angielsku.

Licencja: Apache-2.0, tak jak axross.
