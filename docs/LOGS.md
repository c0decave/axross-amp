# Logs and crash reports

Back to the [README](../README.md) - the overview: the [extended README](README-extended.md).

## Where

| | |
|---|---|
| Linux | `~/.local/state/axross-amp/logs/` (`$XDG_STATE_HOME/axross-amp/logs/` when that is set) |
| macOS | `~/Library/Logs/axross-amp/` |
| Windows | `%LOCALAPPDATA%\axross-amp\logs\` |

- `axross-amp.log` - what the program does; `--debug` writes more, also to the terminal (and
  keeps the player there, as `--foreground` does). Five files of at most 5 MB
  (`axross-amp.log.1` … `.4`).
- `crash.log` - a line for every start (version, process id, time, platform), every panic with
  its place and stack, and the thread dumps below. It moves to `crash.log.1` at 1 MB.
- Readable by you only (0600). No file contents, typed text, messages or passwords: thread
  names, the program's own step names and code addresses; the home folder is written as `~`.
- `~/.cache/axross-amp/detached.log` (macOS `~/Library/Caches/axross-amp/detached.log`) is
  another file: what a start from a terminal said while it went to the background.

## The window hangs?

Write every thread into `crash.log`; the program goes on:

```sh
kill -USR1 <pid>        # Linux, macOS; pgrep -f axross-amp lists the pids
```

- The window's thread comes with its stack; the program's other threads with their names, their
  steps (`phases:`) and what the system says they wait on; threads of libraries likewise.
- Only the window's thread is interrupted for its stack, so no other thread's work is disturbed
  (macOS: every thread's stack, read while it is held for a moment).
- **Windows**, in PowerShell - the line from crash.log's start line of that run (every thread by
  name, without stacks):

  ```powershell
  [System.Threading.EventWaitHandle]::OpenExisting('Local\axross-amp-diag-<pid>').Set()
  ```

## The watchdog

- When the window stops answering - a frame that does not end for 5 seconds, or, after 5 quiet
  seconds, a frame asked for that does not come within 5 more - the program writes one such dump
  by itself and a warning to the log; once per hang.
- `AXROSS_DIAG_STALL_SECS=N` changes the 5 seconds (`0`: off).
- Its cost: an idle window draws one frame every 5 seconds (the one asked for). On a GPU that is
  nothing to speak of; on a software renderer (llvmpipe) it is about one frame's CPU time per
  5 s.
- A program stopped (Ctrl+Z, a debugger) is not taken for a hang; watching ends when the window
  closes.

## Reading a stack

- The release programs carry no symbol names, so a stack shows `axross-amp+0x1a2b3c`.
- Those offsets match a build of the same version with `CARGO_PROFILE_RELEASE_STRIP=false`;
  `addr2line -f -C -e <that build> 0x1a2b3c` (Linux) or `atos` (macOS) names the functions.
- The step names (`phases: frame > ui > …`) usually say enough without that.
- Please attach `crash.log` to a bug report about a hang or a crash.

The module is the same in every axross Rust tool (axross-shared `diag/diag.rs`, kept
byte for byte by `kit.lock`).
