[English](README-extended.md) | [Deutsch](README-extended_de.md) | **Polski** | [Español](README-extended_es.md)

# axross-amp – przegląd

Wersja skrócona to [README](../README_pl.md). Ta strona podaje najważniejsze punkty każdego obszaru;
wszystkie szczegóły są na stronie podlinkowanej na końcu każdej sekcji (te strony są po angielsku).

## Spis treści

- [Instalacja](#instalacja) – pliki wydań, czego potrzebuje każdy system
- [Światłoczułość](#światłoczułość)
- [Użycie](#użycie) – wiersz poleceń, uruchamianie z terminala, klawisze, zamykanie, język
- [Funkcje](#funkcje) – odtwarzanie, dźwięk, radio, okno, playlista, pulpit, mikser, wspólny stan
- [Grafika](#grafika) – wybór karty graficznej, zmienne, laptopy z dwiema kartami
- [Bluetooth: Utrzymuj połączenie](#bluetooth-utrzymuj-połączenie)
- [Dzienniki i raporty awarii](#dzienniki-i-raporty-awarii)
- [Aktualizacje](#aktualizacje)
- [Budowanie](#budowanie)
- [Stan](#stan)
- [Testy](#testy)
- [Wszystkie strony](#wszystkie-strony)
- [Licencja](#licencja)

![Okno](window.png)

<sub>Jak powstają obrazy: [Budowanie i testowanie](BUILDING.md#pictures).</sub>

## Instalacja

- **Wydania**: AppImage i tar.gz dla Linuksa x86_64, uniwersalny `.dmg` i tar.gz dla macOS,
  zip dla Windows x64 – każdy sprawdzany przez `SHA256SUMS`.
- **Poza tym**: `cargo install axross-amp` lub `brew install c0decave/axross/axross-amp`.
- **Linux** wymaga glibc 2.34+, ALSA oraz Vulkan lub OpenGL; PulseAudio / PipeWire obsługiwane są natywnie.
- **Wersje dla macOS i Windows** nie są podpisane: w macOS jednorazowo Prywatność i ochrona → Otwórz mimo to;
  SmartScreen pyta raz.

Każdy plik, każda biblioteka, dla każdego systemu: [Instalacja](INSTALL.md).

## Światłoczułość

> **Ostrzeżenie o światłoczułości.** Wizualizacje poruszają się w rytm muzyki. Są uspokojone u źródła i
> zabezpieczone na wyjściu przed błyskami, czerwonymi błyskami i wzorami (WCAG 2.3.1 / 2.3.2, ITU-R BT.1702),
> ale nie ma gwarancji, że są bezpieczne dla każdego. Jeśli ty lub ktoś, kto patrzy, macie padaczkę albo źle
> się czujecie, wyłącz obrazy (⚙ → Wyłączone). Domyślny jest *spokojny* ruch; *intensywny* pyta wcześniej.

- Co jest mierzone i czego się nie twierdzi: [Światłoczułość](FLASH_SAFETY.md).
- Koszt strażnika błysków przy niektórych wizualizacjach przy 60 klatkach na sekundę: [Znane ograniczenia](LIMITATIONS.md).

## Użycie

```sh
axross-amp                          # ostatnia playlista
axross-amp ~/Music/album/           # dodaje folder i go odtwarza
axross-amp --foreground song.flac   # zostaje w terminalu (-F)
axross-amp --lang pl                # polski (de, en, pl, es)
```

- **Z terminala** odtwarzacz przechodzi w tło (Linux, macOS); nieudane uruchomienie wypisuje ostatnie
  wiersze dziennika.
- **Jeden odtwarzacz**: drugie uruchomienie przekazuje swoje pliki; `--new-instance` uruchamia kolejny.
- **Główne klawisze**: Space odtwarzanie / pauza, ← / → przewijanie, V następna wizualizacja, D pokaż na ekranie,
  F11 pełny ekran, Ctrl+F filtr.
- **Zamykanie**: ⚙ → Zakończ lub Ctrl+Q (⌘Q) na każdej karcie; pyta wcześniej, gdy trwa pobieranie aktualizacji.
- **Język**: niemiecki, angielski, polski i hiszpański. Obowiązuje pierwsze z kolei: `--lang=xx`, zmienna
  `AXROSS_LANG`, *Opcje › Język*, język systemu, niemiecki. Dzienniki pozostają po angielsku.

Każda opcja i klawisz, ścieżka dziennika, zamykanie w macOS: [Klawisze i wiersz poleceń](KEYS.md).

## Funkcje

### Odtwarzanie i dźwięk

- **Odtwarza** MP3, FLAC, Ogg Vorbis, Opus, AAC / M4A, ALAC, WAV, AIFF, CAF, foldery, M3U / PLS
  i radio internetowe.
- **Bez przerw**, także łańcuchowy Ogg; ReplayGain (i Opus R128) z limiterem true-peak.
- **Korektor** z dziesięcioma pasmami i ustawieniami z axross; opcjonalne przenikanie utworów (od 1 do 12 s), nigdy
  wewnątrz albumu.
- **Wyjście bezpieczne dla czasu rzeczywistego**: bez blokad i alokacji; pliki czytane są z wyprzedzeniem o sekundy.
- **Radio internetowe**: tytuły ICY, ponowne łączenie, adresy `.pls` / `.m3u`; HLS nie jest obsługiwany.

Formaty, limitery, przenikanie, urządzenia, radio: [Odtwarzanie, dźwięk i radio](SOUND.md).

### Okno i playlista

- **Zbudowane wokół obrazu**: okładka barwi kartę i daje akcent (kontrast WCAG zachowany); utwory bez okładki
  dostają jedną ze 100 wytworzonych w kodzie.
- **69 wizualizacji** w czterech grupach: [Wizualizacje](FACES.md); na osobnym monitorze:
  [Pokaż na ekranie](DISPLAY.md).
- **Dwanaście motywów** ([Motywy](THEMES.md)) i **dziesięć wyglądów** ([Wyglądy](DESIGNS.md)).
- **Playlista**: losowo, powtarzanie, filtr, sortowanie, odtwórz jako następny, cofnij, nagłówki albumów,
  wyłącznik czasowy; najwyżej 10 000 utworów.
- **Pulpit Linuksa**: MPRIS 2 (klawisze multimedialne, menu dźwięku, ekran blokady).
- **Karta Mikser**: urządzenia, aplikacje i profile kart serwera dźwięku przez `pactl`.
- **Wspólne z axross**: playlista, pozycja, głośność, wizualizacja i korektor – każdy program podejmuje tam,
  gdzie skończył drugi.

Układ, okładki, skrypty, playlista, MPRIS, mikser, wspólne pliki:
[Okno, playlista, pulpit i mikser](PLAYER.md).

![Nic do odtwarzania: strefa upuszczania](empty.png)

## Grafika

- Rysuje karta graficzna przez wgpu.
- **Opcje › Grafika**: *Automatycznie*, *Oszczędzanie energii*, *Wysoka wydajność*; od następnego uruchomienia.
- **Automatycznie** wybiera kartę zintegrowaną na urządzeniu z baterią, a dedykowaną bez baterii.
- `WGPU_BACKEND`, `WGPU_ADAPTER_NAME`, `WGPU_POWER_PREF`, `AMP_GPU_SHADERS` rozstrzygają zamiast tego.
- W laptopach z dwiema kartami (Optimus, PRIME) o dedykowaną prosi się, zanim zacznie się grafika.
- `axross-amp --adapters` wypisuje, co znaleziono – wklej to do zgłoszenia błędu.

Zmienne, laptopy z dwiema kartami, loader Vulkan: [Grafika](GRAPHICS.md).

## Bluetooth: Utrzymuj połączenie

- **Karta Bluetooth** (Linux, BlueZ): skanowanie, parowanie, zaufanie, łączenie, zapominanie; *Użyj jako wyjścia audio*.
- **Utrzymuj połączenie** trzyma sparowany głośnik lub zestaw słuchawkowy połączony i obudzony; domyślnie wyłączone, dla każdego urządzenia.
- **Łączy ponownie** po zerwaniu (1 s, 2 s, 4 s ... w odstępach najwyżej 60 s).
- **Szanuje rozłączenie** wykonane przez użytkownika tutaj lub gdzie indziej; BlueZ 5.83+ mówi, które to było.
- **Nie utrzyma obudzonego** głośnika, którego oprogramowanie wyłącza się przy ciszy.

Co robi, kiedy zostawia urządzenie w spokoju, ile kosztuje: [Bluetooth](BLUETOOTH.md).

![Karta Bluetooth](bluetooth.png)

## Dzienniki i raporty awarii

- **Dziennik**: `axross-amp.log` w `~/.local/state/axross-amp/logs/` (macOS `~/Library/Logs/axross-amp/`,
  Windows `%LOCALAPPDATA%\axross-amp\logs\`); `--debug` zapisuje więcej, także w terminalu.
- **crash.log** obok: każde uruchomienie, każda panika wraz ze stosem.
- **Zawieszenie**: `kill -USR1 <pid>` zapisuje tam każdy wątek, a odtwarzacz działa dalej (Windows: nazwane
  zdarzenie); strażnik okna zapisuje po 5 s bez odpowiedzi jeden zrzut samodzielnie.
- Prywatne (0600), bez zawartości plików i wpisywanego tekstu; dołącz `crash.log` do zgłoszenia błędu.

Ścieżki, zrzut, strażnik, czytanie stosu: [Dzienniki i raporty awarii](LOGS.md).

## Aktualizacje

*Opcje › Sprawdź aktualizacje…* pyta GitHub o najnowsze wydanie i, gdy jest nowsze, proponuje
*Pobierz i zainstaluj*.

- **Najpierw pyta**: nic nie trafia do GitHuba, zanim odpowiesz *Zawsze*, *Tak* lub *Nie*.
- **Cztery ustawienia**: Najpierw pytaj (domyślnie), Wyłączone, Powiadom, gdy wyjdzie, Pobieraj i instaluj samodzielnie.
- **Sprawdza** przy uruchomieniu i raz dziennie, jeśli pozwolisz; nigdy w sieci offline ani taryfowej.
- **Sprawdzone** przed podmianą czegokolwiek: tylko hosty GitHuba, podpisany `SHA256SUMS`
  (Ed25519, zapisany klucz), rozmiar i SHA-256, uruchomienie `--self-test`.
- **Bezpieczne do cofnięcia**: stary program zostaje, aż nowy działa przez minutę; nieudane uruchomienie
  go przywraca.
- `AXROSS_AMP_NO_UPDATE_CHECK=1` wyłącza sprawdzanie w tle.

Każde sprawdzenie i krok: [Aktualizacje](UPDATES.md). Jak podpisuje się wydanie: [Wydawanie](RELEASING.md).

## Budowanie

```sh
cargo build --release               # target/release/axross-amp
cargo test
```

- **Linux** wymaga `libasound2-dev` i CMake (dla libopus).
- Test okna wymaga urządzenia Vulkan; lavapipe z Mesa działa bez karty graficznej.

Wpis pulpitu, ikony, obrazy: [Budowanie i testowanie](BUILDING.md).

## Stan

Przepisanie na Rust pythonowego `axross-amp` (wydzielonego z [axross](https://github.com/c0decave/axross)
skryptem `scripts/export_standalone.py amp`).

- **Zachowane**: trzy karty wersji w Pythonie i funkcje jej odtwarzacza, poza wymienionymi niżej.
- **Dodane**: odtwarzanie bez przerw, ReplayGain, MPRIS, tytuły ICY i ponownie łączące się radia, filtr playlisty
  i sortowanie, czytanie tytułów i długości w tle, szczegóły utworu.
- **Tylko w panelu Bluetooth axross**: mapa urządzeń według odległości, dziennik obecności, strumienie przechwytywania HCI,
  szczegóły GATT, testy połączeń, obsługa pamięci USB bezpośrednio (Bumble).
- **Pominięte celowo**:
  - prędkość odtwarzania i pętle A-B, teksty piosenek i scrobbling (w axross też ich nie ma);
  - wizualizacja w osobnym oknie (pokrywają to pełny ekran i duży widok);
  - sprawdzanie w axross, czy karta dźwiękowa gra w swoim tempie; motyw i język sesji axross;
  - utwory przeciągnięte ze zdalnych paneli axross.
- **macOS i Windows**: karta Bluetooth odsyła do ustawień systemu (BlueZ jest z Linuksa), brak MPRIS
  (klawisze multimedialne wymagałyby API platformy); karta Mikser wymaga `pactl` (Linux lub PulseAudio gdzie indziej).
- **Znane ograniczenia** (backend PulseAudio w cpal, radio HLS, renderery programowe, rytm i niskie tony):
  [Znane ograniczenia](LIMITATIONS.md#known-limits).

## Testy

- `cargo test` działa wszędzie: okno bez ekranu, silnik próbka po próbce, MPRIS na prywatnym `dbus-daemon`.
- Wizualizacje, shadery i mierniki głośności są mierzone na znanych sygnałach (EBU Tech 3341 / 3342).
- Mikser, Bluetooth i wspólny stan działają na atrapach axross i Pythonie, gdy są dostępne.
- Cztery języki: katalogi są kompletne, każdy znak ma glif, żaden tekst nie stoi w kodzie, a okno mieści się
  w domyślnym rozmiarze w każdym języku (`tests/i18n.rs`).

Co sprawdza każdy obszar, czego nie obejmuje: [Budowanie i testowanie](BUILDING.md#tests).

## Wszystkie strony

| Strona | Co zawiera |
|---|---|
| [Instalacja](INSTALL.md) | pliki wydań, wymagania systemów, podpisywanie |
| [Klawisze i wiersz poleceń](KEYS.md) | opcje, uruchamianie z terminala, każdy klawisz, zamykanie |
| [Odtwarzanie, dźwięk i radio](SOUND.md) | formaty, bez przerw, ReplayGain, limitery, przenikanie, radio |
| [Okno, playlista, pulpit i mikser](PLAYER.md) | układ, okładki, playlista, MPRIS, mikser, wspólne pliki |
| [Wizualizacje](FACES.md) · [Wyglądy](DESIGNS.md) · [Motywy](THEMES.md) | wizualizacje, układy, kolory |
| [Pokaż na ekranie](DISPLAY.md) | obrazy na innym monitorze |
| [Grafika](GRAPHICS.md) | wybór karty, zmienne, laptopy z dwiema kartami |
| [Bluetooth](BLUETOOTH.md) | karta, Utrzymuj połączenie |
| [Dzienniki i raporty awarii](LOGS.md) | pliki dziennika, crash.log, zrzuty wątków, strażnik |
| [Aktualizacje](UPDATES.md) | ustawienia, sprawdzenia i kroki aktualizatora |
| [Budowanie i testowanie](BUILDING.md) | budowanie, wpis pulpitu, testy, obrazy |
| [Światłoczułość](FLASH_SAFETY.md) | strażnik błysków, co jest mierzone |
| [Znane ograniczenia](LIMITATIONS.md) | czego nie zrobiono lub nie zmierzono |
| [Wydawanie](RELEASING.md) | jak wydanie jest budowane i podpisywane |
| [Dziennik zmian](../CHANGELOG.md) | każda wersja |

## Licencja

Apache-2.0, tak jak axross.
