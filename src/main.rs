//! axross-amp: the Media Player of axross as a program of its own, in Rust -
//! `axross-amp [FILE|FOLDER|PLAYLIST|URL ...]`.
//!
//! Local files, folders, M3U / PLS playlists and internet radio (http /
//! https); a ten-band equalizer with axross's presets; visualizations that
//! a click steps through; shuffle and repeat; the system mixer and (Linux)
//! Bluetooth in tabs of their own. The playlist, the position,
//! the volume, the visualization and the equalizer are axross's own
//! (`~/.config/axross/media_player.json`, `audio.json`): the player inside
//! axross and this program share them.

// (a GUI program on Windows: no console window opened beside it; started in
// a terminal it attaches to that one for --help and what it says)
#![cfg_attr(windows, windows_subsystem = "windows")]

use axross_amp::app;

const USAGE: &str = "axross-amp [--foreground] [--new-instance] [FILE|FOLDER|PLAYLIST|URL ...]
       axross-amp --help | --version | --adapters

Play local audio (MP3, FLAC, Ogg Vorbis, Opus, AAC / M4A, ALAC, WAV, AIFF, CAF),
folders and M3U / PLS playlists, and internet radio by its http(s) URL.
The Mixer tab drives the sound server (pactl), the Bluetooth tab BlueZ.
A player already running (Linux) takes the files of a second start;
--new-instance starts another one anyway.

Started from a terminal it goes to the background and the prompt comes
back; it writes to ~/.cache/axross-amp/detached.log (macOS:
~/Library/Caches/axross-amp/detached.log). A start that fails within two
seconds is said there and then (exit status 1); one still starting after
two seconds goes on in the background and says so (exit status 0).
--foreground (-F) keeps it in the terminal, and so does --debug.
--version says which version it is, --help (-h) this, --adapters every
graphics adapter found and the one the window would draw with. (--self-test and --after-update are the
updater's: a new release run once before it is put in place, and started
by Restart now.)

Its log is ~/.local/state/axross-amp/logs/axross-amp.log (macOS:
~/Library/Logs/axross-amp, Windows: %LOCALAPPDATA%\\axross-amp\\logs), with
crash.log beside it: a line for every start, every panic, and a stack of
every thread on kill -USR1 <pid> or when the window stops answering for
5 s. --debug writes more to it, and to the terminal.

On a Linux laptop with two GPUs, Options -> Graphics -> High performance
(or Auto on a machine without a battery) asks for the dedicated one
through PRIME render offload; a window it cannot give is made again on
the integrated one.

Keys: Space play / pause, Left / Right seek 5 s (Shift: 30 s), Ctrl+Left /
Right previous / next, Up / Down or + / - volume, Home the track's start,
M mute, N next, P previous, V / Shift+V the next / previous visualization,
J / L back / on 15 s, D the pictures on another display, F11 full screen,
Esc out of full screen or the large picture (or closes a dialog, the
display view), Ctrl+F the playlist's filter;
in the playlist Ctrl+Up / Down choose a track, Alt+Up / Down move it, Enter
play it, Delete remove it, Ctrl+Z undo.
The mouse wheel seeks over the position and sets the volume over its slider.";

fn main() -> eframe::Result {
    // (first, before any thread: SIGUSR1 - the thread dump - goes to diag's
    // own thread only, never to a library's: src/diag.rs)
    axross_amp::diag::early();
    // (Windows: the terminal it was started in, if any, for its output)
    #[cfg(windows)]
    attach_to_the_terminal();
    // (macOS: the window's event loop looked at - no menu item takes ⌘Q;
    // tests/macos_menu.rs)
    #[cfg(target_os = "macos")]
    if std::env::var_os(axross_amp::macos_menu::CHECK_ENV).is_some() {
        match axross_amp::macos_menu::items_with_cmd_q() {
            Ok(n) => {
                println!("menu items with cmd-Q: {n}");
                std::process::exit(if n == 0 { 0 } else { 1 });
            }
            Err(e) => {
                println!("the menu could not be looked at: {e}");
                std::process::exit(2);
            }
        }
    }
    // (args_os: a file name in bytes that are no UTF-8 - "Open with" from a
    // file manager - is kept, not a panic)
    let args: Vec<String> = std::env::args_os()
        .skip(1)
        .map(|a| axross_amp::fspath::os_to_string(&a))
        .collect();
    if args.iter().any(|a| a == "-h" || a == "--help") {
        println!("{USAGE}");
        return Ok(());
    }
    if args.iter().any(|a| a == "--version") {
        println!("axross-amp {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }
    // (the updater runs a new release so before it replaces this one: it
    // starts here - its libraries load, the window's are there)
    if args.iter().any(|a| a == "--self-test") {
        #[cfg(target_os = "linux")]
        if let Some(missing) = window_library_missing() {
            axross_amp::say!("axross-amp: the window cannot be opened: {missing}");
            std::process::exit(1);
        }
        println!(
            "{}",
            axross_amp::update::self_test_answer(axross_amp::update::Version::current())
        );
        return Ok(());
    }
    // the settings: the window's size, the graphics adapter
    let settings = axross_amp::state::read_amp(
        &axross_amp::state::config_dir().join(axross_amp::state::AMP_FILE),
    );
    // (a laptop with two GPUs: the dedicated one asked for through PRIME
    // render offload where the setting wants it - here, before any thread
    // of this program exists and before the graphics: src/offload.rs)
    // (`again`: started again without it - its window failed on the
    // dedicated GPU; the variable that says so is taken out of the
    // environment there)
    let axross_amp::offload::Start { offloaded, again } =
        axross_amp::offload::prefer_dedicated(&settings.graphics);
    if args.iter().any(|a| a == "--adapters") {
        print!(
            "{}",
            axross_amp::graphics::adapters_report(&settings.graphics)
        );
        return Ok(());
    }
    let new_instance = args.iter().any(|a| a == "--new-instance");
    // (started by the updater's Restart now: the player's name on the bus
    // is taken when the program it replaces lets go of it)
    let after_update = args.iter().any(|a| a == "--after-update");
    // (from a terminal: to the background - after the files are handed to a
    // player already running, where there is one: no process for nothing)
    let background = axross_amp::detach::wanted(&args);
    let passed: Vec<std::ffi::OsString> = std::env::args_os().skip(1).collect();
    let files: Vec<String> = args
        .into_iter()
        .filter(|a| !a.starts_with("--") && a != "-F")
        .collect();
    // one player: a second start (a file opened from the file manager) hands
    // its files to the one running and ends
    // (the name on the session bus is taken here, before the window is made:
    // two starts at once never both get one)
    #[cfg(target_os = "linux")]
    {
        use axross_amp::mpris::{Claim, Mpris};
        // (started again in its own place, without the offload: the name
        // taken when the process it was lets go of it)
        let claim = if after_update || again {
            Mpris::claim_after(None)
        } else {
            Mpris::claim(None, (!new_instance).then_some(&files[..]))
        };
        match claim {
            Claim::Handed => return Ok(()),
            // (going to the background: the name let go - the child takes it)
            Claim::Mine(mpris) if background => drop(mpris),
            Claim::Mine(mpris) => Mpris::prepare(*mpris),
            Claim::NoBus(_) => {}
        }
    }
    #[cfg(not(target_os = "linux"))]
    let _ = (new_instance, after_update);
    if background {
        match axross_amp::detach::spawn(&passed) {
            axross_amp::detach::Start::Exit(0) => return Ok(()),
            axross_amp::detach::Start::Exit(code) => std::process::exit(code),
            // (it could not go: here then)
            axross_amp::detach::Start::Run => {}
        }
    }
    // (the first start of a program the updater put in place: watched -
    // where the one before it never drew its window, the program it
    // replaced is put back and run instead: review 16, M4. Here, in the
    // process that opens the window: before the hand-over and the going
    // to the background, a start from a terminal - and its child, the
    // same program, after it - or a file handed to the player running
    // took a good update for one that never started, put the old program
    // back and refused the new one for good: review 17, H1)
    // (not when started again without the offload: the start it replaced
    // was the first one, and it is still watched - its window comes now)
    if !again {
        use axross_amp::update::{FirstStart, Install, Version, first_start};
        let install = Install::current();
        if install.can_update()
            && let FirstStart::RolledBack(old) = first_start(&install.target, Version::current())
        {
            axross_amp::say!(
                "axross-amp: {} did not start here; the program it replaced is back",
                Version::current()
            );
            let mut command = std::process::Command::new(&old);
            command.args(std::env::args_os().skip(1));
            #[cfg(unix)]
            {
                use std::os::unix::process::CommandExt;
                let e = command.exec();
                axross_amp::say!("axross-amp: {}: {e}", old.display());
                std::process::exit(1);
            }
            #[cfg(not(unix))]
            std::process::exit(command.status().ok().and_then(|s| s.code()).unwrap_or(1));
        }
    }
    // the log file, crash.log (a header for this start, every panic), a
    // dump of every thread on kill -USR1 and the GUI-stall watchdog - in the
    // process that opens the window (src/diag.rs, docs/README-extended.md)
    {
        let mut diag = axross_amp::diag::Config::new("axross-amp", env!("CARGO_PKG_VERSION"));
        diag.debug = std::env::args_os().any(|a| a == "--debug");
        diag.targets = vec!["axross_amp"];
        axross_amp::diag::init(diag);
    }
    // (the tests' stand-in for the window: up at once, then N seconds of
    // nothing - so going to the background can be tested without a display)
    if let Some(secs) = std::env::var("AXROSS_AMP_FAKE_WINDOW")
        .ok()
        .and_then(|v| v.parse::<u64>().ok())
    {
        // (a window that cannot be made on the dedicated GPU: as eframe's
        // error would be)
        if offloaded && std::env::var_os("AXROSS_AMP_FAKE_OFFLOAD_FAILS").is_some() {
            again_without_offload();
        }
        // (a panic in the window on the dedicated GPU: before its first
        // frame - "first" - or after it - "later")
        if offloaded && let Ok(when) = std::env::var("AXROSS_AMP_FAKE_PANIC") {
            caught(offloaded, || {
                if when == "later" {
                    axross_amp::offload::frame_begun();
                    axross_amp::offload::frame_begun();
                }
                panic!("the tests' panic in the window ({when})");
            });
        }
        if let Some(path) = std::env::var_os("AXROSS_AMP_FAKE_PIDFILE") {
            let _ = std::fs::write(path, std::process::id().to_string());
        }
        // (the offload's variables as the window would have them)
        if let Some(path) = std::env::var_os("AXROSS_AMP_FAKE_ENVFILE") {
            let said: String = axross_amp::offload::VARIABLES
                .iter()
                .chain([
                    &axross_amp::offload::MARK,
                    &axross_amp::offload::NO_OFFLOAD,
                    &"AXROSS_AMP_DETACHED",
                ])
                .filter_map(|n| std::env::var(n).ok().map(|v| format!("{n}={v}\n")))
                .chain(again.then(|| "again=1\n".to_owned()))
                .collect();
            let _ = std::fs::write(path, said);
        }
        axross_amp::detach::signal_ready();
        // (its window up: a first start watched went well)
        let install = axross_amp::update::Install::current();
        if install.can_update() {
            axross_amp::update::first_start_done(&install.target);
        }
        std::thread::sleep(std::time::Duration::from_secs(secs));
        return Ok(());
    }
    // (a library the window's toolkit loads at its start, missing: said so,
    // with the package that has it - winit panicked on libxkbcommon-x11)
    #[cfg(target_os = "linux")]
    if let Some(missing) = window_library_missing() {
        axross_amp::say!("axross-amp: the window cannot be opened: {missing}");
        std::process::exit(1);
    }
    // the window as large as it was left
    let size = settings.window.unwrap_or([620.0, 860.0]);
    // (the system's fonts are this program's to ask, off this thread -
    // src/fonts.rs; macOS: no default app menu, its Quit took ⌘Q past the
    // question - src/macos_menu.rs)
    let mut options = axross_amp::macos_menu::window_options(
        egui::ViewportBuilder::default()
            .with_title("axross-amp")
            .with_app_id("axross-amp")
            .with_icon(axross_amp::icon::window_icon())
            .with_inner_size(size)
            .with_min_inner_size([420.0, 420.0])
            .with_drag_and_drop(true),
    );
    // the graphics adapter: the integrated GPU before a dedicated one
    // unless Options → Graphics says otherwise, a software one only where
    // there is no other (egui's own choice: wgpu's high-performance one)
    if let eframe::egui_wgpu::WgpuSetup::CreateNew(setup) = &mut options.wgpu_options.wgpu_setup {
        let preference = axross_amp::graphics::Preference::from_key(&settings.graphics);
        setup.native_adapter_selector = Some(axross_amp::graphics::selector(preference));
    }
    let run = || {
        eframe::run_native(
            "axross-amp",
            options,
            Box::new(move |cc| {
                let app = app::App::new(cc, files);
                // (the GUI-stall watchdog asks for a frame this way)
                let ctx = cc.egui_ctx.clone();
                axross_amp::diag::set_waker(move || ctx.request_repaint());
                #[cfg(unix)]
                app::close_on_signals(&cc.egui_ctx);
                // (in the background: the window is up - the terminal may go)
                axross_amp::detach::signal_ready();
                Ok(Box::new(app))
            }),
        )
    };
    let started = caught(offloaded, run);
    // (the window is gone: a slow end is no stall)
    axross_amp::diag::gui_closed();
    // (the dedicated GPU asked for, and its graphics could not be set up:
    // once more in this process's place without asking - never no window
    // at all; not for an error of another kind - no display - which no
    // other GPU makes good)
    if offloaded && let Err(error @ eframe::Error::Wgpu(_)) = &started {
        axross_amp::say!("axross-amp: {error}");
        again_without_offload();
    }
    // (no adapter, no surface, no device: Options cannot be reached, so
    // what can be tried from outside is said - not a line of nested Debug)
    if let Err(error @ eframe::Error::Wgpu(_)) = &started {
        axross_amp::say!(
            "{}",
            axross_amp::graphics::start_failed(&format!("{error:?}"))
        );
        std::process::exit(1);
    }
    started
}

/// The window, `run`: on the dedicated GPU (`offloaded`), a panic before its
/// first frame is shown - in its driver's way: wgpu's validation, a device
/// lost - starts the program again without it (review of 0.17.1, L7). Not
/// one after it: that is the program's, a panic as any other (review 2 of
/// 0.17.1, L-N5).
fn caught<R>(offloaded: bool, run: impl FnOnce() -> R) -> R {
    if !offloaded {
        return run();
    }
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(run)) {
        Ok(started) => started,
        Err(panic) if axross_amp::offload::window_shown() => std::panic::resume_unwind(panic),
        Err(_) => {
            axross_amp::say!("axross-amp: the window panicked on the dedicated GPU");
            again_without_offload();
        }
    }
}

/// The window could not be made on the dedicated GPU: the program started
/// again in this process's place (the same process on Unix: a detached
/// child stays one, its pipe to the terminal's start open) without the
/// offload (src/offload.rs).
fn again_without_offload() -> ! {
    axross_amp::say!(
        "axross-amp: the window could not be made on the dedicated GPU; again on the integrated one"
    );
    let exe = std::env::current_exe().unwrap_or_else(|_| "axross-amp".into());
    let args: Vec<std::ffi::OsString> = std::env::args_os().skip(1).collect();
    let mut command = axross_amp::offload::again_without(&exe, &args);
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        let e = command.exec();
        axross_amp::say!("axross-amp: {}: {e}", exe.display());
        std::process::exit(1);
    }
    #[cfg(not(unix))]
    std::process::exit(command.status().ok().and_then(|s| s.code()).unwrap_or(1));
}

/// The first library the window needs (winit loads them as it starts, by
/// name) that cannot be loaded, said with the packages that carry it:
/// under X11 - Xvfb, a desktop without Wayland - libxkbcommon-x11 and the
/// X libraries, under Wayland libwayland-client; libxkbcommon both. Without
/// libxkbcommon-x11 winit panicked ("Library libxkbcommon-x11.so could not
/// be loaded.", exit status 101) - GitHub's Ubuntu runners have none.
#[cfg(target_os = "linux")]
fn window_library_missing() -> Option<String> {
    let set = |name: &str| std::env::var_os(name).is_some_and(|v| !v.is_empty());
    let wayland =
        set("WAYLAND_DISPLAY") && std::env::var("WINIT_UNIX_BACKEND").map_or(true, |b| b != "x11");
    // (the library; its package in Debian and Ubuntu, Fedora, Arch)
    let mut needed = vec![(
        "libxkbcommon.so.0",
        ["libxkbcommon0", "libxkbcommon", "libxkbcommon"],
    )];
    if wayland {
        needed.push((
            "libwayland-client.so.0",
            ["libwayland-client0", "libwayland-client", "wayland"],
        ));
    } else {
        needed.extend([
            (
                "libxkbcommon-x11.so.0",
                ["libxkbcommon-x11-0", "libxkbcommon-x11", "libxkbcommon-x11"],
            ),
            ("libX11.so.6", ["libx11-6", "libX11", "libx11"]),
            ("libX11-xcb.so.1", ["libx11-xcb1", "libX11-xcb", "libx11"]),
            (
                "libXcursor.so.1",
                ["libxcursor1", "libXcursor", "libxcursor"],
            ),
            ("libXi.so.6", ["libxi6", "libXi", "libxi"]),
        ]);
    }
    needed.into_iter().find_map(|(library, packages)| {
        let name = std::ffi::CString::new(library).ok()?;
        // SAFETY: a library name as the toolkit opens it, closed again at
        // once; nothing of it is used
        let handle = unsafe { libc::dlopen(name.as_ptr(), libc::RTLD_LAZY | libc::RTLD_LOCAL) };
        if handle.is_null() {
            let [debian, fedora, arch] = packages;
            Some(format!(
                "{library} is not installed (Debian and Ubuntu: {debian}, Fedora: {fedora}, Arch: {arch})"
            ))
        } else {
            // SAFETY: the handle dlopen just gave
            unsafe { libc::dlclose(handle) };
            None
        }
    })
}

/// A GUI program on Windows has no console; started from one (cmd,
/// PowerShell, Windows Terminal) it writes to that one - --help, --version,
/// a start that fails. Started from Explorer there is none, and nothing is
/// opened.
#[cfg(windows)]
fn attach_to_the_terminal() {
    use windows_sys::Win32::System::Console::{ATTACH_PARENT_PROCESS, AttachConsole};
    // SAFETY: no arguments but a constant; fails harmlessly without a parent
    // console. Rust's stdout and stderr ask for the standard handles at
    // each write, so they reach the console attached here.
    unsafe {
        AttachConsole(ATTACH_PARENT_PROCESS);
    }
}
