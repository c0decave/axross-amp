[English](README-extended.md) | [Deutsch](README-extended_de.md) | [Polski](README-extended_pl.md) | **Español**

# axross-amp – el resumen

La versión corta es el [README](../README_es.md). Esta página da los puntos principales de cada área;
todos los detalles están en la página enlazada al final de cada sección (esas páginas están en inglés).

## Contenido

- [Instalación](#instalación) – archivos de las versiones, qué necesita cada sistema
- [Fotosensibilidad](#fotosensibilidad)
- [Uso](#uso) – línea de órdenes, inicio desde una terminal, teclas, salir, idioma
- [Funciones](#funciones) – reproducción, sonido, radio, ventana, lista, escritorio, mezclador, estado compartido
- [Gráficos](#gráficos) – elección de GPU, variables, portátiles con dos GPU
- [Bluetooth: Mantener conectado](#bluetooth-mantener-conectado)
- [Registros e informes de fallos](#registros-e-informes-de-fallos)
- [Actualizaciones](#actualizaciones)
- [Compilación](#compilación)
- [Estado](#estado)
- [Pruebas](#pruebas)
- [Todas las páginas](#todas-las-páginas)
- [Licencia](#licencia)

![La ventana](window.png)

<sub>Cómo se hacen las imágenes: [Compilar y probar](BUILDING.md#pictures).</sub>

## Instalación

- **Versiones**: un AppImage y un tar.gz para Linux x86_64, un `.dmg` universal y tar.gz para macOS,
  un zip para Windows x64; cada uno comprobado con `SHA256SUMS`.
- **Además**: `cargo install axross-amp` o `brew install c0decave/axross/axross-amp`.
- **Linux** necesita glibc 2.34+, ALSA y Vulkan u OpenGL; PulseAudio / PipeWire se hablan de forma nativa.
- **Las compilaciones para macOS y Windows** no están firmadas: en macOS, una vez, Privacidad y seguridad →
  Abrir de todos modos; SmartScreen pregunta una vez.

Cada archivo, cada biblioteca, por sistema: [Instalación](INSTALL.md).

## Fotosensibilidad

> **Aviso de fotosensibilidad.** Las visualizaciones se mueven con la música. Están calmadas en su origen y
> protegidas a la salida contra destellos, destellos rojos y patrones (WCAG 2.3.1 / 2.3.2, ITU-R BT.1702),
> pero no se garantiza que sean seguras para todo el mundo. Si tú o alguien que mire tiene epilepsia o se
> siente mal, desactiva las imágenes (⚙ → Desactivado). El movimiento *tranquilo* es el predeterminado;
> *intenso* pregunta antes.

- Qué se mide y qué no se afirma: [Fotosensibilidad](FLASH_SAFETY.md).
- Lo que cuesta el guardián de destellos en algunas visualizaciones a 60 fotogramas por segundo: [Limitaciones conocidas](LIMITATIONS.md).

## Uso

```sh
axross-amp                          # la última lista
axross-amp ~/Music/album/           # añade una carpeta y la reproduce
axross-amp --foreground song.flac   # se queda en la terminal (-F)
axross-amp --lang pl                # polaco (de, en, pl, es)
```

- **Desde una terminal** pasa a segundo plano (Linux, macOS); un inicio fallido imprime las últimas
  líneas del registro.
- **Un solo reproductor**: un segundo inicio le pasa sus archivos; `--new-instance` inicia otro.
- **Teclas principales**: Space reproducir / pausa, ← / → avanzar o retroceder, V siguiente visualización,
  D mostrar en una pantalla, F11 pantalla completa, Ctrl+F filtro.
- **Salir**: ⚙ → Salir o Ctrl+Q (⌘Q) en cada pestaña; pregunta antes mientras se descarga una actualización.
- **Idioma**: alemán, inglés, polaco y español. Vale lo primero que haya: `--lang=xx`, la variable
  `AXROSS_LANG`, *Opciones › Idioma*, el idioma del sistema, alemán. Los registros siguen en inglés.

Cada opción y tecla, la ruta del registro, salir en macOS: [Teclas y línea de órdenes](KEYS.md).

## Funciones

### Reproducción y sonido

- **Reproduce** MP3, FLAC, Ogg Vorbis, Opus, AAC / M4A, ALAC, WAV, AIFF, CAF, carpetas, M3U / PLS
  y radio por internet.
- **Sin pausas**, también Ogg encadenado; ReplayGain (y Opus R128) con limitador de pico real.
- **Ecualizador** con las diez bandas y los preajustes de axross; fundido cruzado opcional (de 1 a 12 s), nunca
  dentro de un álbum.
- **Salida segura en tiempo real**: sin bloqueos ni asignaciones; los archivos se leen con segundos de adelanto.
- **Radio por internet**: títulos ICY, reconexión, URL `.pls` / `.m3u`; HLS no es compatible.

Formatos, limitadores, fundido cruzado, dispositivos, radio: [Reproducción, sonido y radio](SOUND.md).

### La ventana y la lista

- **Construida en torno a la imagen**: la carátula tiñe la tarjeta y da el acento (contraste WCAG mantenido);
  las pistas sin carátula reciben una de 100 hechas en código.
- **69 visualizaciones** en cuatro grupos: [Visualizaciones](FACES.md); en un monitor propio:
  [Mostrar en pantalla](DISPLAY.md).
- **Doce temas** ([Temas](THEMES.md)) y **diez diseños** ([Diseños](DESIGNS.md)).
- **Lista**: aleatorio, repetir, filtro, ordenar, reproducir a continuación, deshacer, cabeceras de álbum,
  temporizador de apagado; como máximo 10 000 pistas.
- **Escritorio de Linux**: MPRIS 2 (teclas multimedia, menú de sonido, pantalla de bloqueo).
- **Pestaña Mezclador**: los dispositivos, aplicaciones y perfiles de tarjeta del servidor de sonido mediante `pactl`.
- **Compartido con axross**: lista, posición, volumen, visualización y ecualizador; cada programa continúa
  donde lo dejó el otro.

Disposición, carátulas, scripts, lista, MPRIS, mezclador, archivos compartidos:
[La ventana, la lista, el escritorio y el mezclador](PLAYER.md).

![Nada que reproducir: la zona para soltar](empty.png)

## Gráficos

- Los dibuja la GPU mediante wgpu.
- **Opciones › Gráficos**: *Automático*, *Ahorro de energía*, *Alto rendimiento*; se aplica en el próximo inicio.
- **Automático** toma la GPU integrada en un equipo con batería y la dedicada en uno sin ella.
- `WGPU_BACKEND`, `WGPU_ADAPTER_NAME`, `WGPU_POWER_PREF`, `AMP_GPU_SHADERS` deciden en su lugar.
- En portátiles con dos GPU (Optimus, PRIME) se pide la dedicada antes de que empiecen los gráficos.
- `axross-amp --adapters` lista lo que encontró; pégalo en un informe de error.

Variables, portátiles con dos GPU, el cargador de Vulkan: [Gráficos](GRAPHICS.md).

## Bluetooth: Mantener conectado

- **Pestaña Bluetooth** (Linux, BlueZ): buscar, emparejar, confiar, conectar, olvidar; *Usar como salida de audio*.
- **Mantener conectado** mantiene un altavoz o unos auriculares emparejados conectados y despiertos; desactivado por defecto, por dispositivo.
- **Reconecta** tras una caída (1 s, 2 s, 4 s ... con como máximo 60 s entre intentos).
- **Respeta una desconexión** hecha por el usuario aquí o en otro sitio; BlueZ 5.83+ dice cuál fue.
- **No puede mantener despierto** un altavoz cuyo firmware se apaga con el silencio.

Qué hace, cuándo deja en paz al dispositivo, lo que cuesta: [Bluetooth](BLUETOOTH.md).

![La pestaña Bluetooth](bluetooth.png)

## Registros e informes de fallos

- **Registro**: `axross-amp.log` en `~/.local/state/axross-amp/logs/` (macOS `~/Library/Logs/axross-amp/`,
  Windows `%LOCALAPPDATA%\axross-amp\logs\`); `--debug` escribe más, también en la terminal.
- **crash.log** al lado: cada inicio, cada pánico con su pila.
- **Un bloqueo**: `kill -USR1 <pid>` escribe allí cada hilo y el reproductor sigue (Windows: un evento con
  nombre); el guardián de la ventana escribe por sí solo un volcado tras 5 s sin respuesta.
- Privado (0600), sin contenido de archivos ni texto escrito; adjunta `crash.log` a un informe de error.

Rutas, el volcado, el guardián, leer una pila: [Registros e informes de fallos](LOGS.md).

## Actualizaciones

*Opciones › Buscar actualizaciones…* pregunta a GitHub por la última versión y, si es más nueva, ofrece
*Descargar e instalar*.

- **Pregunta antes**: nada va a GitHub antes de que respondas *Siempre*, *Sí* o *No*.
- **Cuatro ajustes**: Preguntar antes (el predeterminado), Desactivadas, Avisar cuando haya una, Descargar e instalar por sí mismas.
- **Busca** al iniciar y una vez al día, si lo permites; nunca en una red sin conexión ni de datos medidos.
- **Comprobado** antes de reemplazar nada: solo los hosts de GitHub, un `SHA256SUMS` firmado
  (Ed25519, una clave fijada), tamaño y SHA-256, una ejecución de `--self-test`.
- **Fácil de deshacer**: el programa antiguo se conserva hasta que el nuevo haya funcionado un minuto; un
  inicio fallido lo vuelve a poner.
- `AXROSS_AMP_NO_UPDATE_CHECK=1` mantiene desactivadas las comprobaciones en segundo plano.

Cada comprobación y paso: [Actualizaciones](UPDATES.md). Cómo se firma una versión: [Publicar versiones](RELEASING.md).

## Compilación

```sh
cargo build --release               # target/release/axross-amp
cargo test
```

- **Linux** necesita `libasound2-dev` y CMake (para libopus).
- La prueba de la ventana necesita un dispositivo Vulkan; lavapipe de Mesa funciona sin GPU.

Entrada de escritorio, iconos, imágenes: [Compilar y probar](BUILDING.md).

## Estado

La reescritura en Rust del `axross-amp` de Python (extraído de [axross](https://github.com/c0decave/axross)
con `scripts/export_standalone.py amp`).

- **Conservado**: las tres pestañas de la versión de Python y las funciones de su reproductor, salvo las que se nombran abajo.
- **Añadido**: reproducción sin pausas, ReplayGain, MPRIS, títulos ICY y radios que reconectan, un filtro de la lista
  y ordenación, lectura de títulos y duraciones en segundo plano, detalles de la pista.
- **Solo en el panel Bluetooth de axross**: el mapa de dispositivos por distancia, el registro de presencia, capturas HCI,
  detalles GATT, pruebas de conexión, manejar una memoria USB directamente (Bumble).
- **Omitido a propósito**:
  - velocidad de reproducción y bucles A-B, letras y scrobbling (tampoco en axross);
  - una visualización en una ventana propia (la cubren la pantalla completa y la vista grande);
  - la comprobación de axross de que la tarjeta de sonido reproduce a su ritmo; el tema y el idioma de su sesión;
  - pistas arrastradas desde los paneles remotos de axross.
- **macOS y Windows**: la pestaña Bluetooth remite a los ajustes del sistema (BlueZ es de Linux), sin MPRIS
  (las teclas multimedia necesitarían las API de la plataforma); la pestaña Mezclador necesita `pactl` (Linux, o
  un PulseAudio en otro sitio).
- **Límites conocidos** (el backend PulseAudio de cpal, radio HLS, renderizadores por software, el ritmo y las
  notas graves): [Limitaciones conocidas](LIMITATIONS.md#known-limits).

## Pruebas

- `cargo test` funciona en todas partes: la ventana sin pantalla, el motor muestra a muestra, MPRIS en un
  `dbus-daemon` privado.
- Visualizaciones, shaders y medidores de sonoridad se miden con señales conocidas (EBU Tech 3341 / 3342).
- El mezclador, Bluetooth y el estado compartido se ejecutan contra los simulados de axross y Python cuando están.
- Los cuatro idiomas: los catálogos están completos, cada carácter tiene glifo, ningún texto está escrito en el
  código y la ventana cabe en su tamaño predeterminado en cada idioma (`tests/i18n.rs`).

Qué comprueba cada área, qué no se cubre: [Compilar y probar](BUILDING.md#tests).

## Todas las páginas

| Página | Qué contiene |
|---|---|
| [Instalación](INSTALL.md) | archivos de las versiones, necesidades por sistema, firma |
| [Teclas y línea de órdenes](KEYS.md) | opciones, inicio desde la terminal, cada tecla, salir |
| [Reproducción, sonido y radio](SOUND.md) | formatos, sin pausas, ReplayGain, limitadores, fundido cruzado, radio |
| [La ventana, la lista, el escritorio y el mezclador](PLAYER.md) | disposición, carátulas, lista, MPRIS, mezclador, archivos compartidos |
| [Visualizaciones](FACES.md) · [Diseños](DESIGNS.md) · [Temas](THEMES.md) | visualizaciones, disposiciones, colores |
| [Mostrar en pantalla](DISPLAY.md) | las imágenes en otro monitor |
| [Gráficos](GRAPHICS.md) | elección de GPU, variables, portátiles con dos GPU |
| [Bluetooth](BLUETOOTH.md) | la pestaña, Mantener conectado |
| [Registros e informes de fallos](LOGS.md) | archivos de registro, crash.log, volcados de hilos, el guardián |
| [Actualizaciones](UPDATES.md) | ajustes, comprobaciones y pasos del actualizador |
| [Compilar y probar](BUILDING.md) | compilación, entrada de escritorio, pruebas, imágenes |
| [Fotosensibilidad](FLASH_SAFETY.md) | el guardián de destellos, qué se mide |
| [Limitaciones conocidas](LIMITATIONS.md) | lo que no está hecho o no está medido |
| [Publicar versiones](RELEASING.md) | cómo se compila y firma una versión |
| [Registro de cambios](../CHANGELOG.md) | cada versión |

## Licencia

Apache-2.0, como axross.
