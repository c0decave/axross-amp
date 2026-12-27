//! macOS: ⌘Q is the window's key, not a menu's. winit's default app menu
//! held it for its Quit, which ended the program past the question asked
//! while an update is written (review of quit-menu, M2); the program starts
//! its event loop without that menu. Run on the CI's macOS runner: the
//! program, as built, looks at its menu and says how many items have ⌘Q.
#![cfg(target_os = "macos")]

use std::process::Command;

#[test]
fn no_menu_item_takes_cmd_q() {
    let out = Command::new(env!("CARGO_BIN_EXE_axross-amp"))
        .env("AXROSS_LANG", "en")
        .env(axross_amp::macos_menu::CHECK_ENV, "1")
        .output()
        .expect("the program starts");
    let said = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        out.status.success() && said.contains("menu items with cmd-Q: 0"),
        "{:?}: {said}",
        out.status
    );
}
