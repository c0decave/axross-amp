//! macOS: the window without winit's default app menu. That menu's "Quit
//! axross-amp" holds ⌘Q as its key equivalent: AppKit took the key before
//! the window saw it and ended the program at once - past the question
//! asked while an update is written (review of quit-menu, M2). Without the
//! menu ⌘Q comes to the window as a key, and the player's Quit takes it as
//! Ctrl+Q elsewhere. (Lost with the menu: the app menu itself - the
//! program's name in the menu bar - with its About, Services, Hide (⌘H),
//! Hide Others (⌥⌘H), Show All and Quit; there was no Edit or Window menu.
//! The Dock's Quit and the system's logout still end the program without
//! the question - the state is kept on the way out all the same.)
//!
//! `AXROSS_AMP_CHECK_MENU=1 axross-amp` starts the event loop as the window
//! has it, looks for a menu item with ⌘Q and says how many there are (exit
//! status 0 for none) - tests/macos_menu.rs, on the CI's macOS runner.

/// The event loop's options for the window: on macOS no default menu.
pub fn event_loop_hook() -> Option<eframe::EventLoopBuilderHook> {
    #[cfg(target_os = "macos")]
    {
        Some(Box::new(
            |builder: &mut winit::event_loop::EventLoopBuilder<eframe::UserEvent>| {
                use winit::platform::macos::EventLoopBuilderExtMacOS;
                builder.with_default_menu(false);
            },
        ))
    }
    #[cfg(not(target_os = "macos"))]
    {
        None
    }
}

/// The window's options as the program starts it: `viewport`, and on
/// macOS the event loop without the default app menu - one place for the
/// program and for the check below, so that a window started without the
/// hook fails tests/macos_menu.rs (review of quit-menu, N4).
///
/// (the system's fonts are the player's to ask, off the window's thread:
/// src/fonts.rs)
pub fn window_options(viewport: egui::ViewportBuilder) -> eframe::NativeOptions {
    eframe::NativeOptions {
        viewport,
        system_font_fallback: false,
        event_loop_builder: event_loop_hook(),
        ..Default::default()
    }
}

/// The environment variable that makes the program look at its menu and end.
pub const CHECK_ENV: &str = "AXROSS_AMP_CHECK_MENU";

/// The menu items with ⌘Q once the event loop (built as the window's) has
/// started: 0 is what the window needs.
#[cfg(target_os = "macos")]
pub fn items_with_cmd_q() -> Result<usize, String> {
    use winit::application::ApplicationHandler;
    use winit::event_loop::{ActiveEventLoop, EventLoop};

    struct Look(Option<usize>);
    impl ApplicationHandler<eframe::UserEvent> for Look {
        fn resumed(&mut self, event_loop: &ActiveEventLoop) {
            // SAFETY: on the main thread, inside the running application
            self.0 = Some(unsafe { cmd_q_in(main_menu()) });
            event_loop.exit();
        }
        fn window_event(
            &mut self,
            _: &ActiveEventLoop,
            _: winit::window::WindowId,
            _: winit::event::WindowEvent,
        ) {
        }
    }

    let mut builder = EventLoop::<eframe::UserEvent>::with_user_event();
    // (the hook as the window's options carry it)
    if let Some(hook) = window_options(egui::ViewportBuilder::default()).event_loop_builder {
        hook(&mut builder);
    }
    let event_loop = builder.build().map_err(|e| e.to_string())?;
    let mut look = Look(None);
    event_loop.run_app(&mut look).map_err(|e| e.to_string())?;
    look.0
        .ok_or_else(|| "the application never started".to_owned())
}

/// NSApp's main menu (null for none).
#[cfg(target_os = "macos")]
unsafe fn main_menu() -> *mut objc2::runtime::AnyObject {
    use objc2::runtime::AnyObject;
    use objc2::{class, msg_send};
    // SAFETY: NSApplication's class methods, on the main thread
    unsafe {
        let app: *mut AnyObject = msg_send![class!(NSApplication), sharedApplication];
        msg_send![app, mainMenu]
    }
}

/// The items of `menu` and its submenus whose key equivalent is ⌘Q.
#[cfg(target_os = "macos")]
unsafe fn cmd_q_in(menu: *mut objc2::runtime::AnyObject) -> usize {
    use objc2::msg_send;
    use objc2::runtime::AnyObject;
    if menu.is_null() {
        return 0;
    }
    // (NSEventModifierFlagCommand)
    const COMMAND: usize = 1 << 20;
    let mut found = 0;
    // SAFETY: NSMenu / NSMenuItem / NSString messages on objects AppKit
    // gave us, on the main thread
    unsafe {
        let n: isize = msg_send![menu, numberOfItems];
        for i in 0..n {
            let item: *mut AnyObject = msg_send![menu, itemAtIndex: i];
            if item.is_null() {
                continue;
            }
            let key: *mut AnyObject = msg_send![item, keyEquivalent];
            let mask: usize = msg_send![item, keyEquivalentModifierMask];
            if !key.is_null() {
                let len: usize = msg_send![key, length];
                if len == 1 {
                    let c: u16 = msg_send![key, characterAtIndex: 0usize];
                    if (c == u16::from(b'q') || c == u16::from(b'Q')) && mask & COMMAND != 0 {
                        found += 1;
                    }
                }
            }
            let sub: *mut AnyObject = msg_send![item, submenu];
            found += cmd_q_in(sub);
        }
    }
    found
}

#[cfg(test)]
mod tests {
    /// The window's options carry the hook on macOS (the CI's Mac runs
    /// this): without it winit's default menu takes ⌘Q again.
    #[test]
    fn the_window_s_options_turn_the_default_menu_off_on_macos() {
        let options = super::window_options(egui::ViewportBuilder::default());
        assert_eq!(
            options.event_loop_builder.is_some(),
            cfg!(target_os = "macos")
        );
    }
}
