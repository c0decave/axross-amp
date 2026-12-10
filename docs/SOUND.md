# Playback, sound and radio

Back to the [README](../README.md) - the overview: the [extended README](README-extended.md).

## Playback

- **Formats**: MP3, FLAC, Ogg Vorbis, Opus, AAC / M4A, ALAC, WAV, AIFF, CAF; MP4 / MKV
  containers; folders, M3U / PLS playlists, **internet radio** by its http(s) URL.
- **Decoding** by [symphonia](https://github.com/pdeljanov/Symphonia) (Opus by libopus, built
  in). **Output** through [cpal](https://github.com/RustAudio/cpal): PulseAudio / PipeWire or ALSA
  on Linux, CoreAudio on macOS, WASAPI on Windows.
- **Gapless**:
  - the next track is opened before the current one ends and decoded into the same buffer;
  - AAC / ALAC in MP4 are trimmed by their edit list (encoder delay and padding);
  - a seek to the start lands where playing from the start does (an MP3's encoder delay, an
    Opus file's pre-skip dropped).
- **Chained Ogg** (Vorbis, Opus, FLAC; a new link at each song, as Icecast sends it): every
  link plays with its own decoder and rate; an Ogg radio says each song's title; a chained
  file's length is that of all its links and a seek goes into the right link.
- **MP3 without a Xing header** (VBR): its frames are counted, its length is theirs, a seek goes
  to its frame.
- **Damaged files**: a sample that is no number (NaN, infinite) is silence; damage in the middle
  of a file ends the track there.

## Sound

- **Resampling** to the output's rate by a band-limited (windowed-sinc) resampler; 5.1 / 7.1
  downmixed as ITU-R BS.775 has it.
- **ReplayGain**: track or album gain, pre-amp, held below the peak, a gain of its own for
  untagged tracks; Opus R128 gains too. Each track keeps its own ReplayGain in a crossfade.
- **Equalizer**: ten bands with axross's presets and curve.
  - Gains interpolated over the log of the frequency, flat beyond the outer bands.
  - Within half a decibel of axross's for its presets, by shelves and peaks fitted to it -
    without axross's latency and with no level taken off (the output's limiter holds a boost's peaks).
  - The volume curve is axross's.
- **No clicks**: pause, seek, stop, a new track and a dropout's edge fade.
- **Bit for bit at unity gain**: a master peaking just under full scale is not bent.
- **Track limiter**: a track ReplayGain makes louder goes through a look-ahead true-peak
  limiter (-1 dBTP, 4 ms ahead, its gain eased in and out) instead of clipping.
- **Output limiter**, always in the path (4 ms later, bit for bit where it holds nothing back):
  - holds the peaks at -0.3 dBTP wherever the sound may go over full scale - a resampled track,
    two tracks summed in a crossfade, the equalizer raising a band;
  - finds peaks between samples 8x oversampled (a 64-tap windowed sinc; it reads clipped, bright
    masters right where BS.1770's 4x filter reads them up to 0.8 dB low);
  - aims 0.5 dB under its ceiling, holds from 0.3 s before a crossfade; where it holds nothing it
    neither looks nor scans - its cost is a copy.
- **Crossfade** (optional, 1 to 12 s, off by default):
  - its law follows how alike the two tracks are: equal power for unrelated tracks, equal
    amplitude for alike ones (the level stays);
  - never inside an album, which stays gapless: tagged, the album (and album artist) decides;
    untagged, two files of one folder numbered one after the other ("01 ...", "02 ..." or track
    numbers) are an album's; a flat folder of unrelated files fades;
  - the meters count the new track from the fade's middle;
  - masters that go 3-4 dB over full scale between samples are held at the ceiling in a fade at
    ~3 dB of level there (outside the fade they play bit for bit).
- **Fade-in** (optional): a track chosen while another plays fades in over it for a second.
- **Real-time safe**: the output callback takes no lock and allocates nothing (a lock-free ring;
  a test counts its allocations through a real device). Files are read and decoded seconds
  ahead on threads of their own: a slow disk or stalled network share is no dropout.
- **Latency**: a small output buffer is asked for (1024 frames); the position and the pictures
  follow what the speakers play, not what was decoded.
- **Devices**: an output that goes away (a headset switched off) is opened again; a chosen one
  that is not there gives way to the default; without any, nothing pretends to play and the
  window offers Retry.

## Internet radio

- Shows what the station plays now (ICY `StreamTitle`), its name and genre.
- A radio that breaks off is connected again; old SHOUTcast servers (`ICY 200 OK`) play.
- A `.pls` / `.m3u` URL from a radio directory is resolved (only its http(s) entries).
- The network is read on threads of its own: a stalled server holds up nothing (a read gives up
  after 20 s; a stream let go closes its connection at once).
- HLS (`.m3u8` with segments) is not supported and says so.
