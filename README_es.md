[English](README.md) | [Deutsch](README_de.md) | [Polski](README_pl.md) | **Español**

# axross-amp

El reproductor multimedia de axross como programa propio, escrito en Rust: reproducción sin pausas,
un ecualizador de diez bandas, 69 visualizaciones y radio por internet, con el mezclador del sistema
y Bluetooth integrados. Linux, macOS y Windows.

![La ventana](docs/window.png)

<table>
  <tr>
    <td><img src="docs/designs.png" alt="Los diez diseños"></td>
    <td><img src="docs/themes.png" alt="Los doce temas"></td>
    <td><img src="docs/faces-classic.png" alt="Las visualizaciones clásicas"></td>
    <td><img src="docs/faces-generative.png" alt="Las visualizaciones generativas"></td>
  </tr>
  <tr>
    <td><img src="docs/faces-analysis.png" alt="Las visualizaciones de análisis"></td>
    <td><img src="docs/faces-spectral.png" alt="Las visualizaciones espectrales"></td>
    <td><img src="docs/mixer.png" alt="La pestaña Mezclador"></td>
    <td><img src="docs/bluetooth.png" alt="La pestaña Bluetooth"></td>
  </tr>
</table>

El programa habla español, inglés, alemán y polaco: toma el idioma del sistema (y alemán si no es ninguno de
los cuatro). Puedes cambiarlo con `--lang=xx`, la variable `AXROSS_LANG` u *Opciones › Idioma*
(en ese orden vale lo primero).

<table>
  <tr>
    <td><img src="docs/screenshots/window-es.png" alt="La ventana en español"></td>
    <td><img src="docs/screenshots/options-es.png" alt="Opciones en español"></td>
  </tr>
</table>

## Por qué axross-amp

- **Reproduce casi todo** – MP3, FLAC, Ogg Vorbis, Opus, AAC / M4A, ALAC, WAV, AIFF, CAF, carpetas, M3U / PLS y radio por internet
- **De verdad sin pausas** – ni una muestra de silencio entre las pistas de un álbum; un fundido cruzado opcional que nunca corta un álbum
- **Bit a bit con ganancia unidad** – ReplayGain, un ecualizador de diez bandas, limitadores de pico real, un remuestreador de banda limitada
- **69 visualizaciones** – las dieciocho clásicas de axross, ocho herramientas de análisis, 34 generativas, nueve espectros y osciloscopios
- **Protegidas contra destellos** – cada visualización medida según WCAG 2.3.1 / 2.3.2 e ITU-R BT.1702, un guardián de destellos a la salida
- **Diez diseños, doce temas** – de Moderno a Pletina de casete y Terminal; contraste comprobado según WCAG AA (AAA en alto contraste)
- **Mostrar en pantalla** – las imágenes a pantalla completa en un televisor o proyector, con el sonido movido a su salida HDMI o DisplayPort
- **Mezclador y Bluetooth integrados** – los dispositivos y aplicaciones del servidor de sonido, emparejamiento y *Mantener conectado* para un altavoz
- **En casa en el escritorio** – teclas multimedia MPRIS (Linux), una sola instancia, la lista y el estado compartidos con axross
- **Actualizaciones firmadas** – pregunta antes de buscarlas; Opciones › Buscar actualizaciones… solo instala una versión firmada con la clave fijada en el programa

## Inicio rápido

Descarga desde las [versiones](https://github.com/c0decave/axross-amp/releases) (comprueba con `sha256sum -c SHA256SUMS --ignore-missing`):

| Plataforma | Archivo u orden | Nota |
|---|---|---|
| Linux x86_64 | `axross-amp-VERSION-x86_64.AppImage` o `-linux-x86_64.tar.gz` | da permiso de ejecución al AppImage (`chmod +x`) y ejecútalo; glibc 2.34+ |
| macOS (universal) | `axross-amp-VERSION-macos-universal.dmg` o `.tar.gz` | sin notarizar: Ajustes del Sistema → Privacidad y seguridad → Abrir de todos modos, una vez |
| Windows x64 | `axross-amp-VERSION-windows-x64.zip` | sin firmar: SmartScreen pregunta una vez |
| crates.io | `cargo install axross-amp` | Linux necesita `libasound2-dev` y CMake |
| Homebrew | `brew install c0decave/axross/axross-amp` | macOS y Linux, compilado desde el código fuente |

Primer arranque:

```sh
axross-amp                                # sigue con la última lista
axross-amp ~/Music/album/                 # añade una carpeta y la reproduce
axross-amp https://example.org/radio.mp3  # una emisión de radio por internet
axross-amp --foreground song.flac         # se queda en la terminal (-F); si no, pasa a segundo plano
axross-amp --adapters                     # lista los adaptadores gráficos, para un informe de error
axross-amp --lang=pl                      # el idioma de los textos (de, en, pl, es)
```

Teclas: Space reproduce y pausa, V cambia la visualización, D muestra las imágenes en otra pantalla,
F11 es pantalla completa, Ctrl+Q (⌘Q) sale. Todas las teclas y opciones: [Teclas](docs/KEYS.md).
Las actualizaciones llegan por *Opciones › Buscar actualizaciones…*, firmadas y autoprobadas:
[Actualizaciones](docs/README-extended_es.md#actualizaciones).

## Fotosensibilidad

> **Aviso de fotosensibilidad.** Las visualizaciones se mueven con la música y están protegidas contra
> destellos, destellos rojos y patrones, pero no se garantiza que sean seguras para todo el mundo. Si tú o
> alguien que mire tiene epilepsia o se siente mal, desactívalas (⚙ → Desactivado). El movimiento
> *tranquilo* es el predeterminado; *intenso* pregunta antes. Qué se mide y qué no se afirma:
> [Fotosensibilidad](docs/FLASH_SAFETY.md).

## Más

- **[README ampliado](docs/README-extended_es.md)** – el resumen de cada área, con una página para instalación, teclas, sonido, la ventana, gráficos, Bluetooth, actualizaciones y compilación
- [Visualizaciones](docs/FACES.md) · [Diseños](docs/DESIGNS.md) · [Temas](docs/THEMES.md) · [Mostrar en pantalla](docs/DISPLAY.md) · [Limitaciones conocidas](docs/LIMITATIONS.md) · [Registro de cambios](CHANGELOG.md)
- Compilar desde el código fuente: `cargo build --release` ([Compilación](docs/README-extended_es.md#compilación))
- Errores y preguntas: [GitHub Issues](https://github.com/c0decave/axross-amp/issues) (para problemas gráficos, pega la salida de `axross-amp --adapters`)

Las páginas detalladas de `docs/` están en inglés.

Licencia: Apache-2.0, como axross.
